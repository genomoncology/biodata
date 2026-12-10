//! The crate carries exactly the schema documents published under `schemas/`.
#![cfg(feature = "schema")]
#![expect(
    clippy::disallowed_methods,
    reason = "the test reads the published schema files to compare them with the crate"
)]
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
