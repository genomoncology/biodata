"""Assign stable public IDs and compare generated schemas with Git's copies."""

import base64
import copy
import gzip
import json
from pathlib import Path
import re
import textwrap


def json_text(value):
    return json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + "\n"


SPELLINGS = {
    "clin-pgx": "clinpgx",
    "clin-var": "clinvar",
    "inter-pro": "interpro",
    "ref-seq": "refseq",
    "uni-prot": "uniprot",
    "wiki-pathways": "wikipathways",
}

TITLE_STEMS = {
    "ClassificationType": "clinvar-classification-type",
    "ClinvarAlleleOriginCode": "clinvar-allele-origin",
    "ClinvarReviewStatusCode": "clinvar-review-status",
    "Identifier_NonZeroU64": "identifier-nonzero-uint64",
    "PmaNumber": "fda-pma-number",
    "ProteinDomainLocation": "interpro-domain-location",
    "ProteinDomainMatch": "interpro-domain-match",
    "ProteinIsoformStatus": "uniprot-isoform-status",
    "StudyFileKind": "github-contents-entry-kind",
    "TrialArmKind": "ctgov-trial-arm-kind",
    "TrialContactRole": "ctgov-trial-contact-role",
    "TrialDateKind": "ctgov-trial-date-kind",
    "TrialInterventionKind": "ctgov-trial-intervention-kind",
    "TrialOfficialRole": "ctgov-trial-official-role",
    "TrialOutcomeKind": "ctgov-trial-outcome-kind",
    "TrialReferenceKind": "ctgov-trial-reference-kind",
    "TrialSex": "ctgov-trial-sex",
    "TrialSiteStatus": "ctgov-trial-site-status",
    "TrialUploadTime": "ctgov-trial-upload-time",
}


def slug(title):
    title = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1-\2", title)
    title = re.sub(r"([a-z0-9])([A-Z])", r"\1-\2", title)
    stem = re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
    for pieces, spelling in SPELLINGS.items():
        stem = re.sub(rf"(^|-){pieces}(?=-|$)", rf"\1{spelling}", stem)
    return stem


def default_id(name, title):
    stem = TITLE_STEMS.get(title) or slug(title)
    module, _, _ = name.partition("<")[0].rpartition("::")
    prefix = slug(module)
    if prefix and stem != prefix and not stem.startswith(prefix + "-"):
        stem = f"{prefix}-{stem}"
    return f"biodata.{stem}/1"


# These tag and payload names come from Serde's adjacent enum representation.
ENUM_PAYLOADS = {
    "kind": {"record", "relation", "value"},
    "namespace": {"id"},
    "record": {"data"},
    "system": {"code"},
}


def schema_nodes(schema, path=""):
    """Yield schema nodes and their JSON Pointers, skipping example and default data."""
    if not isinstance(schema, dict):
        return
    yield path, schema
    for keyword in ("$defs", "properties", "patternProperties", "dependentSchemas"):
        for name, child in schema.get(keyword, {}).items():
            key = name.replace("~", "~0").replace("/", "~1")
            yield from schema_nodes(child, f"{path}/{keyword}/{key}")
    for keyword in ("allOf", "anyOf", "oneOf", "prefixItems"):
        for index, child in enumerate(schema.get(keyword, [])):
            yield from schema_nodes(child, f"{path}/{keyword}/{index}")
    for keyword in ("additionalProperties", "unevaluatedProperties", "propertyNames",
                    "items", "unevaluatedItems", "contains", "not", "if", "then", "else"):
        if keyword in schema:
            yield from schema_nodes(schema[keyword], f"{path}/{keyword}")


ENUM_TAG_SUBJECTS = {
    "level": "which kind of variant or genomic subject this object describes",
    "namespace": "which database assigned the pathway identifier",
    "operator": "how the variant references in this expression are combined",
    "record": "which kind of posted trial-results record this object holds",
    "source": "which publisher supplied the phenotype record",
    "state": "whether the registry supplied a trial age limit",
    "system": "which vocabulary defines the reported code",
}

KIND_TAG_SUBJECTS = {
    "coding": "where the transcript position is measured from",
    "downstream": "where the transcript position is measured from",
    "noncoding": "where the transcript position is measured from",
    "upstream": "where the transcript position is measured from",
    "companion_diagnostic_relation": "which kind of diagnostic record this object holds",
    "device_submission": "which kind of diagnostic record this object holds",
    "gtr_test_relation": "which kind of diagnostic record this object holds",
    "gtr_test_version": "which kind of diagnostic record this object holds",
    "who_ivd_product": "which kind of diagnostic record this object holds",
    "condition": "whether the test row links a gene, condition or method",
    "gene": "whether the test row links a gene, condition or method",
    "method": "whether the test row links a gene, condition or method",
    "database": "whether the Reactome event is an identifier or an expanded record",
    "object": "whether the Reactome event is an identifier or an expanded record",
    "date": "whether the value holds a checked calendar date or the publisher's text",
    "source_text": "whether the value holds a checked calendar date or the publisher's text",
    "group": "whether the FDA table row covers an individual or a group",
    "individual": "whether the FDA table row covers an individual or a group",
}


