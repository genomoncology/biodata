#!/usr/bin/env python3
"""Enforce BioData's schema major number rule against pinned consumer commits."""

import argparse
import io
import json
from pathlib import Path
import re
import subprocess
import tarfile

from checked_in_schemas import schema_file, schema_nodes

ROOT = Path(__file__).resolve().parents[1]
SCHEMAS = ROOT / "schemas"
DEFAULT_PINS = SCHEMAS / "pins.json"
DEFAULT_REVIEWS = SCHEMAS / "reviews.md"
DEFAULT_TICKETS = ROOT / "sdlc" / "tickets"

SCHEMA_ID_RE = re.compile(r"biodata\.[a-z0-9-]+/[1-9][0-9]*")
COMMIT_SHA_RE = re.compile(r"[0-9a-f]{40}")
APPROVAL_RE = re.compile(r"^\s*Type review:\s+yes,\s+by\s+\S.+", re.MULTILINE)
TICKET_NUM_RE = re.compile(r"\b([0-9]{4})\b")
NO_HISTORY_NOTE = "not checked here: this copy has no history; the landing check does it"

# Metadata that never affects wire validation or meaning.
# `default`, `description` and `x-enum-descriptions` are handled explicitly.
SKIP_KEYS = {
    "$defs", "$id", "$schema", "$comment", "title",
    "examples", "deprecated", "readOnly", "writeOnly",
}
REVIEW_KINDS = {"new optional field", "description", "word description", "retired"}
REVIEW_HEADER = ["schema", "path", "change", "older reader misreads", "source", "reason"]
SCHEMA_MAPS = {"properties", "patternProperties", "dependentSchemas"}
SUBSCHEMAS = {
    "items", "additionalProperties", "contains", "propertyNames",
    "unevaluatedProperties", "unevaluatedItems", "not", "if", "then", "else",
}
MISSING = object()


def json_value(value):
    return json.dumps(value, sort_keys=True)


def pointer_token(key):
    return key.replace("~", "~0").replace("/", "~1")


def resolve(document, pointer):
    target = document
    for token in pointer.removeprefix("/").split("/") if pointer else ():
        key = token.replace("~1", "/").replace("~0", "~")
        target = target[int(key)] if isinstance(target, list) else target[key]
    return target


def resolve_local(node, document, seen=()):
    """Follow pure local `#/...` references with cycle protection."""
    while isinstance(node, dict) and isinstance(node.get("$ref"), str) and node["$ref"].startswith("#/"):
        if set(node) - SKIP_KEYS - {"$ref", "description"} or node["$ref"] in seen:
            return node
        ref = node["$ref"]
        seen += (ref,)
        try:
            node = resolve(document, ref[1:])
        except (KeyError, IndexError, ValueError, TypeError):
            return node
    return node


def validate_schema_doc(schema, expected_filename=None, source_label="schema"):
    schema_id = schema.get("$id")
    if not isinstance(schema_id, str) or not SCHEMA_ID_RE.fullmatch(schema_id):
        raise ValueError(f"Invalid BioData schema ID in {source_label}: {schema_id!r}")
    if expected_filename is not None and schema_file(schema_id) != expected_filename:
        raise ValueError(f"{expected_filename} does not match schema ID {schema_id}")
    return schema_id


def load(directory):
    if not directory.is_dir():
        raise ValueError(f"Schema directory does not exist: {directory}")
    documents = {
        validate_schema_doc(schema, path.name, path.name): schema
        for path in sorted(directory.glob("*.schema.json"))
        for schema in [json.loads(path.read_text())]
    }
    if not documents:
        raise ValueError(f"No schema documents in {directory}")
    return documents


def load_pins(pins_path):
    if not pins_path.is_file():
        raise ValueError(f"Pinned commits file does not exist: {pins_path}")
    pins = json.loads(pins_path.read_text())
    if not isinstance(pins, list) or not pins:
        raise ValueError(f"Pinned commits list in {pins_path} must be a non-empty JSON array")
    seen = set()
    for commit in pins:
        if not isinstance(commit, str) or not COMMIT_SHA_RE.fullmatch(commit):
            raise ValueError(f"Invalid pinned commit SHA in {pins_path}: {commit!r}")
        if commit in seen:
            raise ValueError(f"Duplicate pinned commit SHA in {pins_path}: {commit}")
        seen.add(commit)
    return pins


