//! CIViC direction and therapy interaction stand once, in CIViC's fixed words (ticket 0112).
//!
//! `EID36` (`NRAS Q61`, `Cetuximab` + `Chemotherapy`, `Predictive`, `Supports`, `Combination`)
//! follows CIViC's CC0 nightly summary (`https://civicdb.org/downloads/nightly/nightly-ClinicalEvidenceSummaries.tsv`,
//! CC0-1.0); unlisted-word and unmapped cases are synthetic.
use biodata::{
    CivicDirection, CivicKind, CivicNativeClaim, CivicStatement, CivicStatus,
    CivicTherapyInteractionType, Statement,
};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

fn eid36_wire() -> Value {
    json!({
        "statement": {
            "subject": {
                "level": "categorical",
                "gene": {"label": "NRAS"},
                "category": "residue",
                "site": {"gene": {"label": "NRAS"}, "position": 61},
                "label": "NRAS Q61"
            },
            "proposition": "therapeutic_response",
            "predicate": "predicts_resistance_to",
            "direction": "supports",
            "classification": {"label": "RESISTANCE"},
            "therapies": [
                {"label": "Cetuximab"},
                {"label": "Chemotherapy"}
            ],
            "attribution": {"source": "CIViC", "record": "EID36"}
        },
        "record": {
            "namespace": "CIViC",
            "id": "EID36",
            "url": "https://civicdb.org/links/evidence_items/36"
        },
        "kind": "PREDICTIVE",
        "status": "ACCEPTED",
        "direction": "SUPPORTS",
        "significance": "RESISTANCE",
        "therapy_interaction_type": "COMBINATION"
    })
}

#[test]
fn eid36_reads_statement_directly_with_typed_enums_and_writes_therapy_interaction_once() -> Check {
    let wire = eid36_wire();
    let claim: CivicStatement = serde_json::from_value(wire.clone())?;

    let statement: &Statement = claim.statement.as_ref().ok_or("EID36 carries Statement")?;
    let therapy_labels: Vec<&str> = statement
        .therapies
        .iter()
        .map(|therapy| therapy.label.as_str())
        .collect();
    assert_eq!(therapy_labels, ["Cetuximab", "Chemotherapy"]);
    assert_eq!(claim.kind, Some(CivicKind::Predictive));
    assert_eq!(claim.status, Some(CivicStatus::Accepted));
    assert_eq!(claim.direction, Some(CivicDirection::Supports));
    assert_eq!(
        claim.therapy_interaction_type,
        Some(CivicTherapyInteractionType::Combination),
        "EID36 reads COMBINATION as CivicTherapyInteractionType::Combination"
    );

    let out = serde_json::to_value(&claim)?;
    assert_eq!(out, wire, "EID36 round-trips unchanged");
    assert_eq!(out["therapy_interaction_type"], json!("COMBINATION"));
    assert!(
        out["statement"].get("therapy_interaction_type").is_none(),
        "statement never repeats therapy_interaction_type"
    );
    let serialized = serde_json::to_string(&claim)?;
    assert_eq!(
        serialized.matches("\"therapy_interaction_type\"").count(),
        1,
        "therapy_interaction_type is written once on the wire"
    );
    Ok(())
}

