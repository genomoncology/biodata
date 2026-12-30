"""Exercise the published-schema major rule with synthetic documents and Git repos."""

import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("check-schema-majors.py")
ROOT = SCRIPT.parents[1]

BASELINE = {
    "$id": "biodata.synthetic/1",
    "description": "A synthetic record.",
    "type": "object",
    "properties": {
        "count": {
            "description": "Measured item count.",
            "anyOf": [{"$ref": "#/$defs/Count"}, {"type": "null"}],
        },
        "label": {
            "description": "Human label.",
            "type": "string",
        },
        "status": {
            "description": "Status code.",
            "$ref": "#/$defs/Status",
        },
        "statement_unmapped": {
            "description": "True when no common subject fits.",
            "type": "boolean",
            "default": True,
        },
        "tagged": {
            "description": "Internally tagged choice.",
            "$ref": "#/$defs/Tagged",
        },
        "edit": {
            "description": "Externally tagged choice.",
            "$ref": "#/$defs/Edit",
        },
        "untagged": {
            "description": "Untagged choice.",
            "$ref": "#/$defs/Untagged",
        },
    },
    "required": ["label"],
    "$defs": {
        "Count": {
            "description": "Non-negative integer count.",
            "type": "integer",
            "minimum": 0,
        },
        "Status": {
            "description": "Known status words.",
            "type": "string",
            "enum": ["alpha", "gamma"],
            "x-enum-descriptions": [
                "First status.",
                "Third status.",
            ],
        },
        "Tagged": {
            "description": "Choice discriminated by kind.",
            "oneOf": [
                {
                    "description": "Variant A.",
                    "type": "object",
                    "properties": {
                        "kind": {"const": "a", "type": "string"},
                        "value": {"type": "string"},
                    },
                    "required": ["kind", "value"],
                },
                {
                    "description": "Variant B.",
                    "type": "object",
                    "properties": {
                        "kind": {"const": "b", "type": "string"},
                        "amount": {"type": "integer"},
                    },
                    "required": ["kind", "amount"],
                },
            ],
        },
        "Edit": {
            "description": "Externally tagged edit.",
            "oneOf": [
                {
                    "description": "Inserted bases.",
                    "type": "object",
                    "additionalProperties": False,
                    "properties": {
                        "insertion": {"type": "string"},
                    },
                    "required": ["insertion"],
                },
                {
                    "description": "Inverted sequence.",
                    "type": "string",
                    "const": "inversion",
                },
            ],
        },
        "Untagged": {
            "description": "Untagged union of objects.",
            "anyOf": [
                {
                    "type": "object",
                    "properties": {"start": {"type": "integer"}},
                    "required": ["start"],
                },
                {
                    "type": "object",
                    "properties": {"name": {"type": "string"}},
                    "required": ["name"],
                },
            ],
        },
    },
    "additionalProperties": False,
}


def review_table(rows):
    header = (
        "| Schema | Path | Change | Older reader misreads | Source | Reason |\n"
        "|---|---|---|---|---|---|\n"
    )
    body = "".join(
        f"| `{schema}` | `{path}` | {change} | {misreads} | `{source}` | {reason} |\n"
        for schema, path, change, misreads, source, reason in rows
    )
    return header + body


def ticket_text(approval="Type review: yes, by an outside reviewer, 2026-12-30. Checked.", extra_body=""):
    lines = ["# 0999 — Synthetic ticket\n", "\nStatus: OPEN.\n", "\n## Type review\n\n"]
    if extra_body:
        lines.append(extra_body + "\n")
    if approval:
        lines.append(approval + "\n")
    return "".join(lines)


def with_id(schema, schema_id):
    updated = copy.deepcopy(schema)
    updated["$id"] = schema_id
    return updated