def copy_has_history(repo):
    """Return False when `repo` has no `.git` or its HEAD tree is empty."""
    if not (repo / ".git").exists():
        return False
    if subprocess.run(["git", "-C", str(repo), "rev-parse", "--verify", "HEAD^{commit}"], capture_output=True).returncode != 0:
        raise ValueError(f"Git repository at {repo} has no readable HEAD commit")
    tree = subprocess.run(["git", "-C", str(repo), "ls-tree", "HEAD"], capture_output=True, text=True)
    if tree.returncode != 0:
        raise ValueError(f"Cannot inspect HEAD tree in {repo}: {tree.stderr.strip()}")
    return bool(tree.stdout.strip())


def load_git_schemas(repo, rev):
    result = subprocess.run(["git", "-C", str(repo), "archive", "--format=tar", rev, "schemas"], capture_output=True)
    if result.returncode != 0:
        raise ValueError(f"Cannot read schemas from git revision {rev}: {result.stderr.decode(errors='replace').strip()}")
    documents = {}
    with tarfile.open(fileobj=io.BytesIO(result.stdout)) as archive:
        for member in archive.getmembers():
            parts = member.name.split("/")
            if len(parts) == 2 and parts[0] == "schemas" and parts[1].endswith(".schema.json"):
                extracted = archive.extractfile(member)
                if extracted is not None:
                    schema = json.loads(extracted.read())
                    documents[validate_schema_doc(schema, parts[1], f"{rev}:{member.name}")] = schema
    if not documents:
        raise ValueError(f"No schema documents in git revision {rev}")
    return documents


def load_git_pins(repo, revs):
    """Load every pinned revision from `repo`, or return None when `repo` has no history."""
    if not copy_has_history(repo):
        return None
    missing = [
        rev for rev in revs
        if subprocess.run(["git", "-C", str(repo), "cat-file", "-e", f"{rev}^{{commit}}"], capture_output=True).returncode != 0
    ]
    if missing:
        raise ValueError(
            f"Pinned commit(s) missing from Git history: {', '.join(missing)}. "
            f"Fetch them with `git fetch origin {' '.join(missing)}` or `git fetch --unshallow`."
        )
    return {rev: load_git_schemas(repo, rev) for rev in revs}


def reference_problems(documents):
    for schema_id, schema in documents.items():
        for path, node in schema_nodes(schema):
            ref = node.get("$ref")
            if not ref or not ref.startswith(("#", "biodata.")):
                continue
            target_id, _, pointer = ref.partition("#")
            try:
                resolve(documents[target_id or schema_id], pointer)
            except (KeyError, IndexError, ValueError, TypeError):
                yield f"{schema_id}#{path}/$ref: unresolved reference {ref}"


def type_set(value):
    if isinstance(value, str):
        return {value}
    if isinstance(value, list) and value and all(isinstance(item, str) for item in value):
        return set(value)
    return None


def internal_tag_candidates(branches, document):
    if not branches:
        return {}
    per_branch = []
    for branch in branches:
        resolved = resolve_local(branch, document)
        props = resolved.get("properties") if isinstance(resolved, dict) else None
        req = resolved.get("required") if isinstance(resolved, dict) else None
        if not isinstance(props, dict) or not isinstance(req, list):
            return {}
        tags = {}
        for name in req:
            prop = resolve_local(props[name], document) if name in props else None
            if isinstance(prop, dict) and isinstance(prop.get("const"), str):
                tags[name] = prop["const"]
        per_branch.append(tags)
    valid = {}
    for prop_name in sorted(set.intersection(*(set(tags) for tags in per_branch))):
        values = [tags[prop_name] for tags in per_branch]
        if len(set(values)) == len(branches):
            valid[prop_name] = {val: (idx, branch) for idx, (val, branch) in enumerate(zip(values, branches))}
    return valid


