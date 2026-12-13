//! The crate carries exactly the schema documents published under `schemas/`.
#![cfg(feature = "schema")]
#![expect(
    clippy::disallowed_methods,
    reason = "the test reads the published schema files to compare them with the crate"
)]
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[test]
fn published_returns_every_schema_file_byte_for_byte_under_its_id() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(&directory).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name.ends_with(".schema.json") {
            let bytes = std::fs::read(directory.join(&name)).unwrap();
            files.insert(name, bytes);
        }
    }
    let registered: BTreeSet<String> =
        serde_json::from_slice::<BTreeMap<String, serde_json::Value>>(
            &std::fs::read(directory.join("ids.json")).unwrap(),
        )
        .unwrap()
        .into_keys()
        .collect();

    let published = biodata::schema::published();
    assert!(
        published.windows(2).all(|pair| pair[0].0 < pair[1].0),
        "published IDs are unique and ascending"
    );
    for (id, document) in published {
        let name = id.replace('/', "-") + ".schema.json";
        assert_eq!(
            files.remove(&name).as_deref(),
            Some(document.as_bytes()),
            "{id} carries the bytes of schemas/{name}"
        );
        let parsed: serde_json::Value = serde_json::from_str(document).unwrap();
        assert_eq!(
            parsed.get("$id").and_then(serde_json::Value::as_str),
            Some(*id),
            "the document for {id} names that ID"
        );
    }
    assert!(
        files.is_empty(),
        "schema files missing from published(): {:?}; run `make update-schemas`",
        files.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        published
            .iter()
            .map(|(id, _)| (*id).to_owned())
            .collect::<BTreeSet<_>>(),
        registered,
        "published() and schemas/ids.json name the same IDs"
    );
}

/// The definitions of `schema` that no `$ref` reaches from its root, directly or through
/// definitions that are themselves reached.
fn unreached(schema: &Value) -> Vec<String> {
    let definitions = schema
        .get("$defs")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut pending = Vec::new();
    if let Some(root) = schema.as_object() {
        for (key, child) in root {
            if key != "$defs" {
                references(child, &mut pending);
            }
        }
    }
    let mut reached = BTreeSet::new();
    while let Some(name) = pending.pop() {
        if let Some(body) = definitions.get(&name)
            && reached.insert(name)
        {
            references(body, &mut pending);
        }
    }
    definitions
        .keys()
        .filter(|name| !reached.contains(*name))
        .cloned()
        .collect()
}

/// Collect the definition names that `node` refers to, wherever they sit inside it.
fn references(node: &Value, found: &mut Vec<String>) {
    match node {
        Value::Object(object) => {
            if let Some(name) = object
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|reference| reference.strip_prefix("#/$defs/"))
            {
                let name = name.split('/').next().unwrap_or(name);
                found.push(name.replace("~1", "/").replace("~0", "~"));
            }
            object.values().for_each(|child| references(child, found));
        }
        Value::Array(items) => items.iter().for_each(|item| references(item, found)),
        _ => {}
    }
}

#[test]
fn reach_follows_every_reference_and_leaves_orphans_unreached() {
    let schema = json!({
        "properties": {
            "listed": {"type": "array", "items": {"$ref": "#/$defs/Item"}},
            "either": {"oneOf": [{"$ref": "#/$defs/One"}, {"anyOf": [{"$ref": "#/$defs/Any"}]}]},
            "both": {"allOf": [{"$ref": "#/$defs/All/properties/inner"}]},
            "self": {"$ref": "#"}
        },
        "$defs": {
            "Item": {"$ref": "#/$defs/ThroughItem"},
            "ThroughItem": {"anyOf": [{"$ref": "#/$defs/Item"}, {"type": "null"}]},
            "One": {"type": "string"},
            "Any": {"type": "string"},
            "All": {"properties": {"inner": {"type": "string"}}},
            "Orphan": {"$ref": "#/$defs/OrphanChild"},
            "OrphanChild": {"type": "string"}
        }
    });
    assert_eq!(
        unreached(&schema),
        ["Orphan", "OrphanChild"],
        "only an orphan and what only it reaches are unreached"
    );
}

#[test]
fn published_documents_carry_only_definitions_their_root_reaches() {
    let found: Vec<String> = biodata::schema::published()
        .iter()
        .filter_map(|(id, document)| {
            let schema: Value = serde_json::from_str(document).unwrap();
            let dead = unreached(&schema);
            (!dead.is_empty()).then(|| format!("{id}: {}", dead.join(", ")))
        })
        .collect();
    assert!(
        found.is_empty(),
        "published documents carry definitions their root does not reach; \
         run `make update-schemas`:\n{}",
        found.join("\n")
    );
}
