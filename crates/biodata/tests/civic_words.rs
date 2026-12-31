//! CIViC TSV display spellings and variant origin codes (ticket 0121).
//!
//! Every CIViC display and GraphQL spelling follows CIViC's CC0-1.0 schema and nightly exports
//! (`https://civicdb.org/downloads/nightly/nightly-ClinicalEvidenceSummaries.tsv`,
//! `https://civicdb.org/downloads/nightly/nightly-AssertionSummaries.tsv`, and
//! `https://civicdb.org/api/graphql`); `EID13309` and `AID41` are public CC0-1.0 CIViC records.
//! Unlisted and refused cases are synthetic.
use biodata::{
    AlleleOrigin, CivicDirection, CivicKind, CivicNativeClaim, CivicSignificance, CivicStatement,
    CivicStatus, CivicTherapyInteractionType, CivicVariantOriginCode, FrameworkCode, Statement,
    Term,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

const ALL_STATUSES: [(CivicStatus, &str, &str); 3] = [
    (CivicStatus::Accepted, "ACCEPTED", "accepted"),
    (CivicStatus::Submitted, "SUBMITTED", "submitted"),
    (CivicStatus::Rejected, "REJECTED", "rejected"),
];

const ALL_KINDS: [(CivicKind, &str, &str, bool); 6] = [
    (CivicKind::Diagnostic, "DIAGNOSTIC", "Diagnostic", true),
    (CivicKind::Prognostic, "PROGNOSTIC", "Prognostic", true),
    (CivicKind::Predictive, "PREDICTIVE", "Predictive", true),
    (
        CivicKind::Predisposing,
        "PREDISPOSING",
        "Predisposing",
        true,
    ),
    (CivicKind::Functional, "FUNCTIONAL", "Functional", false),
    (CivicKind::Oncogenic, "ONCOGENIC", "Oncogenic", true),
];

const ALL_DIRECTIONS: [(CivicDirection, &str, &str, bool); 3] = [
    (CivicDirection::Supports, "SUPPORTS", "Supports", true),
    (
        CivicDirection::DoesNotSupport,
        "DOES_NOT_SUPPORT",
        "Does Not Support",
        true,
    ),
    (CivicDirection::NotApplicable, "NA", "N/A", false),
];

const ALL_THERAPY_INTERACTIONS: [(CivicTherapyInteractionType, &str, &str); 3] = [
    (
        CivicTherapyInteractionType::Combination,
        "COMBINATION",
        "Combination",
    ),
    (
        CivicTherapyInteractionType::Substitutes,
        "SUBSTITUTES",
        "Substitutes",
    ),
    (
        CivicTherapyInteractionType::Sequential,
        "SEQUENTIAL",
        "Sequential",
    ),
];

// (variant, graphql, tsv, in_evidence, in_assertion)
const ALL_SIGNIFICANCES: [(CivicSignificance, &str, &str, bool, bool); 25] = [
    (
        CivicSignificance::SensitivityResponse,
        "SENSITIVITYRESPONSE",
        "Sensitivity/Response",
        true,
        true,
    ),
    (
        CivicSignificance::Resistance,
        "RESISTANCE",
        "Resistance",
        true,
        true,
    ),
    (
        CivicSignificance::BetterOutcome,
        "BETTER_OUTCOME",
        "Better Outcome",
        true,
        true,
    ),
    (
        CivicSignificance::PoorOutcome,
        "POOR_OUTCOME",
        "Poor Outcome",
        true,
        true,
    ),
    (
        CivicSignificance::Positive,
        "POSITIVE",
        "Positive",
        true,
        true,
    ),
    (
        CivicSignificance::Negative,
        "NEGATIVE",
        "Negative",
        true,
        true,
    ),
    (CivicSignificance::NotApplicable, "NA", "N/A", true, true),
    (
        CivicSignificance::AdverseResponse,
        "ADVERSE_RESPONSE",
        "Adverse Response",
        true,
        true,
    ),
    (
        CivicSignificance::Pathogenic,
        "PATHOGENIC",
        "Pathogenic",
        true,
        true,
    ),
    (
        CivicSignificance::LikelyPathogenic,
        "LIKELY_PATHOGENIC",
        "Likely Pathogenic",
        true,
        true,
    ),
    (CivicSignificance::Benign, "BENIGN", "Benign", true, true),
    (
        CivicSignificance::LikelyBenign,
        "LIKELY_BENIGN",
        "Likely Benign",
        true,
        true,
    ),
    (
        CivicSignificance::UncertainSignificance,
        "UNCERTAIN_SIGNIFICANCE",
        "Uncertain Significance",
        true,
        true,
    ),
    (
        CivicSignificance::ReducedSensitivity,
        "REDUCED_SENSITIVITY",
        "Reduced Sensitivity",
        true,
        true,
    ),
    (
        CivicSignificance::GainOfFunction,
        "GAIN_OF_FUNCTION",
        "Gain of Function",
        true,
        false,
    ),
    (
        CivicSignificance::LossOfFunction,
        "LOSS_OF_FUNCTION",
        "Loss of Function",
        true,
        false,
    ),
    (
        CivicSignificance::UnalteredFunction,
        "UNALTERED_FUNCTION",
        "Unaltered Function",
        true,
        false,
    ),
    (
        CivicSignificance::Neomorphic,
        "NEOMORPHIC",
        "Neomorphic",
        true,
        false,
    ),
    (
        CivicSignificance::UnknownFunction,
        "UNKNOWN",
        "Unknown",
        true,
        false,
    ),
    (
        CivicSignificance::DominantNegative,
        "DOMINANT_NEGATIVE",
        "Dominant Negative",
        true,
        false,
    ),
    (
        CivicSignificance::Predisposition,
        "PREDISPOSITION",
        "Predisposition",
        true,
        false,
    ),
    (
        CivicSignificance::Protectiveness,
        "PROTECTIVENESS",
        "Protectiveness",
        true,
        false,
    ),
    (
        CivicSignificance::Oncogenicity,
        "ONCOGENICITY",
        "Oncogenicity",
        true,
        false,
    ),
    (
        CivicSignificance::LikelyOncogenic,
        "LIKELY_ONCOGENIC",
        "Likely Oncogenic",
        true,
        true,
    ),
    (
        CivicSignificance::Oncogenic,
        "ONCOGENIC",
        "Oncogenic",
        false,
        true,
    ),
];

const ALL_ORIGINS: [(CivicVariantOriginCode, &str, &str, &str); 7] = [
    (
        CivicVariantOriginCode::Somatic,
        "somatic",
        "SOMATIC",
        "Somatic",
    ),
    (
        CivicVariantOriginCode::RareGermline,
        "rare_germline",
        "RARE_GERMLINE",
        "Rare Germline",
    ),
    (
        CivicVariantOriginCode::CommonGermline,
        "common_germline",
        "COMMON_GERMLINE",
        "Common Germline",
    ),
    (
        CivicVariantOriginCode::Unknown,
        "unknown",
        "UNKNOWN",
        "Unknown",
    ),
    (
        CivicVariantOriginCode::Combined,
        "combined",
        "COMBINED",
        "Combined",
    ),
    (CivicVariantOriginCode::Mixed, "mixed", "MIXED", "Mixed"),
    (
        CivicVariantOriginCode::NotApplicable,
        "not_applicable",
        "NA",
        "N/A",
    ),
];

fn round_trip<T: DeserializeOwned + Serialize>(wire: Value) -> Result<T, serde_json::Error> {
    let value: T = serde_json::from_value(wire.clone())?;
    assert_eq!(serde_json::to_value(&value)?, wire, "round-trip JSON");
    Ok(value)
}

fn check_tsv_enum<T>(
    variant: &T,
    graphql: &str,
    tsv: &str,
    from_tsv: fn(&str) -> T,
    as_str: fn(&T) -> &str,
    is_unknown: fn(&T) -> bool,
) -> Check
where
    T: DeserializeOwned + Serialize + PartialEq + std::fmt::Debug,
{
    let parsed = from_tsv(tsv);
    assert_eq!(&parsed, variant, "from_tsv maps {tsv:?} to {variant:?}");
    assert!(!is_unknown(&parsed), "known TSV spelling {tsv:?}");
    assert_eq!(
        as_str(&parsed),
        graphql,
        "canonical wire string for {tsv:?}"
    );
    assert_eq!(
        serde_json::to_value(&parsed)?,
        json!(graphql),
        "JSON serialization writes GraphQL spelling for {tsv:?}"
    );
    assert_eq!(
        &round_trip::<T>(json!(graphql))?,
        variant,
        "GraphQL JSON round-trip for {graphql}"
    );
    assert!(
        is_unknown(&from_tsv(graphql)),
        "from_tsv keeps GraphQL spelling {graphql} as Unknown"
    );
    let wire_tsv: T = serde_json::from_value(json!(tsv))?;
    assert!(
        is_unknown(&wire_tsv),
        "JSON deserialization keeps TSV spelling {tsv:?} as Unknown"
    );
    Ok(())
}

#[test]
fn civic_enums_read_every_tsv_spelling_and_serialize_graphql_spellings() -> Check {
    for (variant, graphql, tsv) in ALL_STATUSES {
        check_tsv_enum(
            &variant,
            graphql,
            tsv,
            CivicStatus::from_tsv,
            CivicStatus::as_str,
            CivicStatus::is_unknown,
        )?;
    }
    for (variant, graphql, tsv, _) in ALL_KINDS {
        check_tsv_enum(
            &variant,
            graphql,
            tsv,
            CivicKind::from_tsv,
            CivicKind::as_str,
            CivicKind::is_unknown,
        )?;
    }
    for (variant, graphql, tsv, _) in ALL_DIRECTIONS {
        check_tsv_enum(
            &variant,
            graphql,
            tsv,
            CivicDirection::from_tsv,
            CivicDirection::as_str,
            CivicDirection::is_unknown,
        )?;
    }
    for (variant, graphql, tsv) in ALL_THERAPY_INTERACTIONS {
        check_tsv_enum(
            &variant,
            graphql,
            tsv,
            CivicTherapyInteractionType::from_tsv,
            CivicTherapyInteractionType::as_str,
            CivicTherapyInteractionType::is_unknown,
        )?;
    }
    for (variant, graphql, tsv, _, _) in ALL_SIGNIFICANCES {
        check_tsv_enum(
            &variant,
            graphql,
            tsv,
            CivicSignificance::from_tsv,
            CivicSignificance::as_str,
            CivicSignificance::is_unknown,
        )?;
    }
    Ok(())
}

#[test]
fn from_tsv_keeps_unrecognized_values_verbatim_in_unknown() {
    for synthetic in ["", "Synthetic Word", "Predictive ", " Predictive"] {
        let status = CivicStatus::from_tsv(synthetic);
        assert!(status.is_unknown(), "unknown status {synthetic:?}");
        assert_eq!(status.as_str(), synthetic, "verbatim status {synthetic:?}");

        let kind = CivicKind::from_tsv(synthetic);
        assert!(kind.is_unknown(), "unknown kind {synthetic:?}");
        assert_eq!(kind.as_str(), synthetic, "verbatim kind {synthetic:?}");

        let direction = CivicDirection::from_tsv(synthetic);
        assert!(direction.is_unknown(), "unknown direction {synthetic:?}");
        assert_eq!(
            direction.as_str(),
            synthetic,
            "verbatim direction {synthetic:?}"
        );

        let interaction = CivicTherapyInteractionType::from_tsv(synthetic);
        assert!(
            interaction.is_unknown(),
            "unknown interaction {synthetic:?}"
        );
        assert_eq!(
            interaction.as_str(),
            synthetic,
            "verbatim interaction {synthetic:?}"
        );

        let sig = CivicSignificance::from_tsv(synthetic);
        assert!(sig.is_unknown(), "unknown significance {synthetic:?}");
        assert_eq!(
            sig.as_str(),
            synthetic,
            "verbatim significance {synthetic:?}"
        );
    }
}

#[test]
fn tsv_membership_constructors_enforce_evidence_and_assertion_vocabularies() {
    for (variant, _, tsv, in_assertion) in ALL_KINDS {
        let parsed = CivicKind::from_assertion_tsv(tsv);
        if in_assertion {
            assert_eq!(parsed, variant, "assertion kind accepts {tsv:?}");
            assert!(!parsed.is_unknown(), "known assertion kind {tsv:?}");
        } else {
            assert!(parsed.is_unknown(), "assertion kind excludes {tsv:?}");
            assert_eq!(parsed.as_str(), tsv, "excluded kind keeps TSV spelling");
        }
    }

    for (variant, _, tsv, in_assertion) in ALL_DIRECTIONS {
        let parsed = CivicDirection::from_assertion_tsv(tsv);
        if in_assertion {
            assert_eq!(parsed, variant, "assertion direction accepts {tsv:?}");
            assert!(!parsed.is_unknown(), "known assertion direction {tsv:?}");
        } else {
            assert!(parsed.is_unknown(), "assertion direction excludes {tsv:?}");
            assert_eq!(
                parsed.as_str(),
                tsv,
                "excluded direction keeps TSV spelling"
            );
        }
    }

    for (variant, _, tsv, in_evidence, in_assertion) in ALL_SIGNIFICANCES {
        let ev = CivicSignificance::from_evidence_tsv(tsv);
        if in_evidence {
            assert_eq!(ev, variant, "evidence significance accepts {tsv:?}");
            assert!(!ev.is_unknown(), "known evidence significance {tsv:?}");
        } else {
            assert!(ev.is_unknown(), "evidence significance excludes {tsv:?}");
            assert_eq!(
                ev.as_str(),
                tsv,
                "excluded evidence significance keeps TSV spelling"
            );
        }

        let asrt = CivicSignificance::from_assertion_tsv(tsv);
        if in_assertion {
            assert_eq!(asrt, variant, "assertion significance accepts {tsv:?}");
            assert!(!asrt.is_unknown(), "known assertion significance {tsv:?}");
        } else {
            assert!(asrt.is_unknown(), "assertion significance excludes {tsv:?}");
            assert_eq!(
                asrt.as_str(),
                tsv,
                "excluded assertion significance keeps TSV spelling"
            );
        }
    }
}

#[test]
fn eid13309_reads_identically_from_tsv_and_graphql() {
    assert_eq!(
        CivicKind::from_tsv("Predictive"),
        CivicKind::from("PREDICTIVE".to_owned()),
        "EID13309 kind agrees across TSV and GraphQL"
    );
    assert_eq!(
        CivicDirection::from_tsv("Supports"),
        CivicDirection::from("SUPPORTS".to_owned()),
        "EID13309 direction agrees across TSV and GraphQL"
    );
    assert_eq!(
        CivicSignificance::from_evidence_tsv("Sensitivity/Response"),
        CivicSignificance::from_evidence("SENSITIVITYRESPONSE".to_owned()),
        "EID13309 significance agrees across TSV and GraphQL"
    );
    assert_eq!(
        CivicStatus::from_tsv("accepted"),
        CivicStatus::from("ACCEPTED".to_owned()),
        "EID13309 status agrees across TSV and GraphQL"
    );
    assert_eq!(
        CivicTherapyInteractionType::from_tsv("Combination"),
        CivicTherapyInteractionType::from("COMBINATION".to_owned()),
        "EID13309 therapy interaction agrees across TSV and GraphQL"
    );
    assert_eq!(
        CivicVariantOriginCode::from_source_label("Somatic"),
        CivicVariantOriginCode::from_source_label("SOMATIC"),
        "EID13309 origin agrees across TSV and GraphQL"
    );
}

#[test]
fn aid41_reads_identically_from_tsv_and_graphql() -> Check {
    assert_eq!(
        CivicKind::from_assertion_tsv("Predisposing"),
        CivicKind::from_assertion("PREDISPOSING".to_owned()),
        "AID41 assertion type agrees across TSV and GraphQL"
    );
    assert_eq!(
        CivicDirection::from_assertion_tsv("Supports"),
        CivicDirection::from_assertion("SUPPORTS".to_owned()),
        "AID41 assertion direction agrees across TSV and GraphQL"
    );
    assert_eq!(
        CivicSignificance::from_assertion_tsv("Uncertain Significance"),
        CivicSignificance::from_assertion("UNCERTAIN_SIGNIFICANCE".to_owned()),
        "AID41 assertion significance agrees across TSV and GraphQL"
    );
    let aid41_origin = CivicVariantOriginCode::from_source_label("Rare Germline")
        .ok_or("AID41 TSV Rare Germline must resolve")?;
    assert_eq!(
        CivicVariantOriginCode::from_source_label("RARE_GERMLINE"),
        Some(aid41_origin),
        "AID41 origin agrees across TSV and GraphQL"
    );
    let aid41_origin_term: Term = round_trip(json!({
        "label": "Rare Germline",
        "codings": [{"system": "civic_variant_origin", "code": "rare_germline"}]
    }))?;
    assert_eq!(
        aid41_origin_term.codings.as_ref(),
        &[FrameworkCode::CivicVariantOrigin(aid41_origin)],
        "AID41 origin term carries civic_variant_origin coding"
    );

    let _: CivicStatement = round_trip(json!({
        "statement": {
            "subject": {"level": "gene", "label": "VHL"},
            "proposition": "pathogenicity",
            "classification": {"label": "Uncertain Significance"},
            "allele_origin": {
                "label": "Rare Germline",
                "codings": [{"system": "civic_variant_origin", "code": "rare_germline"}]
            },
            "attribution": {"source": "CIViC", "record": "AID41"}
        },
        "record": {"namespace": "CIViC", "id": "AID41"},
        "kind": "PREDISPOSING",
        "status": "ACCEPTED",
        "direction": "SUPPORTS",
        "significance": "UNCERTAIN_SIGNIFICANCE"
    }))?;
    Ok(())
}

#[test]
fn all_7_civic_variant_origin_codes_round_trip_via_framework_code_and_labels() -> Check {
    for (variant, code, graphql, tsv) in ALL_ORIGINS {
        assert_eq!(variant.code(), code, "wire code for {variant:?}");
        assert_eq!(
            CivicVariantOriginCode::from_source_label(graphql),
            Some(variant),
            "GraphQL origin {graphql}"
        );
        assert_eq!(
            CivicVariantOriginCode::from_source_label(tsv),
            Some(variant),
            "TSV origin {tsv}"
        );
        assert_eq!(
            round_trip::<CivicVariantOriginCode>(json!(code))?,
            variant,
            "direct JSON round-trip for {code}"
        );

        let coding = FrameworkCode::from_system_code("civic_variant_origin", code)?;
        assert_eq!(
            coding,
            FrameworkCode::CivicVariantOrigin(variant),
            "from_system_code variant for {code}"
        );
        assert_eq!(
            coding.system(),
            "civic_variant_origin",
            "system name for {code}"
        );
        assert_eq!(coding.code(), code, "coding.code() for {code}");

        let wire = json!({"system": "civic_variant_origin", "code": code});
        assert_eq!(
            serde_json::to_value(coding)?,
            wire,
            "FrameworkCode JSON for {code}"
        );
        assert_eq!(
            round_trip::<FrameworkCode>(wire)?,
            coding,
            "FrameworkCode round-trip for {code}"
        );
    }
    Ok(())
}

#[test]
fn civic_variant_origin_preserves_unknown_labels_and_optional_absence() -> Check {
    let future_origin: Term = round_trip(json!({"label": "Synthetic Future Origin"}))?;
    assert!(
        future_origin.codings.is_empty(),
        "unknown origin keeps empty codings"
    );

    let native_with_origin: CivicNativeClaim = round_trip(json!({
        "allele_origin": {
            "label": "N/A",
            "codings": [{"system": "civic_variant_origin", "code": "not_applicable"}]
        },
        "attribution": {"source": "CIViC", "record": "EID1"}
    }))?;
    assert_eq!(
        native_with_origin
            .allele_origin
            .as_ref()
            .map(|term| term.codings.as_ref()),
        Some(
            [FrameworkCode::CivicVariantOrigin(
                CivicVariantOriginCode::NotApplicable,
            )]
            .as_slice()
        ),
        "CivicNativeClaim keeps civic_variant_origin coding"
    );

    let statement_without_origin: Statement = round_trip(json!({
        "subject": {"level": "gene", "label": "SYNTH1"},
        "proposition": "therapeutic_response",
        "classification": {"label": "SENSITIVITYRESPONSE"},
        "attribution": {"source": "CIViC", "record": "EID1"}
    }))?;
    assert_eq!(
        statement_without_origin.allele_origin, None,
        "absent allele_origin stays None"
    );
    Ok(())
}

#[test]
fn civic_variant_origin_refuses_other_vocabularies() {
    for refused in [
        "de novo",
        "germline",
        "Germline",
        "GERMLINE",
        "somatic",
        "rare_germline",
        "common_germline",
        "unknown",
        "combined",
        "mixed",
        "not_applicable",
        "Somatic ",
        " Somatic",
        "",
        "synthetic_origin",
    ] {
        assert_eq!(
            CivicVariantOriginCode::from_source_label(refused),
            None,
            "from_source_label must refuse {refused:?}"
        );
    }

    for refused_code in [
        "de_novo",
        "de novo",
        "germline",
        "SOMATIC",
        "Somatic",
        "Rare Germline",
        "NA",
        "N/A",
        "",
        "synthetic_origin",
    ] {
        assert!(
            FrameworkCode::from_system_code("civic_variant_origin", refused_code).is_err(),
            "from_system_code must refuse {refused_code:?}"
        );
        assert!(
            serde_json::from_value::<CivicVariantOriginCode>(json!(refused_code)).is_err(),
            "JSON must refuse CivicVariantOriginCode {refused_code:?}"
        );
        assert!(
            serde_json::from_value::<FrameworkCode>(json!({
                "system": "civic_variant_origin",
                "code": refused_code
            }))
            .is_err(),
            "JSON must refuse FrameworkCode {refused_code:?}"
        );
    }
}

#[test]
fn clinvar_allele_origin_stays_separate_from_civic_variant_origin() -> Check {
    for (clinvar_code, variant) in [
        ("germline", AlleleOrigin::Germline),
        ("somatic", AlleleOrigin::Somatic),
        ("de_novo", AlleleOrigin::DeNovo),
        ("unknown", AlleleOrigin::Unknown),
    ] {
        let coding = FrameworkCode::from_system_code("clinvar_allele_origin", clinvar_code)?;
        assert_eq!(
            coding,
            FrameworkCode::ClinvarAlleleOrigin(variant),
            "clinvar_allele_origin keeps {clinvar_code}"
        );
        let wire = json!({"system": "clinvar_allele_origin", "code": clinvar_code});
        assert_eq!(
            round_trip::<FrameworkCode>(wire)?,
            coding,
            "clinvar_allele_origin round-trips {clinvar_code}"
        );
    }
    for civic_only in ["rare_germline", "common_germline", "combined", "mixed"] {
        assert!(
            FrameworkCode::from_system_code("clinvar_allele_origin", civic_only).is_err(),
            "clinvar_allele_origin must not accept CIViC-only {civic_only}"
        );
    }
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn published_schemas_validate_civic_variant_origin_codes_and_refuse_invalid() -> Check {
    let find = |id: &str| -> Result<Value, Box<dyn std::error::Error>> {
        let (_, document) = biodata::schema::published()
            .iter()
            .find(|(published_id, _)| *published_id == id)
            .ok_or_else(|| format!("{id} must be published"))?;
        Ok(serde_json::from_str(document)?)
    };

    let origin_v = jsonschema::validator_for(&find("biodata.civic-variant-origin-code/1")?)?;
    let framework_v = jsonschema::validator_for(&find("biodata.framework-code/2")?)?;

    for (_, code, _, _) in ALL_ORIGINS {
        assert!(
            origin_v.is_valid(&json!(code)),
            "origin schema accepts {code}"
        );
        assert!(
            framework_v.is_valid(&json!({"system": "civic_variant_origin", "code": code})),
            "framework schema accepts civic_variant_origin/{code}"
        );
    }

    for invalid in [
        "germline",
        "de_novo",
        "de novo",
        "SOMATIC",
        "Rare Germline",
        "N/A",
        "synthetic_origin",
    ] {
        assert!(
            !origin_v.is_valid(&json!(invalid)),
            "origin schema refuses {invalid}"
        );
        assert!(
            !framework_v.is_valid(&json!({"system": "civic_variant_origin", "code": invalid})),
            "framework schema refuses civic_variant_origin/{invalid}"
        );
    }
    Ok(())
}