def external_tag_map(branches, document):
    if not branches:
        return None
    mapping = {}
    for idx, branch in enumerate(branches):
        resolved = resolve_local(branch, document)
        if not isinstance(resolved, dict):
            return None
        if (
            isinstance(resolved.get("const"), str)
            and resolved.get("type", "string") == "string"
            and not (set(resolved) - SKIP_KEYS - {"description", "type", "const"})
        ):
            key = ("const", resolved["const"])
        elif (
            resolved.get("type") == "object"
            and resolved.get("additionalProperties") is False
            and isinstance(resolved.get("properties"), dict)
            and len(resolved["properties"]) == 1
            and resolved.get("required") == list(resolved["properties"])
            and not (set(resolved) - SKIP_KEYS - {"description", "type", "additionalProperties", "properties", "required"})
        ):
            key = ("wrapper", next(iter(resolved["properties"])))
        else:
            return None
        if key in mapping:
            return None
        mapping[key] = (idx, branch)
    return mapping


def match_tagged_choices(old_branches, before, new_branches, after):
    """Return `(old_map, new_map)` when both branch lists share one tagging scheme."""
    old_internal = internal_tag_candidates(old_branches, before)
    new_internal = internal_tag_candidates(new_branches, after)
    shared = sorted(old_internal.keys() & new_internal.keys())
    if shared:
        return old_internal[shared[0]], new_internal[shared[0]]
    old_ext, new_ext = external_tag_map(old_branches, before), external_tag_map(new_branches, after)
    return (old_ext, new_ext) if old_ext is not None and new_ext is not None else None


