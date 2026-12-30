//! ClinVar review status and allele origin on summaries, unmapped assertions and observations.
//! Cases here are synthetic except public ClinVar accessions VCV000038077, VCV000986313 and
//! VCV005051572 (NCBI public domain).
use biodata::{
    AlleleOrigin, AssertionDetail, AssertionObservation, ClinvarSummaryClassification,
    ClinvarVariationTitle, FrameworkCode, ReviewStatus, Statement, Term, UnmappedAssertion,
    VariantAssertion,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

fn round_trip<T: DeserializeOwned + Serialize>(wire: Value) -> Result<T, serde_json::Error> {
    let value: T = serde_json::from_value(wire.clone())?;
    assert_eq!(serde_json::to_value(&value)?, wire, "round-trip JSON");
    Ok(value)
}

#[test]
fn unlisted_review_status_and_origin_keep_exact_label_with_empty_codings() -> Check {
    assert!(
        ReviewStatus::from_source_label("reviewed by regional panel").is_none(),
        "unlisted review status has no code"
    );
    assert!(
        AlleleOrigin::from_source_label("mosaic").is_none(),
        "unlisted origin has no code"
    );

    let summary: ClinvarSummaryClassification = round_trip(json!({
        "domain": "germline",
        "classification": "Pathogenic",
        "review_status": {"label": "reviewed by regional panel"}
    }))?;
    let summary_review: &Term = summary.review_status.as_ref().ok_or("summary review")?;
    assert_eq!(
        summary_review.label.as_str(),
        "reviewed by regional panel",
        "summary label preserved"
    );
    assert!(summary_review.codings.is_empty(), "summary codings empty");

    let unmapped: UnmappedAssertion = round_trip(json!({
        "attribution": {"source": "ClinVar", "record": "SCV000000001"},
        "review_status": {"label": "reviewed by regional panel"}
    }))?;
    let unmapped_review: &Term = unmapped.review_status.as_ref().ok_or("unmapped review")?;
    assert_eq!(
        unmapped_review.label.as_str(),
        "reviewed by regional panel",
        "unmapped label preserved"
    );
    assert!(unmapped_review.codings.is_empty(), "unmapped codings empty");

    let observation: AssertionObservation = round_trip(json!({"origin": {"label": "mosaic"}}))?;
    let origin: &Term = observation.origin.as_ref().ok_or("origin present")?;
    assert_eq!(origin.label.as_str(), "mosaic", "origin label preserved");
    assert!(origin.codings.is_empty(), "origin codings empty");

    assert!(
        serde_json::from_value::<ClinvarSummaryClassification>(json!({
            "domain": "germline",
            "classification": "Pathogenic",
            "review_status": "reviewed by regional panel"
        }))
        .is_err(),
        "bare string summary review_status is refused"
    );
    assert!(
        serde_json::from_value::<UnmappedAssertion>(json!({
            "attribution": {"source": "ClinVar", "record": "SCV000000001"},
            "review_status": "reviewed by regional panel"
        }))
        .is_err(),
        "bare string unmapped review_status is refused"
    );
    assert!(
        serde_json::from_value::<AssertionObservation>(json!({"origin": "mosaic"})).is_err(),
        "bare string origin is refused"
    );
    Ok(())
}

#[test]
fn current_single_variant_review_status_parses_and_formats() -> Check {
    let label = "no classification for the single variant";
    let parsed = ReviewStatus::from_source_label(label)
        .ok_or("current ClinVar single-variant review status must parse")?;
    assert_eq!(
        parsed,
        ReviewStatus::NoClassificationForIndividualVariant,
        "maps to existing variant"
    );
    assert_eq!(
        label.parse::<ReviewStatus>()?,
        parsed,
        "FromStr accepts current label"
    );
    assert_eq!(parsed.as_str(), label, "as_str uses current wording");
    assert_eq!(parsed.to_string(), label, "Display uses current wording");
    assert_eq!(
        parsed.code(),
        "no_classification_for_the_individual_variant",
        "wire code stays unchanged"
    );
    assert_eq!(
        serde_json::to_value(parsed)?,
        json!("no_classification_for_the_individual_variant"),
        "JSON wire code stays unchanged"
    );
    assert!(
        ReviewStatus::from_code("no_classification_for_the_single_variant").is_err(),
        "unpinned wire code is refused"
    );

    let summary: ClinvarSummaryClassification = round_trip(json!({
        "domain": "germline",
        "classification": "no classification for the single variant",
        "review_status": {
            "label": label,
            "codings": [{
                "system": "clinvar_review_status",
                "code": "no_classification_for_the_individual_variant"
            }]
        }
    }))?;
    let review = summary.review_status.as_ref().ok_or("review present")?;
    assert_eq!(review.label.as_str(), label, "VCV005051572 label kept");
    assert_eq!(
        review.codings.as_ref(),
        &[FrameworkCode::ClinvarReviewStatus(
            ReviewStatus::NoClassificationForIndividualVariant
        )],
        "VCV005051572 coding kept"
    );
    Ok(())
}

#[test]
fn known_review_status_round_trips_as_term_with_coding() -> Check {
    let expert = ReviewStatus::from_source_label("reviewed by expert panel")
        .ok_or("expert panel review status")?;
    assert_eq!(expert, ReviewStatus::ExpertPanel, "expert panel variant");
    assert_eq!(expert.code(), "expert_panel", "expert panel code");

    let title: ClinvarVariationTitle = round_trip(json!({
        "label": "VCV000038077",
        "classifications": [{
            "domain": "germline",
            "classification": "Pathogenic",
            "review_status": {
                "label": "reviewed by expert panel",
                "codings": [{"system": "clinvar_review_status", "code": "expert_panel"}]
            }
        }]
    }))?;
    let review = title
        .classifications
        .first()
        .and_then(|item| item.review_status.as_ref())
        .ok_or("title review_status")?;
    assert_eq!(
        review.label.as_str(),
        "reviewed by expert panel",
        "summary review label"
    );
    assert_eq!(
        review.codings.as_ref(),
        &[FrameworkCode::ClinvarReviewStatus(
            ReviewStatus::ExpertPanel
        )],
        "summary review coding"
    );

    let assertion: VariantAssertion = round_trip(json!({
        "kind": "vcv",
        "domain": "germline",
        "record": "VCV000038077",
        "statement_unmapped": true,
        "unmapped": {
            "attribution": {"source": "ClinVar", "record": "VCV000038077"},
            "review_status": {
                "label": "reviewed by expert panel",
                "codings": [{"system": "clinvar_review_status", "code": "expert_panel"}]
            }
        }
    }))?;
    let unmapped_review = assertion
        .unmapped
        .as_ref()
        .and_then(|item| item.review_status.as_ref())
        .ok_or("unmapped review_status")?;
    assert_eq!(
        unmapped_review.label.as_str(),
        "reviewed by expert panel",
        "unmapped review label"
    );
    assert_eq!(
        unmapped_review.codings.as_ref(),
        &[FrameworkCode::ClinvarReviewStatus(
            ReviewStatus::ExpertPanel
        )],
        "unmapped review coding"
    );
    Ok(())
}

#[test]
fn known_origins_round_trip_as_term_with_codings() -> Check {
    for (label, code, expected) in [
        ("not-reported", "not_reported", AlleleOrigin::NotReported),
        (
            "tested-inconclusive",
            "tested_inconclusive",
            AlleleOrigin::TestedInconclusive,
        ),
        (
            "experimentally generated",
            "experimentally_generated",
            AlleleOrigin::ExperimentallyGenerated,
        ),
    ] {
        let origin = AlleleOrigin::from_source_label(label)
            .ok_or_else(|| format!("origin label must parse: {label}"))?;
        assert_eq!(origin, expected, "origin variant for {label}");
        assert_eq!(label.parse::<AlleleOrigin>()?, expected, "FromStr {label}");
        assert_eq!(origin.as_str(), label, "as_str for {code}");
        assert_eq!(origin.to_string(), label, "Display for {code}");
        assert_eq!(origin.code(), code, "wire code for {label}");
        assert_eq!(AlleleOrigin::from_code(code)?, expected, "from_code {code}");
        assert_eq!(serde_json::to_value(origin)?, json!(code), "serialize");
        assert_eq!(
            serde_json::from_value::<AlleleOrigin>(json!(code))?,
            expected,
            "deserialize {code}"
        );

        let coding_wire = json!({"system": "clinvar_allele_origin", "code": code});
        let coding = FrameworkCode::from_system_code("clinvar_allele_origin", code)?;
        assert_eq!(
            coding,
            FrameworkCode::ClinvarAlleleOrigin(expected),
            "FrameworkCode for {code}"
        );
        let _: FrameworkCode = round_trip(coding_wire.clone())?;

        let obs: AssertionObservation = round_trip(json!({
            "origin": {"label": label, "codings": [coding_wire]}
        }))?;
        let term = obs.origin.as_ref().ok_or("origin present")?;
        assert_eq!(term.label.as_str(), label, "observation label");
        assert_eq!(
            term.codings.as_ref(),
            &[FrameworkCode::ClinvarAlleleOrigin(expected)],
            "observation coding"
        );
    }
    Ok(())
}

#[test]
fn distinct_origins_returns_unique_terms_in_first_seen_order() -> Check {
    let germline = json!({
        "label": "germline",
        "codings": [{"system": "clinvar_allele_origin", "code": "germline"}]
    });
    let not_reported = json!({
        "label": "not-reported",
        "codings": [{"system": "clinvar_allele_origin", "code": "not_reported"}]
    });
    let mosaic = json!({"label": "mosaic"});
    let tested_inconclusive = json!({
        "label": "tested-inconclusive",
        "codings": [{"system": "clinvar_allele_origin", "code": "tested_inconclusive"}]
    });
    let experimentally_generated = json!({
        "label": "experimentally generated",
        "codings": [{"system": "clinvar_allele_origin", "code": "experimentally_generated"}]
    });

    let detail: AssertionDetail = round_trip(json!({
        "observations": [
            {"origin": germline},
            {"species": "human"},
            {"origin": not_reported},
            {"origin": germline},
            {"origin": mosaic},
            {"origin": mosaic},
            {"origin": tested_inconclusive},
            {"origin": experimentally_generated}
        ]
    }))?;
    assert_eq!(detail.observations.len(), 8, "all observations retained");
    let origins: Vec<&Term> = detail.distinct_origins();
    assert_eq!(
        origins
            .iter()
            .map(|term| term.label.as_str())
            .collect::<Vec<_>>(),
        [
            "germline",
            "not-reported",
            "mosaic",
            "tested-inconclusive",
            "experimentally generated"
        ],
        "unique origins in first-seen order"
    );
    assert!(
        origins
            .get(2)
            .ok_or("third distinct origin")?
            .codings
            .is_empty(),
        "unlisted origin keeps empty codings"
    );
    assert_eq!(
        serde_json::to_value(origins)?,
        json!([
            germline,
            not_reported,
            mosaic,
            tested_inconclusive,
            experimentally_generated
        ]),
        "distinct origin terms serialize unchanged"
    );
    Ok(())
}

#[test]
fn unchanged_wire_codes_and_retired_label_stay_valid() -> Check {
    let retired = "no classification for the individual variant";
    assert_eq!(
        ReviewStatus::from_source_label(retired),
        Some(ReviewStatus::NoClassificationForIndividualVariant),
        "retired label stays accepted"
    );
    assert_eq!(
        retired.parse::<ReviewStatus>()?,
        ReviewStatus::NoClassificationForIndividualVariant,
        "FromStr accepts retired label"
    );

    for code in [
        "practice_guideline",
        "expert_panel",
        "criteria_provided_multiple_submitters_no_conflicts",
        "criteria_provided_conflicting_classifications",
        "criteria_provided_multiple_submitters",
        "criteria_provided_single_submitter",
        "no_assertion_criteria_provided",
        "no_classification_provided",
        "no_classification_for_the_individual_variant",
        "flagged_submission",
        "no_classifications_from_unflagged_records",
    ] {
        let status = ReviewStatus::from_code(code)?;
        assert_eq!(status.code(), code, "review status wire code");
        assert_eq!(serde_json::to_value(status)?, json!(code), "serialize code");
        assert_eq!(
            serde_json::from_value::<ReviewStatus>(json!(code))?,
            status,
            "deserialize code"
        );
        let coding: FrameworkCode =
            round_trip(json!({"system": "clinvar_review_status", "code": code}))?;
        assert_eq!(
            coding,
            FrameworkCode::ClinvarReviewStatus(status),
            "review status coding"
        );
    }

    for code in [
        "germline",
        "somatic",
        "de_novo",
        "inherited",
        "maternal",
        "paternal",
        "biparental",
        "uniparental",
        "not_provided",
        "unknown",
        "not_applicable",
        "not_reported",
    ] {
        let origin = AlleleOrigin::from_code(code)?;
        assert_eq!(origin.code(), code, "origin wire code");
        assert_eq!(serde_json::to_value(origin)?, json!(code), "serialize code");
        assert_eq!(
            serde_json::from_value::<AlleleOrigin>(json!(code))?,
            origin,
            "deserialize code"
        );
        let coding: FrameworkCode =
            round_trip(json!({"system": "clinvar_allele_origin", "code": code}))?;
        assert_eq!(
            coding,
            FrameworkCode::ClinvarAlleleOrigin(origin),
            "origin coding"
        );
    }
    Ok(())
}

#[test]
fn unchanged_statement_and_somatic_fields_round_trip() -> Check {
    let _: Statement = round_trip(json!({
        "subject": {"level": "gene", "label": "SYNTH1"},
        "proposition": "pathogenicity",
        "classification": {"label": "Pathogenic"},
        "strength": {
            "label": "reviewed by expert panel",
            "codings": [{"system": "clinvar_review_status", "code": "expert_panel"}]
        },
        "allele_origin": {
            "label": "not-reported",
            "codings": [{"system": "clinvar_allele_origin", "code": "not_reported"}]
        },
        "attribution": {"source": "ClinVar", "record": "VCV000038077"}
    }))?;
    let _: AssertionDetail = round_trip(json!({
        "clinical_impact": {
            "assertion_type": "therapeutic",
            "significance": "sensitivity_response"
        },
        "impact_therapies": "Cobimetinib;Vemurafenib"
    }))?;
    Ok(())
}

#[cfg(feature = "schema")]
fn published_schema(id: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let (_, document) = biodata::schema::published()
        .iter()
        .find(|(published_id, _)| *published_id == id)
        .ok_or_else(|| format!("{id} must be published"))?;
    Ok(serde_json::from_str(document)?)
}

#[cfg(feature = "schema")]
#[test]
fn published_assertion_schemas_accept_terms_and_refuse_bare_strings() -> Check {
    let published = biodata::schema::published();
    for retired in [
        "biodata.clinvar-summary-classification/1",
        "biodata.clinvar-variation-title/1",
        "biodata.unmapped-assertion/2",
        "biodata.assertion-observation/1",
        "biodata.assertion-detail/3",
    ] {
        assert!(
            !published.iter().any(|(id, _)| *id == retired),
            "{retired} must be retired"
        );
    }

    let summary_v = jsonschema::validator_for(&published_schema(
        "biodata.clinvar-summary-classification/2",
    )?)?;
    assert!(
        summary_v.is_valid(&json!({
            "domain": "germline",
            "classification": "Pathogenic",
            "review_status": {"label": "reviewed by regional panel"}
        })),
        "summary accepts Term"
    );
    assert!(
        !summary_v.is_valid(&json!({
            "domain": "germline",
            "classification": "Pathogenic",
            "review_status": "reviewed by expert panel"
        })),
        "summary refuses bare string"
    );

    let title_v =
        jsonschema::validator_for(&published_schema("biodata.clinvar-variation-title/2")?)?;
    assert!(
        title_v.is_valid(&json!({
            "classifications": [{
                "domain": "germline",
                "classification": "Pathogenic",
                "review_status": {
                    "label": "reviewed by expert panel",
                    "codings": [{"system": "clinvar_review_status", "code": "expert_panel"}]
                }
            }]
        })),
        "variation title accepts Term review_status"
    );

    let unmapped_v = jsonschema::validator_for(&published_schema("biodata.unmapped-assertion/3")?)?;
    assert!(
        unmapped_v.is_valid(&json!({
            "attribution": {"source": "ClinVar"},
            "review_status": {"label": "reviewed by regional panel"}
        })),
        "unmapped accepts Term"
    );
    assert!(
        !unmapped_v.is_valid(&json!({
            "attribution": {"source": "ClinVar"},
            "review_status": "reviewed by regional panel"
        })),
        "unmapped refuses bare string"
    );
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn published_observation_and_vocabulary_schemas_match_contract() -> Check {
    let obs_v = jsonschema::validator_for(&published_schema("biodata.assertion-observation/2")?)?;
    assert!(
        obs_v.is_valid(&json!({"origin": {"label": "mosaic"}})),
        "observation accepts unlisted Term"
    );
    assert!(
        obs_v.is_valid(&json!({
            "origin": {
                "label": "tested-inconclusive",
                "codings": [{"system": "clinvar_allele_origin", "code": "tested_inconclusive"}]
            }
        })),
        "observation accepts coded Term"
    );
    assert!(
        !obs_v.is_valid(&json!({"origin": "germline"})),
        "observation refuses bare string"
    );

    let detail_v = jsonschema::validator_for(&published_schema("biodata.assertion-detail/4")?)?;
    assert!(
        detail_v.is_valid(&json!({"observations": [{"origin": {"label": "mosaic"}}]})),
        "detail accepts Term origin"
    );
    assert!(
        !detail_v.is_valid(&json!({"observations": [{"origin": "germline"}]})),
        "detail refuses bare string origin"
    );

    let assertion_v = jsonschema::validator_for(&published_schema("biodata.variant-assertion/5")?)?;
    assert!(
        assertion_v.is_valid(&json!({
            "kind": "scv",
            "domain": "germline",
            "detail": {"observations": [{"origin": {"label": "mosaic"}}]}
        })),
        "variant assertion /5 accepts Term origin"
    );

    let rev_v = jsonschema::validator_for(&published_schema("biodata.clinvar-review-status/2")?)?;
    assert!(
        rev_v.is_valid(&json!("no_classification_for_the_individual_variant")),
        "review status keeps wire code"
    );
    assert!(
        !rev_v.is_valid(&json!("no_classification_for_the_single_variant")),
        "review status refuses new wire code"
    );

    let orig_v = jsonschema::validator_for(&published_schema("biodata.clinvar-allele-origin/2")?)?;
    assert!(
        orig_v.is_valid(&json!("tested_inconclusive")),
        "origin accepts tested_inconclusive"
    );
    assert!(
        orig_v.is_valid(&json!("experimentally_generated")),
        "origin accepts experimentally_generated"
    );
    assert!(
        !orig_v.is_valid(&json!("mosaic")),
        "origin refuses unlisted wire code"
    );
    Ok(())
}
