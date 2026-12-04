//! Public article identity and publication relation contracts.
#![cfg(feature = "schema")]

use biodata::{Article, ArticleIdentity, MeshHeading};

#[test]
fn an_article_requires_a_checked_identity_and_retains_correction_direction() {
    let schema = jsonschema::validator_for(&schemars::schema_for!(Article).to_value()).unwrap();
    let correction = serde_json::json!({
        "kind": "erratum", "relation": "notice", "raw_relation": "ErratumIn", "pmid": "2"
    });
    let mut record = serde_json::json!({"authors": [], "corrections": [correction]});
    assert!(!schema.is_valid(&record));
    assert!(
        serde_json::from_value::<ArticleIdentity>(serde_json::json!([null, "1", null, null]))
            .is_err(),
        "standalone identity rejects positional JSON"
    );
    assert!(serde_json::from_value::<Article>(record.clone()).is_err());

    record["pmid"] = serde_json::json!("1");
    assert!(schema.is_valid(&record));
    let article = serde_json::from_value::<Article>(record.clone()).unwrap();
    assert_eq!(serde_json::to_value(article).unwrap(), record);
}

#[test]
fn mesh_heading_preserves_the_descriptor_and_qualifier_flags_independently() {
    let heading = serde_json::json!({
        "descriptor": "Synthetic topic", "major": true,
        "qualifiers": [{"name": "Synthetic qualifier", "major": false}]
    });
    let value = serde_json::from_value::<MeshHeading>(heading.clone()).unwrap();
    assert_eq!(serde_json::to_value(value).unwrap(), heading);
}