def schema_changes(before, after):
    """Return `(up_paths, review_items)` comparing published wire shapes and meanings."""
    seen, up, reviews = set(), set(), set()

    def compare_unordered(left, right, location, allow_additions):
        used_right, right_by_val = set(), {}
        for idx, branch in enumerate(right):
            right_by_val.setdefault(json_value(branch), []).append(idx)
        pairs, rem_left = [], []
        for branch in left:
            bucket = right_by_val.get(json_value(branch))
            if bucket:
                new_idx = bucket.pop(0)
                used_right.add(new_idx)
                pairs.append((branch, new_idx, right[new_idx]))
            else:
                rem_left.append(branch)
        rem_right = [(idx, branch) for idx, branch in enumerate(right) if idx not in used_right]
        pairs.extend((ob, idx, nb) for ob, (idx, nb) in zip(rem_left, rem_right))
        for old_branch, new_idx, new_branch in pairs:
            compare(old_branch, new_branch, f"{location}/{new_idx}", allow_additions)

    def compare_enum(old, new, path, allow_additions):
        left, right = old.get("enum"), new.get("enum")
        if not isinstance(left, list) or not isinstance(right, list):
            up.add(f"{path}/enum")
            return
        old_keys = {json_value(v): v for v in left}
        new_keys = {json_value(v): v for v in right}
        if old_keys.keys() - new_keys.keys() or ((new_keys.keys() - old_keys.keys()) and not allow_additions):
            up.add(f"{path}/enum")
        old_descs, new_descs = old.get("x-enum-descriptions"), new.get("x-enum-descriptions")
        if (
            (old_descs is not None and (not isinstance(old_descs, list) or len(old_descs) != len(left)))
            or (new_descs is not None and (not isinstance(new_descs, list) or len(new_descs) != len(right)))
        ):
            up.add(f"{path}/x-enum-descriptions")
            return
        old_map = {json_value(w): d for w, d in zip(left, old_descs)} if old_descs is not None else {}
        new_map = {json_value(w): d for w, d in zip(right, new_descs)} if new_descs is not None else {}
        for word_key in sorted(old_keys.keys() & new_keys.keys()):
            if old_map.get(word_key, MISSING) != new_map.get(word_key, MISSING):
                word = old_keys[word_key]
                label = word if isinstance(word, str) else word_key
                reviews.add((f"{path}/x-enum-descriptions/{pointer_token(label)}", "word description"))

    def compare(old, new, path, allow_additions=True):
        if not isinstance(old, dict) or not isinstance(new, dict):
            if json_value(old) != json_value(new):
                up.add(path or "/")
            return

        for key in sorted((old.keys() | new.keys()) - SKIP_KEYS):
            left, right = old.get(key, MISSING), new.get(key, MISSING)
            location = f"{path}/{pointer_token(key)}"

            if key == "description":
                if left != right:
                    reviews.add((location, "description"))
            elif key == "x-enum-descriptions":
                if isinstance(old.get("enum"), list) and isinstance(new.get("enum"), list):
                    continue
                if left is MISSING or right is MISSING or json_value(left) != json_value(right):
                    up.add(location)
            elif key == "enum":
                compare_enum(old, new, path, allow_additions)
            elif key == "required":
                old_req, new_req = ([] if left is MISSING else left), ([] if right is MISSING else right)
                if not isinstance(old_req, list) or not isinstance(new_req, list) or set(old_req) != set(new_req):
                    up.add(location)
            elif key == "type":
                old_t = None if left is MISSING else type_set(left)
                new_t = None if right is MISSING else type_set(right)
                if old_t is None or new_t is None or old_t != new_t:
                    up.add(location)
            elif key in SCHEMA_MAPS:
                old_fields = {} if left is MISSING else left
                new_fields = {} if right is MISSING else right
                if not isinstance(old_fields, dict) or not isinstance(new_fields, dict):
                    up.add(location)
                    continue
                new_req = set(new.get("required", [])) if isinstance(new.get("required", []), list) else set()
                for name in sorted(old_fields.keys() | new_fields.keys()):
                    field = f"{location}/{pointer_token(name)}"
                    if name in old_fields and name in new_fields:
                        compare(old_fields[name], new_fields[name], field, allow_additions)
                    elif name in old_fields:
                        up.add(field)
                    elif key == "properties" and allow_additions and name not in new_req:
                        reviews.add((field, "new optional field"))
                    else:
                        up.add(field)
            elif left is MISSING or right is MISSING:
                up.add(location)
            elif (
                key == "$ref"
                and isinstance(left, str)
                and isinstance(right, str)
                and left.startswith("#/")
                and right.startswith("#/")
            ):
                visit = (left[1:], right[1:], allow_additions)
                if visit not in seen:
                    seen.add(visit)
                    compare(resolve(before, left[1:]), resolve(after, right[1:]), right[1:], allow_additions)
            elif key in SUBSCHEMAS:
                compare(left, right, location, allow_additions and key not in {"not", "if"})
            elif key in ("oneOf", "anyOf"):
                if not isinstance(left, list) or not isinstance(right, list):
                    up.add(location)
                    continue
                matched = match_tagged_choices(left, before, right, after)
                if matched is not None:
                    old_map, new_map = matched
                    if old_map.keys() - new_map.keys() or ((new_map.keys() - old_map.keys()) and not allow_additions):
                        up.add(location)
                    for tag in sorted(old_map.keys() & new_map.keys()):
                        new_idx, new_branch = new_map[tag]
                        compare(old_map[tag][1], new_branch, f"{location}/{new_idx}", allow_additions)
                elif len(left) != len(right):
                    up.add(location)
                else:
                    compare_unordered(left, right, location, allow_additions)
            elif key == "allOf":
                if not isinstance(left, list) or not isinstance(right, list) or len(left) != len(right):
                    up.add(location)
                else:
                    compare_unordered(left, right, location, allow_additions)
            elif key == "prefixItems":
                if not isinstance(left, list) or not isinstance(right, list) or len(left) != len(right):
                    up.add(location)
                else:
                    for index, (old_branch, new_branch) in enumerate(zip(left, right)):
                        compare(old_branch, new_branch, f"{location}/{index}", allow_additions)
            elif json_value(left) != json_value(right):
                up.add(location)

    compare(before, after, "")
    return sorted(up), sorted(reviews)


def load_open_ticket_approvals(tickets_dir):
    """Map open ticket number -> (filename, has_passing_type_review)."""
    open_tickets = {}
    if tickets_dir is None or not tickets_dir.is_dir():
        return open_tickets
    for ticket in sorted(tickets_dir.glob("*.md")):
        if not (num_match := re.match(r"([0-9]{4})-", ticket.name)):
            continue
        text = ticket.read_text()
        match = re.search(r"(?m)^##\s+Type review\s*$", text)
        section = ""
        if match:
            rest = text[match.end():]
            next_heading = re.search(r"(?m)^##\s+", rest)
            section = rest[:next_heading.start()] if next_heading else rest
        open_tickets[num_match.group(1)] = (ticket.name, bool(APPROVAL_RE.search(section)))
    return open_tickets


