#!/usr/bin/env python3
"""Require a new major ID for structural changes to published BioData schemas."""

import argparse
import json
from pathlib import Path
import re

from checked_in_schemas import schema_file, schema_nodes

SCHEMAS = Path(__file__).resolve().parents[1] / "schemas"
NON_STRUCTURAL = {
    "$defs",
    "$id",
    "$comment", "title", "description", "default", "examples",
    "deprecated", "readOnly", "writeOnly", "x-enum-descriptions",
}
# Pre-1.0 schema families renamed without changing their wire shapes.
RENAMED_FAMILIES = {
    "biodata.coding": "biodata.framework-code",
    "biodata.concept": "biodata.source-concept",
    "biodata.identifier-int64": "biodata.source-identifier-int64",
    "biodata.identifier-namespace": "biodata.source-identifier-namespace",
    "biodata.identifier-nonzero-uint64": "biodata.source-identifier-nonzero-uint64",
    "biodata.identifier-text": "biodata.source-identifier-text",
}
UNORDERED = {"enum", "required", "type"}
COMBINATORS = {"allOf", "anyOf", "oneOf", "prefixItems"}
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
    if not pointer:
        return target
    for token in pointer.removeprefix("/").split("/"):
        key = token.replace("~1", "/").replace("~0", "~")
        target = target[int(key)] if isinstance(target, list) else target[key]
    return target


def load(directory):
    documents = {}
    for path in sorted(directory.glob("*.schema.json")):
        schema = json.loads(path.read_text())
        schema_id = schema["$id"]
        if not re.fullmatch(r"biodata\.[a-z0-9-]+/[1-9][0-9]*", schema_id):
            raise ValueError(f"Invalid BioData schema ID in {path.name}: {schema_id}")
        if schema_file(schema_id) != path.name:
            raise ValueError(f"{path.name} does not match schema ID {schema_id}")
        documents[schema_id] = schema
    if not documents:
        raise ValueError(f"No schema documents in {directory.name}")
    return documents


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


def schema_changes(before, after):
    """Compare published wire shapes, following the definitions used by existing fields."""
    seen = set()

    def compare(old, new, path, allow_optional=True):
        if not isinstance(old, dict) or not isinstance(new, dict):
            if json_value(old) != json_value(new):
                yield path or "/"
            return

        for key in sorted((old.keys() | new.keys()) - NON_STRUCTURAL):
            left, right = old.get(key, MISSING), new.get(key, MISSING)
            location = f"{path}/{pointer_token(key)}"
            if key in SCHEMA_MAPS:
                old_fields, new_fields = old.get(key, {}), new.get(key, {})
                names = old_fields.keys() | new_fields.keys()
                if key == "properties" and allow_optional:
                    names = old_fields.keys() | (new_fields.keys() & set(new.get("required", [])))
                for name in sorted(names):
                    field = f"{location}/{pointer_token(name)}"
                    if name in old_fields and name in new_fields:
                        yield from compare(old_fields[name], new_fields[name], field, allow_optional)
                    else:
                        yield field
            elif left is MISSING or right is MISSING:
                yield location
            elif (
                key == "$ref"
                and isinstance(left, str)
                and isinstance(right, str)
                and left.startswith("#/")
                and right.startswith("#/")
            ):
                old_pointer, new_pointer = left[1:], right[1:]
                visit = (old_pointer, new_pointer, allow_optional)
                if visit not in seen:
                    seen.add(visit)
                    yield from compare(
                        resolve(before, old_pointer),
                        resolve(after, new_pointer),
                        new_pointer,
                        allow_optional,
                    )
            elif key in SUBSCHEMAS:
                yield from compare(left, right, location, allow_optional and key not in {"not", "if"})
            elif key in COMBINATORS and len(left) == len(right):
                # Tuple positions are ordered. A branch permutation leaves the same union.
                if key != "prefixItems" and sorted(map(json_value, left)) == sorted(map(json_value, right)):
                    left, right = sorted(left, key=json_value), sorted(right, key=json_value)
                for index, (old_branch, new_branch) in enumerate(zip(left, right)):
                    yield from compare(old_branch, new_branch, f"{location}/{index}", allow_optional)
            elif key in UNORDERED and isinstance(left, list) and isinstance(right, list):
                if sorted(map(json_value, left)) != sorted(map(json_value, right)):
                    yield location
            elif json_value(left) != json_value(right):
                yield location

    return compare(before, after, "")


def check(baseline, current, renamed_families=RENAMED_FAMILIES):
    invalid_references = list(reference_problems(baseline)) + list(reference_problems(current))
    if invalid_references:
        return invalid_references

    latest = {}
    for schema_id in current:
        family, major = schema_id.split("/")
        latest[family] = max(latest.get(family, 0), int(major))

    problems = []
    for schema_id, before in baseline.items():
        family, major = schema_id.split("/")
        current_family = renamed_families.get(family, family)
        current_id = f"{current_family}/{major}"
        if current_id in current:
            paths = sorted(set(schema_changes(before, current[current_id])))
            if paths:
                problems.append(f"{current_id} needs a new major ID: {', '.join(paths)}")
        elif latest.get(current_family, 0) <= int(major):
            problems.append(f"{schema_id} is missing a replacement with a higher major ID")
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, default=SCHEMAS / "baseline")
    parser.add_argument("--current", type=Path, default=SCHEMAS)
    args = parser.parse_args()
    baseline, current = load(args.baseline), load(args.current)
    problems = check(baseline, current)
    if problems:
        raise SystemExit("Published BioData schema changes:\n" + "\n".join(problems))
    print(f"BioData schema majors: {len(baseline)} baseline documents checked")


if __name__ == "__main__":
    main()