#[test]
fn every_civic_direction_and_therapy_interaction_word_and_absence_round_trips() -> Check {
    for (word, expected) in [
        ("SUPPORTS", CivicDirection::Supports),
        ("DOES_NOT_SUPPORT", CivicDirection::DoesNotSupport),
        ("NA", CivicDirection::NotApplicable),
    ] {
        let parsed: CivicDirection = serde_json::from_value(json!(word))?;
        assert_eq!(parsed, expected);
        assert_eq!(parsed.as_str(), word);
        assert!(!parsed.is_unknown(), "known direction {word}");
        assert_eq!(serde_json::to_value(&parsed)?, json!(word));

        let claim_wire = json!({
            "record": {"namespace": "CIViC", "id": "EID1"},
            "direction": word
        });
        let claim: CivicStatement = serde_json::from_value(claim_wire.clone())?;
        assert_eq!(claim.direction, Some(expected));
        assert_eq!(serde_json::to_value(&claim)?, claim_wire);
    }

    for (word, expected) in [
        ("COMBINATION", CivicTherapyInteractionType::Combination),
        ("SUBSTITUTES", CivicTherapyInteractionType::Substitutes),
        ("SEQUENTIAL", CivicTherapyInteractionType::Sequential),
    ] {
        let parsed: CivicTherapyInteractionType = serde_json::from_value(json!(word))?;
        assert_eq!(parsed, expected);
        assert_eq!(parsed.as_str(), word);
        assert!(!parsed.is_unknown(), "known interaction {word}");
        assert_eq!(serde_json::to_value(&parsed)?, json!(word));

        let claim_wire = json!({
            "record": {"namespace": "CIViC", "id": "EID2"},
            "therapy_interaction_type": word
        });
        let claim: CivicStatement = serde_json::from_value(claim_wire.clone())?;
        assert_eq!(claim.therapy_interaction_type, Some(expected));
        assert_eq!(serde_json::to_value(&claim)?, claim_wire);
    }

    let absent_wire = json!({"record": {"namespace": "CIViC", "id": "EID3"}});
    let absent: CivicStatement = serde_json::from_value(absent_wire.clone())?;
    assert_eq!(absent.direction, None);
    assert_eq!(absent.therapy_interaction_type, None);
    assert_eq!(serde_json::to_value(&absent)?, absent_wire);
    Ok(())
}

#[test]
fn assertion_direction_rejects_na_and_unlisted_words_stay_unknown_and_round_trip() -> Check {
    assert_eq!(
        CivicDirection::from_assertion("SUPPORTS".into()),
        CivicDirection::Supports,
        "assertions accept SUPPORTS"
    );
    assert_eq!(
        CivicDirection::from_assertion("DOES_NOT_SUPPORT".into()),
        CivicDirection::DoesNotSupport,
        "assertions accept DOES_NOT_SUPPORT"
    );

    let assertion_na = CivicDirection::from_assertion("NA".into());
    assert!(
        assertion_na.is_unknown(),
        "CIViC assertion_direction_type.rb does not allow NA"
    );
    assert_eq!(assertion_na.as_str(), "NA");
    assert_eq!(serde_json::to_value(&assertion_na)?, json!("NA"));

    let unknown_direction: CivicDirection = serde_json::from_value(json!("SYNTHETIC_DIRECTION"))?;
    assert!(
        unknown_direction.is_unknown(),
        "an unlisted direction is marked unknown"
    );
    assert_eq!(unknown_direction.as_str(), "SYNTHETIC_DIRECTION");
    assert_eq!(
        serde_json::to_value(&unknown_direction)?,
        json!("SYNTHETIC_DIRECTION"),
        "an unlisted direction round-trips unchanged"
    );
    assert!(
        CivicDirection::from_assertion("SYNTHETIC_DIRECTION".into()).is_unknown(),
        "an unlisted assertion direction stays unknown"
    );

    let unknown_interaction: CivicTherapyInteractionType =
        serde_json::from_value(json!("SYNTHETIC_INTERACTION"))?;
    assert!(
        unknown_interaction.is_unknown(),
        "an unlisted therapy interaction is marked unknown"
    );
    assert_eq!(unknown_interaction.as_str(), "SYNTHETIC_INTERACTION");
    assert_eq!(
        serde_json::to_value(&unknown_interaction)?,
        json!("SYNTHETIC_INTERACTION"),
        "an unlisted therapy interaction round-trips unchanged"
    );

    let claim_wire = json!({
        "record": {"namespace": "unknown", "id": "synthetic-1"},
        "direction": "SYNTHETIC_DIRECTION",
        "therapy_interaction_type": "SYNTHETIC_INTERACTION"
    });
    let claim: CivicStatement = serde_json::from_value(claim_wire.clone())?;
    assert!(
        claim
            .direction
            .as_ref()
            .is_some_and(CivicDirection::is_unknown),
        "unlisted direction on CivicStatement stays unknown"
    );
    assert!(
        claim
            .therapy_interaction_type
            .as_ref()
            .is_some_and(CivicTherapyInteractionType::is_unknown),
        "unlisted therapy_interaction_type on CivicStatement stays unknown"
    );
    assert_eq!(serde_json::to_value(&claim)?, claim_wire);
    Ok(())
}

