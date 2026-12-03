"""The public schema check refuses a record change until its schema is refreshed."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


class CheckedInSchemas(unittest.TestCase):
    def test_record_field_change_requires_regeneration(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            schemas = root / "schemas"
            schemas.mkdir()
            (schemas / "inherited-ids.json").write_text("{}")
            scripts = root / "scripts"
            scripts.mkdir()
            for name in ("check-schema-compatibility.py", "checked_in_schemas.py"):
                source = Path(__file__).with_name(name)
                if source.exists():
                    shutil.copyfile(source, scripts / name)
            raw_export = root / "export.json"
            record = {"title": "ExampleRecord", "type": "object",
                      "properties": {"label": {"type": "string"}}}
            raw_export.write_text(json.dumps({"ExampleRecord": {"schema": record}}))
            command = [sys.executable, str(scripts / "check-schema-compatibility.py"),
                       "--choices-only", "--input", str(raw_export), "--output", str(root / "out"),
                       "--checked-in"]

            def run(action):
                return subprocess.run([*command, action], capture_output=True, text=True)

            initial = run("write")
            self.assertEqual(initial.returncode, 0, initial.stderr)
            record["properties"]["count"] = {"type": "integer"}
            raw_export.write_text(json.dumps({"ExampleRecord": {"schema": record}}))
            stale = run("check")
            self.assertNotEqual(stale.returncode, 0)
            self.assertIn("biodata.example-record-1.schema.json", stale.stderr)
            refreshed = run("write")
            self.assertEqual(refreshed.returncode, 0, refreshed.stderr)
            current = run("check")
            self.assertEqual(current.returncode, 0, current.stderr)
