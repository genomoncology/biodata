"""The public schema check refuses a record change until its schema is refreshed."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


from checked_in_schemas import check_property_descriptions, default_id, schema_files


class CheckedInSchemas(unittest.TestCase):
    def test_stock_tails_do_not_hide_a_restated_name(self):
        def check(description):
            with tempfile.TemporaryDirectory() as directory:
                schema = {"type": "object", "properties": {
                    "trade_name": {"type": "string", "description": description}}}
                Path(directory, "biodata.example-1.schema.json").write_text(json.dumps(schema))
                check_property_descriptions(Path(directory))

        for restated in ["Trade name as text. An empty string differs from an absent value.",
                         "Trade name as reported.", "TRADE NAME AS SUPPLIED"]:
            with self.subTest(restated), self.assertRaisesRegex(SystemExit, "only restates"):
                check(restated)
        check("Brand name under which the device is marketed. An empty string differs from an absent value.")

    def test_new_ids_use_public_titles_and_source_names(self):
        for rust_type, title, stem in [
            ("RustRecord", "PublicRecord", "public-record"),
            ("UniProtFeature", "UniProtFeature", "uniprot-feature"),
            ("InterProId", "InterProId", "interpro-id"),
            ("WikiPathwaysId", "WikiPathwaysId", "wikipathways-id"),
            ("RefSeqPrefix", "RefSeqPrefix", "refseq-prefix"),
            ("ClinPgxAccession", "ClinPgxAccession", "clinpgx-accession"),
            ("hgvs::Hgvs", "Hgvs", "hgvs"),
            ("hgvs::Bound", "HgvsBound", "hgvs-bound"),
            ("alteration::Alteration", "Alteration", "alteration"),
            ("iscn::Event", "Event", "iscn-event"),
            ("SourceIdentifier<i64>", "SourceIdentifier_int64", "source-identifier-int64"),
            ("SourceIdentifier<std::num::NonZeroU64>", "SourceIdentifier_NonZeroU64", "source-identifier-nonzero-uint64"),
            ("SourceIdentifier<biodata::Text>", "SourceIdentifier_Text", "source-identifier-text"),
            ("UncertainSpan0", "UncertainSpan0", "uncertain-span0"),
            ("AlleleOrigin", "ClinvarAlleleOriginCode", "clinvar-allele-origin"),
            ("ReviewStatus", "ClinvarReviewStatusCode", "clinvar-review-status"),
            ("ClassificationType", "ClassificationType", "clinvar-classification-type"),
            ("CtgovTrialStatus", "CtgovTrialStatus", "ctgov-trial-status"),
            ("TrialUploadTime", "TrialUploadTime", "ctgov-trial-upload-time"),
            ("ProteinIsoformStatus", "ProteinIsoformStatus", "uniprot-isoform-status"),
            ("StudyFileKind", "StudyFileKind", "github-contents-entry-kind"),
            ("PmaNumber", "PmaNumber", "fda-pma-number"),
            ("ProteinDomainLocation", "ProteinDomainLocation", "interpro-domain-location"),
            ("ProteinDomainMatch", "ProteinDomainMatch", "interpro-domain-match"),
        ]:
            with self.subTest(rust_type=rust_type):
                self.assertEqual(default_id(rust_type, title), f"biodata.{stem}/1")

    def test_documents_keep_only_definitions_their_root_reaches(self):
        record = {"title": "ExampleRecord", "type": "object", "properties": {
            "listed": {"type": "array", "items": {"$ref": "#/$defs/Item"}},
            "either": {"oneOf": [{"$ref": "#/$defs/One"}, {"anyOf": [{"$ref": "#/$defs/Any"}]}]},
            "both": {"allOf": [{"$ref": "#/$defs/All/properties/inner"}]},
            "self": {"$ref": "#"},
        }, "$defs": {
            "Item": {"$ref": "#/$defs/ThroughItem"},
            "ThroughItem": {"anyOf": [{"$ref": "#/$defs/Item"}, {"type": "null"}]},
            "One": {"type": "string"}, "Any": {"type": "string"},
            "All": {"properties": {"inner": {"type": "string"}}},
            "Orphan": {"$ref": "#/$defs/OrphanChild"}, "OrphanChild": {"type": "string"},
        }}
        lonely = {"title": "LonelyRecord", "type": "string", "$defs": {"Orphan": {"type": "string"}}}
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, "ids.json").write_text("{}")
            files = schema_files(Path(folder), {"ExampleRecord": {"schema": record},
                                                "LonelyRecord": {"schema": lonely}})
        example = json.loads(files["biodata.example-record-1.schema.json"])
        self.assertEqual(sorted(example["$defs"]), ["All", "Any", "Item", "One", "ThroughItem"])
        self.assertEqual(example["$id"], "biodata.example-record/1")
        self.assertNotIn("$defs", json.loads(files["biodata.lonely-record-1.schema.json"]))
        self.assertIn("Orphan", record["$defs"], "the exported schema is left unchanged")

    def test_record_field_change_requires_regeneration(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            schemas = root / "schemas"
            schemas.mkdir()
            (schemas / "ids.json").write_text("{}")
            scripts = root / "scripts"
            scripts.mkdir()
            for name in ("check-schema-compatibility.py", "checked_in_schemas.py"):
                source = Path(__file__).with_name(name)
                if source.exists():
                    shutil.copyfile(source, scripts / name)
            raw_export = root / "export.json"
            record = {"title": "ExampleRecord", "type": "object",
                      "properties": {"label": {"type": "string", "description": "Display label shown to the reader."}}}
            raw_export.write_text(json.dumps({"ExampleRecord": {"schema": record}}))
            command = [sys.executable, str(scripts / "check-schema-compatibility.py"),
                       "--choices-only", "--input", str(raw_export), "--output", str(root / "out"),
                       "--checked-in"]

            def run(action):
                return subprocess.run([*command, action], capture_output=True, text=True)

            initial = run("write")
            self.assertEqual(initial.returncode, 0, initial.stderr)
            record["properties"]["count"] = {"type": "integer", "description": "  "}
            raw_export.write_text(json.dumps({"ExampleRecord": {"schema": record}}))
            stale = run("check")
            self.assertNotEqual(stale.returncode, 0)
            self.assertIn("biodata.example-record-1.schema.json", stale.stderr)
            refreshed = run("write")
            self.assertEqual(refreshed.returncode, 0, refreshed.stderr)
            undescribed = run("check")
            self.assertNotEqual(undescribed.returncode, 0, undescribed.stderr)
            self.assertIn("#/properties/count", undescribed.stderr)
            for description in ["The count.", "Count as text."]:
                record["properties"]["count"]["description"] = description
                raw_export.write_text(json.dumps({"ExampleRecord": {"schema": record}}))
                self.assertEqual(run("write").returncode, 0)
                tautology = run("check")
                self.assertNotEqual(tautology.returncode, 0)
                self.assertIn("description only restates the property name", tautology.stderr)

            record["properties"]["count"]["description"] = "Number of items."
            raw_export.write_text(json.dumps({"ExampleRecord": {"schema": record}}))
            self.assertEqual(run("write").returncode, 0)
            current = run("check")
            self.assertEqual(current.returncode, 0, current.stderr)

            registry = schemas / "ids.json"
            owners = json.loads(registry.read_text())
            raw_export.write_text(json.dumps({"RenamedRecord": {"schema": record}}))
            renamed = run("write")
            self.assertNotEqual(renamed.returncode, 0)
            self.assertIn("biodata.example-record/1", renamed.stderr)
            self.assertEqual(json.loads(registry.read_text()), owners)

            owners["biodata.example-record/1"]["type"] = "RenamedRecord"
            registry.write_text(json.dumps(owners))
            added = {"title": "NewRecord", "type": "object"}
            raw_export.write_text(json.dumps({
                "RenamedRecord": {"schema": record}, "NewRecord": {"schema": added},
            }))
            updated = run("write")
            self.assertEqual(updated.returncode, 0, updated.stderr)
            owners["biodata.new-record/1"] = {"type": "NewRecord", "schema_name": "NewRecord"}
            self.assertEqual(json.loads(registry.read_text()), owners)