def git_run(repo, *args):
    return subprocess.run(
        ["git", "-C", str(repo), *args],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()


def commit_schemas(repo, schemas, message):
    schemas_dir = repo / "schemas"
    if schemas_dir.exists():
        for old in schemas_dir.glob("*.schema.json"):
            old.unlink()
    else:
        schemas_dir.mkdir()
    for schema in schemas:
        filename = schema["$id"].replace("/", "-") + ".schema.json"
        (schemas_dir / filename).write_text(json.dumps(schema))
    git_run(repo, "add", "-A", "schemas")
    git_run(repo, "-c", "user.name=test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", message)
    return git_run(repo, "rev-parse", "HEAD")


class SchemaMajorTest(unittest.TestCase):
    def run_check(
        self,
        current,
        baseline=None,
        review_rows=None,
        approval="Type review: yes, by an outside reviewer, 2026-12-30. Checked.",
        include_ticket=True,
        ticket_body="",
        dir_prefix="",
    ):
        baseline_docs = [BASELINE] if baseline is None else (
            baseline if isinstance(baseline, list) else [baseline]
        )
        current_docs = current if isinstance(current, list) else [current]
        with tempfile.TemporaryDirectory(prefix=dir_prefix) as temp:
            root = Path(temp)
            for name, docs in [("baseline", baseline_docs), ("current", current_docs)]:
                directory = root / name
                directory.mkdir()
                for schema in docs:
                    filename = schema["$id"].replace("/", "-") + ".schema.json"
                    (directory / filename).write_text(json.dumps(schema))
            tickets_dir = root / "tickets"
            tickets_dir.mkdir()
            if include_ticket:
                (tickets_dir / "0999-synthetic.md").write_text(
                    ticket_text(approval=approval, extra_body=ticket_body)
                )
            reviews_path = root / "reviews.md"
            if review_rows is not None:
                reviews_path.write_text(review_table(review_rows))
            return subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT),
                    "--baseline",
                    str(root / "baseline"),
                    "--current",
                    str(root / "current"),
                    "--tickets",
                    str(tickets_dir),
                    "--reviews",
                    str(reviews_path),
                ],
                capture_output=True,
                text=True,
            )

    def assert_must_bump(self, changed, expected_error="", **kwargs):
        stayed = self.run_check(with_id(changed, "biodata.synthetic/1"), **kwargs)
        self.assertNotEqual(stayed.returncode, 0, f"expected /1 refusal, got ok: {stayed.stdout}")
        if expected_error:
            self.assertIn(expected_error, stayed.stderr)
        bumped = self.run_check(with_id(changed, "biodata.synthetic/2"), **kwargs)
        self.assertEqual(bumped.returncode, 0, f"expected /2 pass, got: {bumped.stderr}")

    def assert_must_stay(self, changed, **kwargs):
        stayed = self.run_check(with_id(changed, "biodata.synthetic/1"), **kwargs)
        self.assertEqual(stayed.returncode, 0, f"expected /1 pass, got: {stayed.stderr}")
        bumped = self.run_check(with_id(changed, "biodata.synthetic/2"), **kwargs)
        self.assertNotEqual(bumped.returncode, 0, f"expected /2 refusal, got ok: {bumped.stdout}")
        self.assertIn("without a misreading change", bumped.stderr)

    # Row 1: field removed, renamed or given another meaning; word given another meaning -> up
    def test_row1_field_removed_or_renamed_must_bump(self):
        removed = copy.deepcopy(BASELINE)
        del removed["properties"]["count"]
        self.assert_must_bump(removed, "/properties/count")

        renamed = copy.deepcopy(BASELINE)
        renamed["properties"]["title_text"] = renamed["properties"].pop("label")
        renamed["required"] = ["title_text"]
        self.assert_must_bump(renamed, "/properties/label")

    def test_row1_field_description_changed_requires_review_judgment(self):
        changed = copy.deepcopy(BASELINE)
        changed["properties"]["label"]["description"] = "Primary identifier instead of label."

        for sid in ("biodata.synthetic/1", "biodata.synthetic/2"):
            res = self.run_check(with_id(changed, sid))
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("/properties/label/description", res.stderr)

        self.assert_must_bump(
            changed,
            "/properties/label/description",
            review_rows=[
                ("biodata.synthetic/1", "/properties/label/description", "description", "yes", "0999", "Field meaning changed."),
            ],
        )
        self.assert_must_stay(
            changed,
            review_rows=[
                ("biodata.synthetic/1", "/properties/label/description", "description", "no", "0999", "Wording fix only."),
            ],
        )

    def test_row1_word_description_changed_requires_review_judgment(self):
        changed = copy.deepcopy(BASELINE)
        changed["$defs"]["Status"]["x-enum-descriptions"][0] = "Updated meaning for alpha."

        for sid in ("biodata.synthetic/1", "biodata.synthetic/2"):
            res = self.run_check(with_id(changed, sid))
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("/$defs/Status/x-enum-descriptions/alpha", res.stderr)

        self.assert_must_bump(
            changed,
            "/$defs/Status/x-enum-descriptions/alpha",
            review_rows=[
                ("biodata.synthetic/1", "/$defs/Status/x-enum-descriptions/alpha", "word description", "yes", "0999", "Word meaning changed."),
            ],
        )
        self.assert_must_stay(
            changed,
            review_rows=[
                ("biodata.synthetic/1", "/$defs/Status/x-enum-descriptions/alpha", "word description", "no", "0999", "Wording clarified."),
            ],
        )

    # Row 2: required <-> optional, nullable, or another type -> up
    def test_row2_required_optional_nullable_and_type_changes_must_bump(self):
        req_to_opt = copy.deepcopy(BASELINE)
        req_to_opt["required"] = []
        self.assert_must_bump(req_to_opt, "/required")

        opt_to_req = copy.deepcopy(BASELINE)
        opt_to_req["required"] = ["label", "count"]
        self.assert_must_bump(opt_to_req, "/required")

        new_req = copy.deepcopy(BASELINE)
        new_req["properties"]["name"] = {"type": "string", "description": "Required name."}
        new_req["required"] = ["label", "name"]
        self.assert_must_bump(new_req, "/properties/name")

        nullable_type = copy.deepcopy(BASELINE)
        nullable_type["properties"]["label"]["type"] = ["string", "null"]
        self.assert_must_bump(nullable_type, "/properties/label/type")

        nullable_anyof = copy.deepcopy(BASELINE)
        nullable_anyof["$defs"]["Edit"]["oneOf"][0]["properties"]["insertion"] = {
            "anyOf": [{"type": "string"}, {"type": "null"}]
        }
        self.assert_must_bump(nullable_anyof, "/$defs/Edit/oneOf/0/properties/insertion")

        other_type = copy.deepcopy(BASELINE)
        other_type["$defs"]["Count"]["type"] = "string"
        self.assert_must_bump(other_type, "/$defs/Count/type")

        tightened = copy.deepcopy(BASELINE)
        tightened["$defs"]["Count"]["maximum"] = 10
        self.assert_must_bump(tightened, "/$defs/Count/maximum")

    # Row 3: word or kind taken out of a list or choice -> up
    def test_row3_removed_word_or_choice_kind_must_bump(self):
        word_removed = copy.deepcopy(BASELINE)
        word_removed["$defs"]["Status"]["enum"] = ["alpha"]
        word_removed["$defs"]["Status"]["x-enum-descriptions"] = ["First status."]
        self.assert_must_bump(word_removed, "/$defs/Status/enum")

        internal_removed = copy.deepcopy(BASELINE)
        internal_removed["$defs"]["Tagged"]["oneOf"] = [internal_removed["$defs"]["Tagged"]["oneOf"][0]]
        self.assert_must_bump(internal_removed, "/$defs/Tagged/oneOf")

        external_removed = copy.deepcopy(BASELINE)
        external_removed["$defs"]["Edit"]["oneOf"] = [external_removed["$defs"]["Edit"]["oneOf"][0]]
        self.assert_must_bump(external_removed, "/$defs/Edit/oneOf")

        untagged_removed = copy.deepcopy(BASELINE)
        untagged_removed["$defs"]["Untagged"]["anyOf"] = [untagged_removed["$defs"]["Untagged"]["anyOf"][0]]
        self.assert_must_bump(untagged_removed, "/$defs/Untagged/anyOf")

    # Row 4: another default -> up
    def test_row4_changed_added_or_removed_default_must_bump(self):
        flipped = copy.deepcopy(BASELINE)
        flipped["properties"]["statement_unmapped"]["default"] = False
        self.assert_must_bump(flipped, "/properties/statement_unmapped/default")

        removed = copy.deepcopy(BASELINE)
        del removed["properties"]["statement_unmapped"]["default"]
        self.assert_must_bump(removed, "/properties/statement_unmapped/default")

        added = copy.deepcopy(BASELINE)
        added["properties"]["label"]["default"] = ""
        self.assert_must_bump(added, "/properties/label/default")

    # Row 5: new kind in an untagged choice -> up
    def test_row5_new_kind_in_untagged_choice_must_bump(self):
        changed = copy.deepcopy(BASELINE)
        changed["$defs"]["Untagged"]["anyOf"].append(
            {
                "type": "object",
                "properties": {"code": {"type": "string"}},
                "required": ["code"],
            }
        )
        self.assert_must_bump(changed, "/$defs/Untagged/anyOf")

    # Row 6: new optional field that turns the record around (e.g. negated) -> up
    def test_row6_reversing_new_optional_field_must_bump(self):
        changed = copy.deepcopy(BASELINE)
        changed["properties"]["negated"] = {
            "description": "True when the assertion is negated.",
            "type": "boolean",
        }
        for sid in ("biodata.synthetic/1", "biodata.synthetic/2"):
            res = self.run_check(with_id(changed, sid))
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("/properties/negated", res.stderr)

        self.assert_must_bump(
            changed,
            "/properties/negated",
            review_rows=[
                ("biodata.synthetic/1", "/properties/negated", "new optional field", "yes", "0999", "Dropping negated flips the claim."),
            ],
        )

    # Row 7: any other new optional field -> stays
    def test_row7_benign_new_optional_field_must_stay(self):
        changed = copy.deepcopy(BASELINE)
        changed["properties"]["rows"] = {"$ref": "#/$defs/Rows", "description": "Extra rows."}
        changed["$defs"]["Rows"] = {"type": "array", "items": {"type": "string"}}

        unreviewed = self.run_check(with_id(changed, "biodata.synthetic/1"))
        self.assertNotEqual(unreviewed.returncode, 0)
        self.assertIn("/properties/rows", unreviewed.stderr)

        self.assert_must_stay(
            changed,
            review_rows=[
                ("biodata.synthetic/1", "/properties/rows", "new optional field", "no", "0999", "Dropping rows leaves the record intact."),
            ],
        )

    # Row 8: new word in a list, or new kind in a tagged choice -> stays
    def test_row8_new_enum_word_inserted_in_middle_must_stay(self):
        changed = copy.deepcopy(BASELINE)
        changed["$defs"]["Status"]["enum"] = ["alpha", "beta", "gamma"]
        changed["$defs"]["Status"]["x-enum-descriptions"] = [
            "First status.",
            "Second status.",
            "Third status.",
        ]
        self.assert_must_stay(changed)

    def test_row8_new_enum_word_without_descriptions_must_stay(self):
        base = {"$id": "biodata.synthetic/1", "type": "string", "enum": ["a", "b"]}
        changed = {**base, "enum": ["a", "b", "c"]}
        self.assert_must_stay(changed, baseline=base)

    def test_row8_new_kind_in_internally_tagged_choice_must_stay(self):
        changed = copy.deepcopy(BASELINE)
        changed["$defs"]["Tagged"]["oneOf"].append(
            {
                "description": "Variant C.",
                "type": "object",
                "properties": {
                    "kind": {"const": "c", "type": "string"},
                    "flag": {"type": "boolean"},
                },
                "required": ["kind", "flag"],
            }
        )
        self.assert_must_stay(changed)

    def test_row8_new_kind_in_externally_tagged_choice_must_stay(self):
        changed = copy.deepcopy(BASELINE)
        changed["$defs"]["Edit"]["oneOf"].append(
            {
                "description": "Repeated DNA unit.",
                "type": "object",
                "additionalProperties": False,
                "properties": {
                    "repeat": {
                        "type": "object",
                        "properties": {"count": {"type": "integer", "minimum": 1}},
                        "required": ["count"],
                    }
                },
                "required": ["repeat"],
            }
        )
        self.assert_must_stay(changed)

        with_unit = copy.deepcopy(changed)
        with_unit["$defs"]["Edit"]["oneOf"].append(
            {"description": "Unknown edit.", "type": "string", "const": "unknown"}
        )
        self.assert_must_stay(with_unit)

    def test_addition_inside_not_subschema_must_bump(self):
        base = {"$id": "biodata.synthetic/1", "type": "object", "not": {"type": "string", "enum": ["a"]}}
        changed = {"$id": "biodata.synthetic/1", "type": "object", "not": {"type": "string", "enum": ["a", "b"]}}
        self.assert_must_bump(changed, "/not/enum", baseline=base)

    # Real Git multi-pin, one-bump-at-most, and no-going-back rules
    def test_git_multi_pin_collision_and_at_most_one_bump(self):
        pin1_doc = with_id(BASELINE, "biodata.synthetic/4")
        pin2_doc = copy.deepcopy(pin1_doc)
        pin2_doc["$defs"]["Edit"]["oneOf"][0]["properties"]["insertion"] = {
            "anyOf": [{"type": "string"}, {"type": "null"}]
        }
        current_doc = copy.deepcopy(pin2_doc)
        current_doc["$defs"]["Edit"]["oneOf"].append({"type": "string", "const": "repeat"})

        with tempfile.TemporaryDirectory() as temp:
            repo = Path(temp)
            git_run(repo, "init", "-q")
            pin1 = commit_schemas(repo, [pin1_doc], "Pin 1")
            pin2 = commit_schemas(repo, [pin2_doc], "Pin 2")
            pins_path = repo / "schemas" / "pins.json"
            pins_path.write_text(json.dumps([pin1, pin2]))
            (repo / "tickets").mkdir()

            def run_with_major(major):
                cur_dir = repo / f"current-{major}"
                cur_dir.mkdir()
                doc = with_id(current_doc, f"biodata.synthetic/{major}")
                (cur_dir / f"biodata.synthetic-{major}.schema.json").write_text(json.dumps(doc))
                return subprocess.run(
                    [
                        sys.executable, str(SCRIPT),
                        "--repo", str(repo),
                        "--pins", str(pins_path),
                        "--current", str(cur_dir),
                        "--tickets", str(repo / "tickets"),
                        "--reviews", str(repo / "schemas" / "reviews.md"),
                    ],
                    capture_output=True, text=True,
                )

            self.assertNotEqual(run_with_major(3).returncode, 0)
            stayed = run_with_major(4)
            self.assertNotEqual(stayed.returncode, 0)
            self.assertIn("needs a new major ID", stayed.stderr)
            bumped = run_with_major(5)
            self.assertEqual(bumped.returncode, 0, bumped.stderr)
            double = run_with_major(6)
            self.assertNotEqual(double.returncode, 0)
            self.assertIn("more than once", double.stderr)

    # Missing history vs missing pinned commit rules
    def test_copy_without_git_or_empty_head_tree_prints_note_and_exits_zero(self):
        fake_pin = "a" * 40
        for mode in ("no_git", "empty_head"):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as temp:
                repo = Path(temp)
                if mode == "empty_head":
                    git_run(repo, "init", "-q")
                    git_run(
                        repo, "-c", "user.name=quick", "-c", "user.email=quick@localhost",
                        "commit", "-q", "--allow-empty", "-m", "Placeholder for quick builds",
                    )
                schemas_dir = repo / "schemas"
                schemas_dir.mkdir()
                (schemas_dir / "biodata.synthetic-1.schema.json").write_text(json.dumps(BASELINE))
                pins_path = schemas_dir / "pins.json"
                pins_path.write_text(json.dumps([fake_pin]))
                (repo / "tickets").mkdir()
                result = subprocess.run(
                    [
                        sys.executable, str(SCRIPT),
                        "--repo", str(repo),
                        "--pins", str(pins_path),
                        "--current", str(schemas_dir),
                        "--tickets", str(repo / "tickets"),
                        "--reviews", str(schemas_dir / "reviews.md"),
                    ],
                    capture_output=True, text=True,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(
                    result.stdout.strip(),
                    "not checked here: this copy has no history; the landing check does it",
                )

    def test_head_with_files_and_missing_pinned_commit_fails_naming_commit_and_fetch(self):
        missing_pin = "deadbeef" * 5
        with tempfile.TemporaryDirectory() as temp:
            repo = Path(temp)
            git_run(repo, "init", "-q")
            commit_schemas(repo, [BASELINE], "Initial commit with files")
            pins_path = repo / "schemas" / "pins.json"
            pins_path.write_text(json.dumps([missing_pin]))
            (repo / "tickets").mkdir()
            result = subprocess.run(
                [
                    sys.executable, str(SCRIPT),
                    "--repo", str(repo),
                    "--pins", str(pins_path),
                    "--current", str(repo / "schemas"),
                    "--tickets", str(repo / "tickets"),
                    "--reviews", str(repo / "schemas" / "reviews.md"),
                ],
                capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, 1)
            self.assertIn(missing_pin, result.stderr)
            self.assertIn("git fetch", result.stderr)

    def test_unchanged_schema_cannot_bump(self):
        bumped = self.run_check(with_id(BASELINE, "biodata.synthetic/2"))
        self.assertNotEqual(bumped.returncode, 0)
        self.assertIn("without a misreading change", bumped.stderr)

    def test_rejects_a_family_disappearing(self):
        result = self.run_check(with_id(BASELINE, "biodata.other/1"))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("biodata.synthetic/1 is missing a replacement", result.stderr)

    def test_reviewed_retirement_allows_disappearing_family_and_requires_approval(self):
        rows = [
            ("biodata.synthetic/1", "/", "retired", "yes", "0999", "Replaced by another record."),
        ]

        # Open ticket with Type review: yes -> passes.
        approved = self.run_check(
            with_id(BASELINE, "biodata.other/1"),
            review_rows=rows,
            approval="Type review: yes, by reviewer, 2026-12-30. Approved.",
            include_ticket=True,
        )
        self.assertEqual(approved.returncode, 0, approved.stderr)

        # Landed ticket (file deleted) -> passes.
        landed = self.run_check(
            with_id(BASELINE, "biodata.other/1"),
            review_rows=rows,
            include_ticket=False,
        )
        self.assertEqual(landed.returncode, 0, landed.stderr)

        # Open ticket without Type review: yes -> fails naming the ticket.
        unapproved = self.run_check(
            with_id(BASELINE, "biodata.other/1"),
            review_rows=rows,
            approval=None,
            include_ticket=True,
        )
        self.assertNotEqual(unapproved.returncode, 0)
        self.assertIn("0999-synthetic.md", unapproved.stderr)

        # Still present in current -> dead retirement row fails loudly.
        still_present = self.run_check(
            with_id(BASELINE, "biodata.synthetic/1"),
            review_rows=rows,
            include_ticket=False,
        )
        self.assertNotEqual(still_present.returncode, 0)
        self.assertIn("dead review row", still_present.stderr)

        # Retirement row must have path `/` and older reader misreads = `yes`.
        wrong_path = self.run_check(
            with_id(BASELINE, "biodata.other/1"),
            review_rows=[
                ("biodata.synthetic/1", "/properties/label", "retired", "yes", "0999", "Bad path."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(wrong_path.returncode, 0)

        wrong_misreads = self.run_check(
            with_id(BASELINE, "biodata.other/1"),
            review_rows=[
                ("biodata.synthetic/1", "/", "retired", "no", "0999", "Retiring breaks readers."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(wrong_misreads.returncode, 0)

        # Major number going backwards while family still exists is still rejected.
        downgraded = self.run_check(
            with_id(BASELINE, "biodata.synthetic/1"),
            baseline=with_id(BASELINE, "biodata.synthetic/2"),
            review_rows=[
                ("biodata.synthetic/2", "/", "retired", "yes", "0999", "Cannot downgrade."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(downgraded.returncode, 0)
        self.assertIn("biodata.synthetic/2 is missing a replacement", downgraded.stderr)

    # Single place for rulings (reviews.md) and ticket approval gating
    def test_reviews_md_with_open_ticket_yes_and_deleted_ticket_pass_and_without_yes_fails(self):
        changed = copy.deepcopy(BASELINE)
        changed["properties"]["note"] = {"type": "string", "description": "Optional note."}
        rows = [("biodata.synthetic/1", "/properties/note", "new optional field", "no", "0999", "Benign note.")]

        # Row in reviews.md + open ticket with Type review: yes -> passes.
        approved = self.run_check(
            with_id(changed, "biodata.synthetic/1"),
            review_rows=rows,
            approval="Type review: yes, by reviewer, 2026-12-30. Approved.",
            include_ticket=True,
        )
        self.assertEqual(approved.returncode, 0, approved.stderr)

        # Same with ticket file deleted (landed ticket) -> passes.
        deleted_ticket = self.run_check(
            with_id(changed, "biodata.synthetic/1"),
            review_rows=rows,
            include_ticket=False,
        )
        self.assertEqual(deleted_ticket.returncode, 0, deleted_ticket.stderr)

        # Open ticket without Type review: yes -> fails and names the ticket.
        missing_yes = self.run_check(
            with_id(changed, "biodata.synthetic/1"),
            review_rows=rows,
            approval=None,
            include_ticket=True,
        )
        self.assertNotEqual(missing_yes.returncode, 0)
        self.assertIn("0999-synthetic.md", missing_yes.stderr)

        # Open ticket with Type review: no -> fails and names the ticket.
        denied = self.run_check(
            with_id(changed, "biodata.synthetic/1"),
            review_rows=rows,
            approval="Type review: no, by reviewer, 2026-12-30. Needs more detail.",
            include_ticket=True,
        )
        self.assertNotEqual(denied.returncode, 0)
        self.assertIn("0999-synthetic.md", denied.stderr)

    def test_table_only_in_ticket_fails(self):
        changed = copy.deepcopy(BASELINE)
        changed["properties"]["note"] = {"type": "string", "description": "Optional note."}
        ticket_only_table = review_table([
            ("biodata.synthetic/1", "/properties/note", "new optional field", "no", "0999", "Benign note."),
        ])
        res = self.run_check(
            with_id(changed, "biodata.synthetic/1"),
            review_rows=None,
            approval="Type review: yes, by reviewer, 2026-12-30. Approved.",
            include_ticket=True,
            ticket_body=ticket_only_table,
        )
        self.assertNotEqual(res.returncode, 0)
        self.assertIn("needs a type review judgment", res.stderr)
        self.assertIn("/properties/note", res.stderr)

    def test_dead_review_rows_fail_and_are_named(self):
        # Row whose path matches no difference to any pin fails.
        stale_path = self.run_check(
            with_id(BASELINE, "biodata.synthetic/1"),
            review_rows=[
                ("biodata.synthetic/1", "/properties/note", "new optional field", "no", "0999", "No longer differs."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(stale_path.returncode, 0)
        self.assertIn("biodata.synthetic/1", stale_path.stderr)
        self.assertIn("/properties/note", stale_path.stderr)

        # Row whose schema matches no pinned schema fails.
        stale_schema = self.run_check(
            with_id(BASELINE, "biodata.synthetic/1"),
            review_rows=[
                ("biodata.old-family/1", "/properties/note", "new optional field", "no", "0999", "Pin moved past it."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(stale_schema.returncode, 0)
        self.assertIn("biodata.old-family/1", stale_schema.stderr)
        self.assertIn("/properties/note", stale_schema.stderr)

        # Row whose change kind does not match the actual difference fails.
        changed = copy.deepcopy(BASELINE)
        changed["properties"]["note"] = {"type": "string", "description": "Optional note."}
        wrong_kind = self.run_check(
            with_id(changed, "biodata.synthetic/1"),
            review_rows=[
                ("biodata.synthetic/1", "/properties/note", "description", "no", "0999", "Wrong kind."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(wrong_kind.returncode, 0)
        self.assertIn("/properties/note", wrong_kind.stderr)

    def test_duplicate_malformed_and_default_waiver_reviews_fail_loudly(self):
        changed = copy.deepcopy(BASELINE)
        changed["properties"]["note"] = {"type": "string", "description": "Optional note."}
        duplicate = self.run_check(
            with_id(changed, "biodata.synthetic/1"),
            review_rows=[
                ("biodata.synthetic/1", "/properties/note", "new optional field", "no", "0999", "First."),
                ("biodata.synthetic/1", "/properties/note", "new optional field", "yes", "0999", "Second."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(duplicate.returncode, 0)

        malformed = self.run_check(
            with_id(changed, "biodata.synthetic/1"),
            review_rows=[
                ("biodata.synthetic/1", "/properties/note", "new optional field", "maybe", "0999", "Not yes or no."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(malformed.returncode, 0)

        waive_default = self.run_check(
            with_id(BASELINE, "biodata.synthetic/1"),
            review_rows=[
                ("biodata.synthetic/1", "/properties/statement_unmapped/default", "default", "no", "0999", "Invalid."),
            ],
            include_ticket=False,
        )
        self.assertNotEqual(waive_default.returncode, 0)

    def test_change_inside_nullable_ref_definition_is_detected(self):
        base = {
            "$id": "biodata.synthetic/1",
            "type": "object",
            "properties": {"nested": {"anyOf": [{"$ref": "#/$defs/Inner"}, {"type": "null"}]}},
            "$defs": {
                "Inner": {
                    "type": "object",
                    "properties": {"val": {"type": "string"}},
                    "required": ["val"],
                }
            },
        }
        changed = copy.deepcopy(base)
        changed["$defs"]["Inner"]["properties"]["val"] = {"anyOf": [{"type": "string"}, {"type": "null"}]}
        self.assert_must_bump(changed, "/$defs/Inner/properties/val/anyOf", baseline=base)

    # Tool safety & awkward cases
    def test_paths_with_spaces_and_empty_baseline_fail_loudly(self):
        ok = self.run_check(with_id(BASELINE, "biodata.synthetic/1"), dir_prefix="dir with spaces ")
        self.assertEqual(ok.returncode, 0, ok.stderr)

        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "empty").mkdir()
            (root / "current").mkdir()
            (root / "current" / "biodata.synthetic-1.schema.json").write_text(json.dumps(BASELINE))
            empty = subprocess.run(
                [sys.executable, str(SCRIPT), "--baseline", str(root / "empty"), "--current", str(root / "current")],
                capture_output=True, text=True,
            )
            self.assertNotEqual(empty.returncode, 0)

    def test_repository_schemas_pass_default_check(self):
        result = subprocess.run([sys.executable, str(SCRIPT)], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        has_tree = (
            (ROOT / ".git").exists()
            and bool(subprocess.run(["git", "-C", str(ROOT), "ls-tree", "HEAD"], capture_output=True, text=True).stdout.strip())
        )
        if has_tree:
            self.assertIn("3 pinned commit(s)", result.stdout)
        else:
            self.assertEqual(
                result.stdout.strip(),
                "not checked here: this copy has no history; the landing check does it",
            )


if __name__ == "__main__":
    unittest.main()