def load_reviews(tickets_dir, reviews_path):
    """Read schema-change rulings from `reviews.md`; gate open tickets by `Type review: yes`."""
    approved, unapproved = {}, {}
    if reviews_path is None or not reviews_path.is_file():
        return approved, unapproved
    open_tickets = load_open_ticket_approvals(tickets_dir)
    cells = lambda line: [c.strip() for c in line.strip().strip("|").split("|")]
    uncode = lambda s: s[1:-1].strip() if len(s) >= 2 and s[0] == s[-1] == "`" else s.strip()
    lines, idx = reviews_path.read_text().splitlines(), 0
    while idx < len(lines):
        line = lines[idx].strip()
        if not line.startswith("|"):
            idx += 1
            continue
        header = [cell.lower() for cell in cells(line)]
        if header != REVIEW_HEADER:
            raise ValueError(f"{reviews_path.name}: expected header {REVIEW_HEADER}, got {header}")
        idx += 1
        if idx < len(lines) and lines[idx].strip().startswith("|") and not lines[idx].replace("|", "").replace("-", "").replace(":", "").strip():
            idx += 1
        while idx < len(lines) and lines[idx].strip().startswith("|"):
            row = cells(lines[idx])
            if len(row) != len(REVIEW_HEADER):
                raise ValueError(f"{reviews_path.name}: malformed review row: {lines[idx]!r}")
            schema_id, path = uncode(row[0]), uncode(row[1])
            change, misreads, source, reason = uncode(row[2]).lower(), uncode(row[3]).lower(), uncode(row[4]), row[5].strip()
            if not SCHEMA_ID_RE.fullmatch(schema_id) or not path.startswith("/"):
                raise ValueError(f"{reviews_path.name}: invalid schema ID or path: {lines[idx]!r}")
            if change not in REVIEW_KINDS or misreads not in {"yes", "no"} or not source or not reason:
                raise ValueError(f"{reviews_path.name}: invalid review row: {lines[idx]!r}")
            if change == "retired" and (path != "/" or misreads != "yes"):
                raise ValueError(f"{reviews_path.name}: invalid review row: {lines[idx]!r}")
            key = (schema_id, path, change)
            if key in approved or key in unapproved:
                raise ValueError(f"{reviews_path.name}: duplicate review row for {schema_id} {path} ({change})")
            ticket_match = TICKET_NUM_RE.search(source)
            if ticket_match and ticket_match.group(1) in open_tickets and not open_tickets[ticket_match.group(1)][1]:
                unapproved[key] = open_tickets[ticket_match.group(1)][0]
            else:
                approved[key] = (misreads == "yes", source)
            idx += 1
    return approved, unapproved


def by_family(documents):
    families = {}
    for schema_id, schema in documents.items():
        family, major = schema_id.split("/")
        if family in families:
            raise ValueError(f"Multiple documents for family {family}: {schema_id}")
        families[family] = (int(major), schema_id, schema)
    return families


def classify_reviews(pinned_id, review_list, approved_reviews, unapproved_reviews):
    misreading, unreviewed = [], []
    for path, kind in review_list:
        key = (pinned_id, path, kind)
        if key in approved_reviews:
            if approved_reviews[key][0]:
                misreading.append(f"{path} ({kind})")
        elif key in unapproved_reviews:
            unreviewed.append(f"{pinned_id} has an unapproved type review judgment in {unapproved_reviews[key]}: {path} ({kind})")
        else:
            unreviewed.append(f"{pinned_id} needs a type review judgment: {path} ({kind})")
    return misreading, unreviewed