#[test]
fn statement_native_claim_and_other_civic_statement_fields_keep_wire_shape() -> Check {
    let statement_wire = eid36_wire()["statement"].clone();
    let statement: Statement = serde_json::from_value(statement_wire.clone())?;
    assert_eq!(serde_json::to_value(&statement)?, statement_wire);

    let native_wire = json!({
        "classification": {"label": "NA"},
        "strength": {"label": "B"},
        "condition": {"id": "DOID:1", "label": "synthetic disease"},
        "therapies": [
            {"id": {"namespace": "CIViC", "id": 5}, "label": "synthetic therapy"},
            {"label": "synthetic therapy two"}
        ],
        "allele_origin": {"label": "SOMATIC"},
        "citations": ["1"],
        "attribution": {"source": "synthetic source"}
    });
    let native: CivicNativeClaim = serde_json::from_value(native_wire.clone())?;
    assert_eq!(serde_json::to_value(&native)?, native_wire);

    let unmapped_wire = json!({
        "statement_unmapped": true,
        "native": native_wire,
        "record": {"namespace": "unknown", "id": "synthetic-2"},
        "references": [
            {"role": "classification_support", "system": "other", "system_name": "ASCO", "id": "1000001"}
        ],
        "kind": "FUNCTIONAL",
        "status": "SUBMITTED",
        "direction": "NA",
        "significance": "NA",
        "amp_level": "NA"
    });
    let unmapped: CivicStatement = serde_json::from_value(unmapped_wire.clone())?;
    assert!(
        unmapped.statement_unmapped,
        "unmapped claim keeps statement_unmapped"
    );
    assert_eq!(unmapped.statement, None);
    assert_eq!(unmapped.direction, Some(CivicDirection::NotApplicable));
    assert_eq!(serde_json::to_value(&unmapped)?, unmapped_wire);
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn civic_common_statement_schema_is_retired_and_new_schemas_validate_wire_values() -> Check {
    use std::collections::BTreeMap;

    let owners: BTreeMap<String, Value> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../schemas/ids.json"
    )))?;
    assert!(
        !owners
            .keys()
            .any(|id| id.starts_with("biodata.civic-common-statement/")),
        "biodata.civic-common-statement/3 is retired from schemas/ids.json"
    );
    assert!(
        !owners
            .values()
            .any(|owner| owner.get("type").and_then(Value::as_str) == Some("CivicCommonStatement")),
        "CivicCommonStatement owns no schema ID"
    );
    assert!(
        owners.contains_key("biodata.civic-statement/5"),
        "biodata.civic-statement is bumped to /5"
    );
    assert!(
        !owners.contains_key("biodata.civic-statement/4"),
        "biodata.civic-statement/4 is replaced by /5"
    );
    assert!(
        owners.contains_key("biodata.civic-direction/1"),
        "biodata.civic-direction/1 is registered in schemas/ids.json"
    );
    assert!(
        owners.contains_key("biodata.civic-therapy-interaction-type/1"),
        "biodata.civic-therapy-interaction-type/1 is registered in schemas/ids.json"
    );

    let published: BTreeMap<&str, &str> = biodata::schema::published().iter().copied().collect();
    assert!(
        !published.contains_key("biodata.civic-common-statement/3"),
        "biodata.civic-common-statement/3 is retired from published()"
    );

    for (schema_id, sample) in [
        ("biodata.civic-statement/5", eid36_wire()),
        ("biodata.civic-direction/1", json!("SUPPORTS")),
        ("biodata.civic-direction/1", json!("SYNTHETIC_DIRECTION")),
        (
            "biodata.civic-therapy-interaction-type/1",
            json!("COMBINATION"),
        ),
        (
            "biodata.civic-therapy-interaction-type/1",
            json!("SEQUENTIAL"),
        ),
    ] {
        let raw = published
            .get(schema_id)
            .ok_or_else(|| format!("missing published schema {schema_id}"))?;
        let document: Value = serde_json::from_str(raw)?;
        let validator = jsonschema::validator_for(&document)?;
        assert!(
            validator.is_valid(&sample),
            "{schema_id} must validate {sample}"
        );
    }
    Ok(())
}