def enum_tag_description(tag, value, alternatives):
    subject = KIND_TAG_SUBJECTS.get(value) if tag == "kind" else ENUM_TAG_SUBJECTS.get(tag)
    if subject:
        return f"Selects {subject}. This branch uses `{value}`."
    choices = ", ".join(f"`{choice}`" for choice in sorted(alternatives))
    return f"Selects among the supported values ({choices}). This branch uses `{value}`."


def describe_enum_properties(schema):
    # Schemars puts variant docs on the branch. Carry them to the synthetic
    # payload property and document fixed tags from their wire values.
    for _, node in schema_nodes(schema):
        branches = node.get("oneOf", []) + node.get("anyOf", [])
        choices = {}
        for branch in branches:
            if isinstance(branch, dict):
                for name, field in branch.get("properties", {}).items():
                    if isinstance(field, dict) and isinstance(field.get("const"), str):
                        choices.setdefault(name, set()).add(field["const"])
        for branch in branches:
            if not isinstance(branch, dict):
                continue
            properties = branch.get("properties", {})
            required = set(branch.get("required", []))
            description = branch.get("description")
            if len(properties) == 1 and branch.get("additionalProperties") is False and description:
                for name in required & properties.keys():
                    properties[name].setdefault("description", description)
            for tag in required & properties.keys():
                field = properties[tag]
                if not isinstance(field, dict) or not isinstance(field.get("const"), str):
                    continue
                value = field["const"]
                field.setdefault("description", enum_tag_description(tag, value, choices[tag]))
                if description:
                    for payload in ENUM_PAYLOADS.get(tag, set()) & required & properties.keys():
                        properties[payload].setdefault("description", description)


# JavaScript's largest exact integer. Every published 64-bit integer states it, and the Rust
# readers refuse a larger value (crates/biodata/src/safe_integer.rs).
SAFE_INTEGER = 9007199254740991


def bound_wide_integers(node):
    """Bound every 64-bit integer schema to the safe range, keeping any tighter bound."""
    if isinstance(node, dict):
        if node.get("format") in ("uint64", "int64"):
            node["maximum"] = min(node.get("maximum", SAFE_INTEGER), SAFE_INTEGER)
            if node["format"] == "int64":
                node["minimum"] = max(node.get("minimum", -SAFE_INTEGER), -SAFE_INTEGER)
        for child in node.values():
            bound_wide_integers(child)
    elif isinstance(node, list):
        for child in node:
            bound_wide_integers(child)


def definition_references(node, found):
    """Collect the definition names that `$ref`s anywhere inside `node` point to."""
    if isinstance(node, dict):
        reference = node.get("$ref")
        if isinstance(reference, str) and reference.startswith("#/$defs/"):
            name = reference.removeprefix("#/$defs/").split("/")[0]
            found.append(name.replace("~1", "/").replace("~0", "~"))
        for child in node.values():
            definition_references(child, found)
    elif isinstance(node, list):
        for child in node:
            definition_references(child, found)


def drop_unreached_definitions(schema):
    """Drop every definition no `$ref` reaches from the root, directly or through kept ones."""
    definitions = schema.get("$defs")
    if not definitions:
        return
    pending = []
    for key, child in schema.items():
        if key != "$defs":
            definition_references(child, pending)
    kept = set()
    while pending:
        name = pending.pop()
        if name in definitions and name not in kept:
            kept.add(name)
            definition_references(definitions[name], pending)
    schema["$defs"] = {name: body for name, body in definitions.items() if name in kept}
    if not schema["$defs"]:
        del schema["$defs"]


# These words do not add meaning to the property name by themselves.
DESCRIPTION_FILLER = set("""
    a an the as text string value native source reported original publisher published
    supplied recorded when given provided optional of from exact checked canonical field
    in its this label code name id identifier flag
""".split())


# These stock phrases can follow any property name, so they say nothing about it.
STOCK_PHRASES = re.compile(r"""
    an\ empty\ string\ differs\ from\ an\ absent\ value\.?
    | \bas\ (?:text|reported|supplied|given|published|recorded)\b
""", re.IGNORECASE | re.VERBOSE)


def description_words(text):
    text = STOCK_PHRASES.sub(" ", text)
    separated = re.sub(r"([a-z0-9])([A-Z])", r"\1 \2", text)
    return set(re.findall(r"[^\W_]+", separated.casefold()))


