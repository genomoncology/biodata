"""Assign stable public IDs and compare generated schemas with Git's copies."""

import base64
import gzip
import json
from pathlib import Path
import re
import textwrap


def json_text(value):
    return json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + "\n"


def default_id(name):
    # Keep acronym runs together and give generic arguments distinct names.
    name = name.replace("biodata::", "").replace("std::num::", "")
    name = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1-\2", name)
    name = re.sub(r"([a-z0-9])([A-Z])", r"\1-\2", name)
    return "biodata." + re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-") + "/1"


def schema_files(directory, exported):
    owners = json.loads((directory / "inherited-ids.json").read_text())
    by_type = {}
    for schema_id, owner in owners.items():
        if not re.fullmatch(r"biodata\.[a-z0-9-]+/[1-9][0-9]*", schema_id):
            raise SystemExit(f"Invalid BioData schema ID: {schema_id}")
        name = owner["type"]
        if name in by_type or name not in exported:
            raise SystemExit(f"Duplicate or missing schema type: {name}")
        title = exported[name]["schema"].get("title")
        if title != owner["schema_name"]:
            raise SystemExit(f"{schema_id} title changed: {owner['schema_name']} -> {title}")
        by_type[name] = schema_id
    files = {}
    for name, value in exported.items():
        schema_id = by_type.get(name, default_id(name))
        if schema_id not in owners:
            owners[schema_id] = {"type": name, "schema_name": value["schema"]["title"]}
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
