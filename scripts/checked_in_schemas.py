"""Assign stable public IDs and compare generated schemas with Git's copies."""

import base64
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
    "StudyType": "ctgov-study-type",
    "TrialArmKind": "ctgov-trial-arm-kind",
    "TrialContactRole": "ctgov-trial-contact-role",
    "TrialDateKind": "ctgov-trial-date-kind",
    "TrialInterventionKind": "ctgov-trial-intervention-kind",
    "TrialOfficialRole": "ctgov-trial-official-role",
    "TrialOutcomeKind": "ctgov-trial-outcome-kind",
    "TrialPhase": "ctgov-trial-phase",
    "TrialReferenceKind": "ctgov-trial-reference-kind",
    "TrialSex": "ctgov-trial-sex",
    "TrialSiteStatus": "ctgov-trial-site-status",
    "TrialStatus": "ctgov-trial-status",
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
    for name, value in exported.items():
        title = value["schema"]["title"]
        schema_id = by_type.get(name) or default_id(name, title)
        if schema_id not in owners:
            owners[schema_id] = {"type": name, "schema_name": title}
        if owners[schema_id]["type"] != name:
            raise SystemExit(f"Duplicate BioData schema ID {schema_id}: {name}")
        files[schema_id.replace("/", "-") + ".schema.json"] = json_text(
            {**value["schema"], "$id": schema_id}
        )
    files["ids.json"] = json_text(owners)
    return files


def checked_in_schemas(directory: Path, exported, action):
    files = schema_files(directory, exported)
    stale = sorted(path.name for path in directory.glob("*.schema.json") if path.name not in files)
    if action == "check":
        changed = [name for name, content in files.items()
                   if not (directory / name).is_file() or (directory / name).read_text() != content]
        if stale or changed:
            raise SystemExit("Run make update-schemas. Missing or changed: "
                             + ", ".join(sorted(changed)) + ". Obsolete: " + ", ".join(stale))
    elif action == "write":
        for name in stale:
            (directory / name).unlink()
        for name, content in files.items():
            (directory / name).write_text(content)
    else:
        encoded = base64.b64encode(gzip.compress(json_text(files).encode(), mtime=0)).decode()
        for line in textwrap.wrap(encoded, 1000):
            print("SCHEMA_BUNDLE " + line)
    print(f"BioData schemas: {len(files) - 1} roots, {action}")
