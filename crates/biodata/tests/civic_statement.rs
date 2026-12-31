//! CIViC statements keep direction, therapy interaction, evidence rating, curator flag
//! and prose description (tickets 0112 and 0119).
//!
//! `EID36`, `EID7066`, `EID2232` and `AID41` follow CIViC's CC0 nightly summaries
//! (`https://civicdb.org/downloads/nightly/nightly-ClinicalEvidenceSummaries.tsv` and
//! `https://civicdb.org/downloads/nightly/nightly-AssertionSummaries.tsv`, CC0-1.0);
//! `AID103` follows CIViC's live GraphQL API (`https://civicdb.org/api/graphql`, CC0-1.0);
//! unlisted-word, invalid-input and unmapped cases are synthetic.
use biodata::{
    CivicDirection, CivicKind, CivicNativeClaim, CivicRating, CivicStatement, CivicStatus,
    CivicTherapyInteractionType, Error, PublisherRecord, SourceIdentifierNamespace, Statement,
};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

fn civic_fixture(key: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let fixtures: Value = serde_json::from_str(include_str!("fixtures/civic/statements.json"))?;
    fixtures
        .get(key)
        .cloned()
        .ok_or_else(|| format!("missing CIViC fixture {key}").into())
}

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
    assert_eq!(claim.rating, None, "EID36 without rating reads None");
    assert_eq!(claim.flagged, None, "EID36 without flagged reads None");
    assert_eq!(
        claim.description, None,
        "EID36 without description reads None"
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

#[test]
fn civic_entries_round_trip_rating_flagged_and_description() -> Check {
    let eid7066_wire = civic_fixture("eid7066")?;
    let eid7066: CivicStatement = serde_json::from_value(eid7066_wire.clone())?;
    assert_eq!(
        eid7066.rating,
        Some(CivicRating::new(4)?),
        "EID7066 keeps CIViC star rating 4"
    );
    assert_eq!(
        eid7066.flagged,
        Some(false),
        "EID7066 keeps explicit unflagged state"
    );
    assert_eq!(
        eid7066.description.as_ref().map(biodata::Markdown::as_str),
        eid7066_wire.get("description").and_then(Value::as_str),
        "EID7066 keeps CIViC evidence statement prose verbatim"
    );
    assert_eq!(
        serde_json::to_value(&eid7066)?,
        eid7066_wire,
        "eid7066 must round-trip rating, flagged and description unchanged"
    );

    let eid2232_wire = civic_fixture("eid2232")?;
    let eid2232: CivicStatement = serde_json::from_value(eid2232_wire.clone())?;
    assert_eq!(eid2232.rating, None, "unrated EID2232 has rating None");
    assert_eq!(
        eid2232.flagged,
        Some(false),
        "EID2232 keeps explicit unflagged state"
    );
    assert_eq!(
        eid2232.description.as_ref().map(biodata::Markdown::as_str),
        eid2232_wire.get("description").and_then(Value::as_str),
        "EID2232 keeps CIViC evidence statement prose verbatim"
    );
    assert_eq!(
        serde_json::to_value(&eid2232)?,
        eid2232_wire,
        "eid2232 must round-trip unrated, flagged and description unchanged"
    );

    let aid41_wire = civic_fixture("aid41")?;
    let aid41: CivicStatement = serde_json::from_value(aid41_wire.clone())?;
    assert_eq!(aid41.rating, None, "assertion AID41 has no star rating");
    assert_eq!(aid41.flagged, Some(true), "AID41 keeps open curator flag");
    assert_eq!(
        aid41.description.as_ref().map(biodata::Markdown::as_str),
        aid41_wire.get("description").and_then(Value::as_str),
        "AID41 keeps CIViC assertion description prose verbatim"
    );
    assert_eq!(
        serde_json::to_value(&aid41)?,
        aid41_wire,
        "aid41 must round-trip flagged and description unchanged"
    );
    Ok(())
}

#[test]
fn aid103_round_trips_multiline_paragraph_description() -> Check {
    let wire = civic_fixture("aid103")?;
    let expected = wire
        .get("description")
        .and_then(Value::as_str)
        .ok_or("AID103 fixture carries a description")?;
    assert!(
        expected.contains("\n\n"),
        "AID103 fixture description contains paragraph line breaks"
    );
    let claim: CivicStatement = serde_json::from_value(wire.clone())?;
    assert_eq!(claim.rating, None, "assertion AID103 has no star rating");
    assert_eq!(
        claim.flagged,
        Some(false),
        "AID103 keeps explicit unflagged state"
    );
    assert_eq!(
        claim.description.as_ref().map(biodata::Markdown::as_str),
        Some(expected),
        "AID103 keeps verbatim multi-line paragraph prose"
    );
    assert_eq!(
        serde_json::to_value(&claim)?,
        wire,
        "AID103 must round-trip with its line breaks intact"
    );
    Ok(())
}

#[test]
fn civic_rating_accepts_one_through_five_and_refuses_outside_bounds() -> Check {
    for stars in 1..=5_u8 {
        let rating = CivicRating::new(stars)?;
        assert_eq!(rating.get(), stars, "CivicRating::get returns {stars}");
        assert_eq!(u8::from(rating), stars, "u8::from returns {stars}");
        assert_eq!(
            CivicRating::try_from(stars)?,
            rating,
            "TryFrom<u8> agrees with CivicRating::new for {stars}"
        );
        assert_eq!(
            rating.to_string(),
            stars.to_string(),
            "Display formats {stars}"
        );
        let parsed: CivicRating = serde_json::from_value(json!(stars))?;
        assert_eq!(parsed, rating, "JSON {stars} deserializes to CivicRating");
        assert_eq!(
            serde_json::to_value(rating)?,
            json!(stars),
            "CivicRating serializes as JSON integer {stars}"
        );
    }

    for bad in [0_u8, 6, 255] {
        let err = CivicRating::new(bad)
            .err()
            .ok_or_else(|| format!("CivicRating::new({bad}) must be refused"))?;
        assert_eq!(
            err,
            Error::CivicRatingRange,
            "CivicRating::new({bad}) returns Error::CivicRatingRange"
        );
        assert_eq!(
            err.code(),
            "civic.rating.range",
            "CivicRating::new({bad}) exposes stable code civic.rating.range"
        );
        assert_eq!(
            CivicRating::try_from(bad),
            Err(Error::CivicRatingRange),
            "TryFrom<u8> refuses {bad}"
        );
    }
    Ok(())
}

#[test]
fn out_of_range_rating_and_empty_description_are_refused_on_wire() -> Check {
    for bad_rating in [json!(0), json!(6)] {
        let wire = json!({
            "record": {"namespace": "CIViC", "id": "EID7066"},
            "rating": bad_rating
        });
        let err = serde_json::from_value::<CivicStatement>(wire)
            .err()
            .ok_or_else(|| format!("rating {bad_rating} must be refused"))?;
        assert!(
            err.to_string().contains("civic.rating.range"),
            "rating {bad_rating} must report stable code civic.rating.range, got: {err}"
        );
    }
    for bad_desc in ["", "   ", "\n\n", "\t  \n"] {
        let wire = json!({
            "record": {"namespace": "CIViC", "id": "EID7066"},
            "description": bad_desc
        });
        let err = serde_json::from_value::<CivicStatement>(wire)
            .err()
            .ok_or_else(|| format!("empty description {bad_desc:?} must be refused"))?;
        assert!(
            err.to_string().contains("text.empty"),
            "empty description {bad_desc:?} must report stable code text.empty, got: {err}"
        );
    }
    Ok(())
}

#[test]
fn flagged_false_serializes_and_absent_flagged_is_omitted() -> Check {
    let mut claim = CivicStatement::new(PublisherRecord::new(
        SourceIdentifierNamespace::Stated("CIViC".parse()?),
        "EID7066".parse()?,
    ));
    assert_eq!(
        claim.flagged, None,
        "new statement starts with flagged None"
    );
    let absent_out = serde_json::to_value(&claim)?;
    assert!(
        absent_out.get("flagged").is_none(),
        "flagged: None must omit \"flagged\" rather than writing false"
    );
    assert!(
        absent_out.get("rating").is_none(),
        "rating: None must omit \"rating\""
    );
    assert!(
        absent_out.get("description").is_none(),
        "description: None must omit \"description\""
    );

    claim.flagged = Some(false);
    let unflagged_out = serde_json::to_value(&claim)?;
    assert_eq!(
        unflagged_out.get("flagged"),
        Some(&json!(false)),
        "flagged: Some(false) must write \"flagged\": false"
    );

    claim.flagged = Some(true);
    let flagged_out = serde_json::to_value(&claim)?;
    assert_eq!(
        flagged_out.get("flagged"),
        Some(&json!(true)),
        "flagged: Some(true) must write \"flagged\": true"
    );

    let null_flagged: CivicStatement = serde_json::from_value(json!({
        "record": {"namespace": "CIViC", "id": "EID7066"},
        "flagged": null
    }))?;
    assert_eq!(null_flagged.flagged, None, "null flagged reads as None");
    assert!(
        serde_json::to_value(&null_flagged)?
            .get("flagged")
            .is_none(),
        "deserialized null flagged omits \"flagged\" on serialize"
    );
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
    assert!(
        owners.contains_key("biodata.civic-rating/1"),
        "biodata.civic-rating/1 is registered in schemas/ids.json"
    );

    let published: BTreeMap<&str, &str> = biodata::schema::published().iter().copied().collect();
    assert!(
        !published.contains_key("biodata.civic-common-statement/3"),
        "biodata.civic-common-statement/3 is retired from published()"
    );

    for (schema_id, sample) in [
        ("biodata.civic-statement/5", eid36_wire()),
        ("biodata.civic-statement/5", civic_fixture("eid7066")?),
        ("biodata.civic-statement/5", civic_fixture("eid2232")?),
        ("biodata.civic-statement/5", civic_fixture("aid41")?),
        ("biodata.civic-statement/5", civic_fixture("aid103")?),
        ("biodata.civic-rating/1", json!(1)),
        ("biodata.civic-rating/1", json!(4)),
        ("biodata.civic-rating/1", json!(5)),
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

#[cfg(feature = "schema")]
#[test]
fn civic_rating_and_statement_schemas_reject_invalid_values() -> Check {
    use std::collections::BTreeMap;

    let published: BTreeMap<&str, &str> = biodata::schema::published().iter().copied().collect();
    let rating_doc: Value = serde_json::from_str(
        published
            .get("biodata.civic-rating/1")
            .ok_or("missing published schema biodata.civic-rating/1")?,
    )?;
    let rating_validator = jsonschema::validator_for(&rating_doc)?;
    for invalid in [json!(0), json!(6), json!(-1), json!(1.5), json!("4")] {
        assert!(
            !rating_validator.is_valid(&invalid),
            "biodata.civic-rating/1 must reject {invalid}"
        );
    }

    let stmt_doc: Value = serde_json::from_str(
        published
            .get("biodata.civic-statement/5")
            .ok_or("missing published schema biodata.civic-statement/5")?,
    )?;
    let stmt_validator = jsonschema::validator_for(&stmt_doc)?;
    for invalid in [
        json!({"record": {"namespace": "CIViC", "id": "EID7066"}, "rating": 0}),
        json!({"record": {"namespace": "CIViC", "id": "EID7066"}, "rating": 6}),
        json!({"record": {"namespace": "CIViC", "id": "EID7066"}, "description": ""}),
    ] {
        assert!(
            !stmt_validator.is_valid(&invalid),
            "biodata.civic-statement/5 must reject {invalid}"
        );
    }
    Ok(())
}