def check_property_descriptions(directory):
    problems = []
    count = 0
    for path in sorted(directory.glob("*.schema.json")):
        for pointer, node in schema_nodes(json.loads(path.read_text())):
            for name, field in node.get("properties", {}).items():
                count += 1
                description = field.get("description") if isinstance(field, dict) else None
                key = name.replace("~", "~0").replace("/", "~1")
                location = f"{path.name}#{pointer}/properties/{key}"
                if not isinstance(description, str) or not description.strip():
                    problems.append(f"{location}: missing description")
                elif not (description_words(description) - description_words(name) - DESCRIPTION_FILLER):
                    problems.append(f"{location}: description only restates the property name")
    if problems:
        raise SystemExit(f"{len(problems)} schema properties need better descriptions:\n"
                         + "\n".join(problems[:20]))
    print(f"BioData schema descriptions: {count} properties checked")


def schema_files(directory, exported):
    # The checked-in registry is the authority for IDs already assigned.
    owners = json.loads((directory / "ids.json").read_text())
    by_type = {}
    for schema_id, owner in owners.items():
        if not re.fullmatch(r"biodata\.[a-z0-9-]+/[1-9][0-9]*", schema_id):
            raise SystemExit(f"Invalid BioData schema ID: {schema_id}")
        name = owner["type"]
        if name in by_type:
            raise SystemExit(f"Duplicate schema type: {name}")
        if name not in exported:
            raise SystemExit(f"{schema_id}: registered Rust type {name} is missing. "
                             "Edit schemas/ids.json explicitly for a rename or removal.")
        title = exported[name]["schema"].get("title")
        if title != owner["schema_name"]:
            raise SystemExit(f"{schema_id} title changed: {owner['schema_name']} -> {title}")
        by_type[name] = schema_id
    files = {}
    ids = []
    for name, value in exported.items():
        title = value["schema"]["title"]
        schema_id = by_type.get(name) or default_id(name, title)
        if schema_id not in owners:
            owners[schema_id] = {"type": name, "schema_name": title}
        if owners[schema_id]["type"] != name:
            raise SystemExit(f"Duplicate BioData schema ID {schema_id}: {name}")
        schema = copy.deepcopy(value["schema"])
        describe_enum_properties(schema)
        bound_wide_integers(schema)
        drop_unreached_definitions(schema)
        schema["$id"] = schema_id
        ids.append(schema_id)
        files[schema_file(schema_id)] = json_text(schema)
    files[PUBLISHED_LIST] = published_list(ids)
    files["ids.json"] = json_text(owners)
    return files


# The crate's `schema::published()` includes this file, so the crate carries the same bytes.
PUBLISHED_LIST = "published.rs"


def schema_file(schema_id):
    return schema_id.replace("/", "-") + ".schema.json"


def published_list(schema_ids):
    pairs = "".join(f'    ("{schema_id}", include_str!("{schema_file(schema_id)}")),\n'
                    for schema_id in sorted(schema_ids))
    return ("// Generated by `make update-schemas`: every published schema ID with its document.\n"
            "&[\n" + pairs + "]\n")


def crate_files(files):
    """The crate folder's own copy: the documents and the list that includes them."""
    return {name: content for name, content in files.items() if name != "ids.json"}


def checked_in_schemas(directory: Path, exported, action, crate_copy: Path):
    files = schema_files(directory, exported)
    # A vendored or packaged crate holds only its own folder, so it carries a copy.
    targets = [(directory, {name: content for name, content in files.items()
                            if name != PUBLISHED_LIST}),
               (crate_copy, crate_files(files))]
    stale = sorted(str(path) for folder, wanted in targets
                   for path in list(folder.glob("*.schema.json")) + [folder / PUBLISHED_LIST]
                   if path.is_file() and path.name not in wanted)
    if action == "check":
        changed = sorted(str(folder / name) for folder, wanted in targets
                         for name, content in wanted.items()
                         if not (folder / name).is_file() or (folder / name).read_text() != content)
        if stale or changed:
            raise SystemExit("Run make update-schemas. Missing or changed: "
                             + ", ".join(changed) + ". Obsolete: " + ", ".join(stale))
        check_property_descriptions(directory)
    elif action == "write":
        for path in stale:
            Path(path).unlink()
        for folder, wanted in targets:
            folder.mkdir(parents=True, exist_ok=True)
            for name, content in wanted.items():
                (folder / name).write_text(content)
    else:
        del files[PUBLISHED_LIST]
        encoded = base64.b64encode(gzip.compress(json_text(files).encode(), mtime=0)).decode()
        for line in textwrap.wrap(encoded, 1000):
            print("SCHEMA_BUNDLE " + line)
    roots = sum(name.endswith(".schema.json") for name in files)
    print(f"BioData schemas: {roots} roots, {action}")
