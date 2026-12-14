"""Exercise the published-schema check with synthetic documents."""

import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("check-schema-majors.py")
SPEC = importlib.util.spec_from_file_location("check_schema_majors", SCRIPT)
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)
BASELINE = {
    "$id": "biodata.synthetic/1",
    "type": "object",
    "properties": {
        "count": {"anyOf": [{"$ref": "#/$defs/Count"}, {"type": "null"}]},
        "label": {"type": "string"},
    },
    "$defs": {"Count": {"type": "integer", "minimum": 0}},
    "additionalProperties": False,
}


class SchemaMajorTest(unittest.TestCase):
    def check(self, current):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for name, schema in [("baseline", BASELINE), ("current", current)]:
                directory = root / name
                directory.mkdir()
                filename = schema["$id"].replace("/", "-") + ".schema.json"
                (directory / filename).write_text(json.dumps(schema))
            return subprocess.run(
                [sys.executable, str(SCRIPT), "--baseline", str(root / "baseline"),
                 "--current", str(root / "current")],
                capture_output=True, text=True,
            )

    def test_rejects_a_new_maximum_under_a_published_id(self):
        current = {**BASELINE, "$defs": {"Count": {"type": "integer", "minimum": 0, "maximum": 10}}}
        result = self.check(current)
        self.assertEqual(result.returncode, 1)
        self.assertIn("biodata.synthetic/1 needs a new major ID: /$defs/Count/maximum", result.stderr)
        updated = self.check({**current, "$id": "biodata.synthetic/2"})
        self.assertEqual(updated.returncode, 0, updated.stderr)

    def test_allows_new_optional_fields_and_their_definitions(self):
        current = {
            **BASELINE,
            "description": "A synthetic count.",
            "properties": {**BASELINE["properties"], "rows": {"$ref": "#/$defs/Rows"}},
            "$defs": {**BASELINE["$defs"], "Rows": {"type": "array", "items": {"type": "string"}}},
        }
        result = self.check(current)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_rejects_a_removed_optional_field_and_a_new_required_field(self):
        current = {
            **BASELINE,
            "properties": {"count": BASELINE["properties"]["count"], "name": {"type": "string"}},
            "required": ["name"],
        }
        result = self.check(current)
        self.assertEqual(result.returncode, 1)
        self.assertIn("/properties/label", result.stderr)
        self.assertIn("/required", result.stderr)

    def test_rejects_a_family_disappearing(self):
        result = self.check({**BASELINE, "$id": "biodata.other/1"})
        self.assertEqual(result.returncode, 1)
        self.assertIn("biodata.synthetic/1 is missing a replacement", result.stderr)

    def test_renamed_family_keeps_shape_and_rejects_unbumped_structural_change(self):
        for old_family, new_family in CHECK.RENAMED_FAMILIES.items():
            baseline = {**BASELINE, "$id": f"{old_family}/1"}
            renamed_same_shape = {
                "$id": f"{new_family}/1",
                "type": "object",
                "properties": {
                    "count": {"anyOf": [{"$ref": "#/$defs/RenamedCount"}, {"type": "null"}]},
                    "label": {"type": "string"},
                },
                "$defs": {"RenamedCount": {"type": "integer", "minimum": 0}},
                "additionalProperties": False,
            }
            with self.subTest(old_family=old_family, new_family=new_family):
                with tempfile.TemporaryDirectory() as temp:
                    root = Path(temp)
                    for name, schema in [("baseline", baseline), ("current", renamed_same_shape)]:
                        directory = root / name
                        directory.mkdir()
                        filename = schema["$id"].replace("/", "-") + ".schema.json"
                        (directory / filename).write_text(json.dumps(schema))
                    passed = subprocess.run(
                        [sys.executable, str(SCRIPT), "--baseline", str(root / "baseline"),
                         "--current", str(root / "current")],
                        capture_output=True, text=True,
                    )
                    self.assertEqual(passed.returncode, 0, passed.stderr)

                    tightened = {
                        **renamed_same_shape,
                        "$defs": {"RenamedCount": {"type": "integer", "minimum": 0, "maximum": 10}},
                    }
                    (root / "current" / f"{new_family}-1.schema.json").write_text(json.dumps(tightened))
                    failed = subprocess.run(
                        [sys.executable, str(SCRIPT), "--baseline", str(root / "baseline"),
                         "--current", str(root / "current")],
                        capture_output=True, text=True,
                    )
                    self.assertEqual(failed.returncode, 1)
                    self.assertIn(f"{new_family}/1 needs a new major ID: /$defs/RenamedCount/maximum", failed.stderr)

                    (root / "current" / f"{new_family}-1.schema.json").unlink()
                    bumped = {**tightened, "$id": f"{new_family}/2"}
                    (root / "current" / f"{new_family}-2.schema.json").write_text(json.dumps(bumped))
                    upgraded = subprocess.run(
                        [sys.executable, str(SCRIPT), "--baseline", str(root / "baseline"),
                         "--current", str(root / "current")],
                        capture_output=True, text=True,
                    )
                    self.assertEqual(upgraded.returncode, 0, upgraded.stderr)

    def test_renamed_family_rejects_missing_target(self):
        baseline = {**BASELINE, "$id": "biodata.coding/1"}
        unrelated = {**BASELINE, "$id": "biodata.other/1"}
        problems = CHECK.check({baseline["$id"]: baseline}, {unrelated["$id"]: unrelated})
        self.assertEqual(problems, ["biodata.coding/1 is missing a replacement with a higher major ID"])
