"""Exercise the published-schema check with synthetic documents."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("check-schema-majors.py")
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