def check_pins(pin_sets, current, approved_reviews=None, unapproved_reviews=None):
    approved_reviews, unapproved_reviews = approved_reviews or {}, unapproved_reviews or {}
    invalid_references = list(reference_problems(current))
    for docs in pin_sets.values():
        invalid_references.extend(reference_problems(docs))
    if invalid_references:
        return invalid_references

    current_by_family = by_family(current)
    pinned_by_family = {}
    for docs in pin_sets.values():
        for family, entry in by_family(docs).items():
            pinned_by_family.setdefault(family, []).append(entry)

    problems, matched = [], set()
    for family, entries in sorted(pinned_by_family.items()):
        max_major = max(major for major, _, _ in entries)
        pinned_id = f"{family}/{max_major}"
        if family not in current_by_family:
            retired_key = (pinned_id, "/", "retired")
            if retired_key in approved_reviews:
                matched.add(retired_key)
            elif retired_key in unapproved_reviews:
                matched.add(retired_key)
                problems.append(
                    f"{pinned_id} has an unapproved type review judgment in "
                    f"{unapproved_reviews[retired_key]}: / (retired)"
                )
            else:
                problems.append(f"{pinned_id} is missing a replacement with a higher major ID")
            continue
        if current_by_family[family][0] < max_major:
            problems.append(f"{pinned_id} is missing a replacement with a higher major ID")
            continue
        cur_major, cur_id, cur_doc = current_by_family[family]
        if cur_major > max_major + 1:
            problems.append(f"{cur_id} went up more than once past pinned {pinned_id}")
            continue

        all_up, all_reviews = set(), set()
        for major, _, old_doc in entries:
            if major == max_major:
                up_paths, review_items = schema_changes(old_doc, cur_doc)
                all_up.update(up_paths)
                all_reviews.update(review_items)
        matched.update((pinned_id, path, kind) for path, kind in all_reviews)
        up_list = sorted(all_up)
        misreading, unreviewed = classify_reviews(pinned_id, sorted(all_reviews), approved_reviews, unapproved_reviews)

        if cur_major == max_major:
            problems.extend(unreviewed)
            if up_list or misreading:
                problems.append(f"{cur_id} needs a new major ID: {', '.join(up_list + misreading)}")
        elif not up_list and not misreading:
            problems.extend(unreviewed or [f"{cur_id} raised its major ID without a misreading change from {pinned_id}"])

    for schema_id, path, kind in sorted((approved_reviews.keys() | unapproved_reviews.keys()) - matched):
        problems.append(f"{schema_id} has a dead review row matching no difference to any pin: {path} ({kind})")
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=ROOT, help="Git repository containing pinned commits")
    parser.add_argument("--pins", type=Path, default=DEFAULT_PINS, help="JSON array of pinned commit SHAs")
    parser.add_argument("--pin", action="append", default=[], help="Compare against explicit git revision(s)")
    parser.add_argument("--baseline", type=Path, default=None, help="Single schema directory to compare against")
    parser.add_argument("--current", type=Path, default=SCHEMAS)
    parser.add_argument("--current-rev", default=None, help="Load current schemas from a git revision")
    parser.add_argument("--tickets", type=Path, default=DEFAULT_TICKETS)
    parser.add_argument("--reviews", type=Path, default=None)
    args = parser.parse_args()

    try:
        reviews_path = args.reviews if args.reviews is not None else (
            None if (args.baseline is not None or args.pin) else DEFAULT_REVIEWS
        )
        approved_reviews, unapproved_reviews = load_reviews(args.tickets, reviews_path)
        if args.baseline is not None:
            current = load_git_schemas(args.repo, args.current_rev) if args.current_rev else load(args.current)
            pin_sets = {"baseline": load(args.baseline)}
            label = f"{len(pin_sets['baseline'])} baseline documents"
        else:
            revs = args.pin or load_pins(args.pins)
            current = load_git_schemas(args.repo, args.current_rev) if args.current_rev else load(args.current)
            if invalid_current := list(reference_problems(current)):
                raise SystemExit("Published BioData schema changes:\n" + "\n".join(invalid_current))
            pin_sets = load_git_pins(args.repo, revs)
            if pin_sets is None:
                print(NO_HISTORY_NOTE)
                return
            label = f"{len(pin_sets)} pinned commit(s)"
        problems = check_pins(pin_sets, current, approved_reviews, unapproved_reviews)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        raise SystemExit(f"BioData schema majors error: {error}") from error

    if problems:
        raise SystemExit("Published BioData schema changes:\n" + "\n".join(problems))
    print(f"BioData schema majors: {label} checked against {len(current)} current schemas")


if __name__ == "__main__":
    main()
