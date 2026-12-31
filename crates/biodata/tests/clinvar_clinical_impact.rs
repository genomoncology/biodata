//! Somatic clinical impact pairs on ClinVar assertions.
//! Cases here are synthetic except public ClinVar submission SCV005870910 on VCV000013961
//! (NCBI public domain).
use biodata::{
    AssertionDetail, ClinVarValueError, ClinvarClinicalImpact, ClinvarImpactAssertionType,
    ClinvarImpactSignificance, SourceText, VariantAssertion,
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
fn unchanged_assertion_detail_and_records_without_somatic_impact() -> Check {
    let therapies_only: AssertionDetail = round_trip(json!({
        "impact_therapies": "Cobimetinib;Vemurafenib"
    }))?;
    assert_eq!(
        therapies_only
            .impact_therapies
            .as_ref()
            .map(|text| text.as_str()),
        Some("Cobimetinib;Vemurafenib"),
        "impact_therapies stays unchanged"
    );
    assert!(therapies_only.clinical_impact.is_none());

    let detail = json!({
        "impact_therapies": "synthetic drug A; synthetic drug B",
        "comments": ["synthetic comment"],
        "methods": ["clinical testing"],
        "conditions": [
            {"database": "MONDO", "accession": "MONDO:0000001", "id": "MONDO:0000001", "label": "synthetic disease"},
            {"id": "MONDO:0000002"}
        ],
        "conditions_missing": true,
        "condition_relationships": [{
            "relationship_type": "synthetic relation",
            "source_conditions": [{"label": "synthetic disease"}],
            "related_conditions": [{"database": "Synthetic Registry", "accession": "SR-0001"}]
        }],
        "observations": [{
            "origin": {
                "label": "somatic",
                "codings": [{"system": "clinvar_allele_origin", "code": "somatic"}]
            },
            "species": "human",
            "affected_status": "yes",
            "method": "clinical testing"
        }],
        "references": [{"role": "classification_support", "system": "pubmed", "id": "1"}],
        "summary": "synthetic summary",
        "unmet_criteria": [{"rule": {"label": "BA1"}}],
        "met_criteria": [{"rule": {"label": "PM2"}, "strength": "supporting"}],
        "gene_context": {"label": "SYNTH1"},
        "published": "2026-01",
        "approved": "2026",
        "document": {
            "uuid": "00000000-0000-4000-8000-000000000001",
            "native_id": "SYN-INTERPRETATION-1",
            "document_type": "VariantPathogenicityInterpretation"
        },
        "versions": ["1", "2"]
    });
    let _: AssertionDetail = round_trip(detail.clone())?;
    let _: VariantAssertion = round_trip(json!({
        "kind": "scv",
        "domain": "germline",
        "record": "SCV000000001",
        "submitter": "synthetic lab",
        "statement": {
            "subject": {"level": "gene", "label": "SYNTH1"},
            "proposition": "pathogenicity",
            "classification": {"label": "Pathogenic"},
            "attribution": {"source": "ClinVar", "record": "SCV000000001"}
        },
        "detail": detail
    }))?;
    let _: VariantAssertion = round_trip(json!({"kind": "vcv", "domain": "unclassified"}))?;
    Ok(())
}

#[test]
fn scv005870910_round_trips_with_clinical_impact_and_therapies() -> Check {
    // Public ClinVar record SCV005870910 on VCV000013961 (NCBI public domain).
    let parsed_scv: VariantAssertion = round_trip(json!({
        "kind": "scv",
        "domain": "somatic_clinical_impact",
        "record": "SCV005870910",
        "statement_unmapped": true,
        "unmapped": {
            "classification": "Tier I - Strong",
            "attribution": {"source": "ClinVar", "record": "SCV005870910"}
        },
        "detail": {
            "clinical_impact": {
                "assertion_type": "therapeutic",
                "significance": "sensitivity_response"
            },
            "impact_therapies": "Cobimetinib;Vemurafenib"
        }
    }))?;
    let impact = parsed_scv
        .detail
        .as_ref()
        .and_then(|detail| detail.clinical_impact.as_ref())
        .ok_or("SCV005870910 carries clinical_impact")?;
    assert_eq!(
        impact.assertion_type(),
        &ClinvarImpactAssertionType::Therapeutic
    );
    assert_eq!(
        impact.significance(),
        Some(&ClinvarImpactSignificance::SensitivityResponse)
    );
    Ok(())
}

#[test]
fn all_seven_known_somatic_impact_pairs_map_and_round_trip() -> Check {
    use ClinvarImpactAssertionType as Kind;
    use ClinvarImpactSignificance as Sig;
    let pairs = [
        (
            "therapeutic",
            Kind::Therapeutic,
            "sensitivity/response",
            "sensitivity_response",
            Sig::SensitivityResponse,
        ),
        (
            "therapeutic",
            Kind::Therapeutic,
            "resistance",
            "resistance",
            Sig::Resistance,
        ),
        (
            "therapeutic",
            Kind::Therapeutic,
            "reduced sensitivity",
            "reduced_sensitivity",
            Sig::ReducedSensitivity,
        ),
        (
            "diagnostic",
            Kind::Diagnostic,
            "supports diagnosis",
            "supports_diagnosis",
            Sig::SupportsDiagnosis,
        ),
        (
            "diagnostic",
            Kind::Diagnostic,
            "excludes diagnosis",
            "excludes_diagnosis",
            Sig::ExcludesDiagnosis,
        ),
        (
            "prognostic",
            Kind::Prognostic,
            "better outcome",
            "better_outcome",
            Sig::BetterOutcome,
        ),
        (
            "prognostic",
            Kind::Prognostic,
            "poor outcome",
            "poor_outcome",
            Sig::PoorOutcome,
        ),
    ];
    for (xml_kind, kind, xml_sig, wire_sig, sig) in pairs {
        let parsed_kind = ClinvarImpactAssertionType::from(xml_kind.to_owned());
        assert_eq!(parsed_kind, kind);
        assert!(!parsed_kind.is_unknown());
        assert_eq!(parsed_kind.as_str(), xml_kind);

        let parsed_sig = ClinvarImpactSignificance::from_source_label(xml_sig);
        assert_eq!(parsed_sig, sig);
        assert!(!parsed_sig.is_unknown());
        assert_eq!(parsed_sig.as_str(), wire_sig);

        let constructed = ClinvarClinicalImpact::new(parsed_kind, Some(parsed_sig))?;
        let wire = json!({"assertion_type": xml_kind, "significance": wire_sig});
        assert_eq!(serde_json::to_value(&constructed)?, wire);
        assert_eq!(
            round_trip::<ClinvarClinicalImpact>(wire.clone())?,
            constructed
        );
        let _: AssertionDetail = round_trip(json!({"clinical_impact": wire}))?;
    }
    Ok(())
}

#[test]
fn somatic_impact_accepts_absent_significance() -> Check {
    for (wire_kind, kind) in [
        ("therapeutic", ClinvarImpactAssertionType::Therapeutic),
        ("diagnostic", ClinvarImpactAssertionType::Diagnostic),
        ("prognostic", ClinvarImpactAssertionType::Prognostic),
    ] {
        let constructed = ClinvarClinicalImpact::new(kind.clone(), None)?;
        assert_eq!(constructed.assertion_type(), &kind);
        assert_eq!(constructed.significance(), None);
        let wire = json!({"assertion_type": wire_kind});
        assert_eq!(serde_json::to_value(&constructed)?, wire);
        let _: ClinvarClinicalImpact = round_trip(wire.clone())?;
        let _: AssertionDetail = round_trip(json!({"clinical_impact": wire}))?;
        let with_null: ClinvarClinicalImpact = serde_json::from_value(json!({
            "assertion_type": wire_kind,
            "significance": null
        }))?;
        assert_eq!(with_null, constructed);
    }
    Ok(())
}

#[test]
fn somatic_impact_refuses_mismatched_known_pairs_in_rust_and_json() {
    use ClinvarImpactAssertionType as Kind;
    use ClinvarImpactSignificance as Sig;
    let mismatched = [
        (Kind::Diagnostic, Sig::Resistance),
        (Kind::Prognostic, Sig::SupportsDiagnosis),
        (Kind::Therapeutic, Sig::BetterOutcome),
        (Kind::Therapeutic, Sig::SupportsDiagnosis),
        (Kind::Therapeutic, Sig::ExcludesDiagnosis),
        (Kind::Therapeutic, Sig::PoorOutcome),
        (Kind::Diagnostic, Sig::SensitivityResponse),
        (Kind::Diagnostic, Sig::ReducedSensitivity),
        (Kind::Diagnostic, Sig::BetterOutcome),
        (Kind::Diagnostic, Sig::PoorOutcome),
        (Kind::Prognostic, Sig::SensitivityResponse),
        (Kind::Prognostic, Sig::Resistance),
        (Kind::Prognostic, Sig::ReducedSensitivity),
        (Kind::Prognostic, Sig::ExcludesDiagnosis),
    ];

    for (kind, sig) in mismatched {
        let error = ClinvarClinicalImpact::new(kind.clone(), Some(sig.clone()))
            .expect_err("mismatched known pair must fail in Rust");
        assert_eq!(error, ClinVarValueError::ClinicalImpactMismatch);
        assert_eq!(error.code(), "clinvar.clinical_impact.mismatch");
        assert_eq!(error.to_string(), "clinvar.clinical_impact.mismatch");

        let wire = json!({"assertion_type": kind.as_str(), "significance": sig.as_str()});
        assert!(
            serde_json::from_value::<ClinvarClinicalImpact>(wire.clone()).is_err(),
            "mismatched pair ({}, {}) must fail on ClinvarClinicalImpact",
            kind.as_str(),
            sig.as_str()
        );
        assert!(
            serde_json::from_value::<AssertionDetail>(json!({"clinical_impact": wire})).is_err(),
            "mismatched pair ({}, {}) must fail on AssertionDetail",
            kind.as_str(),
            sig.as_str()
        );
    }
}

#[test]
fn source_labels_are_read_whatever_their_capitals() -> Check {
    // Eight live submissions write `Therapeutic`.
    let kind = ClinvarImpactAssertionType::from_source_label("Therapeutic");
    assert_eq!(kind, ClinvarImpactAssertionType::Therapeutic);
    let read = ClinvarImpactSignificance::from_source_label;
    assert_eq!(
        read("Sensitivity/Response"),
        ClinvarImpactSignificance::SensitivityResponse
    );
    ClinvarClinicalImpact::new(kind.clone(), Some(read("sensitivity/response")))?;
    assert_eq!(
        ClinvarClinicalImpact::new(kind, Some(read("supports diagnosis"))),
        Err(ClinVarValueError::ClinicalImpactMismatch)
    );
    assert_eq!(
        ClinvarImpactAssertionType::from_source_label("Risk Stratification"),
        ClinvarImpactAssertionType::Unknown("Risk Stratification".into())
    );
    // JSON knows only the listed codes.
    let wire: ClinvarImpactAssertionType = round_trip(json!("Therapeutic"))?;
    assert_eq!(
        wire,
        ClinvarImpactAssertionType::Unknown("Therapeutic".into())
    );
    Ok(())
}

#[test]
fn unlisted_somatic_impact_words_round_trip_unchanged() -> Check {
    let unknown_sig = ClinvarImpactSignificance::from_source_label("partial sensitivity");
    assert!(unknown_sig.is_unknown());
    assert_eq!(unknown_sig.as_str(), "partial sensitivity");
    assert_eq!(
        unknown_sig,
        ClinvarImpactSignificance::Unknown(SourceText::from("partial sensitivity"))
    );

    // Wire snake_case codes are not XML source labels (except "resistance", which is identical).
    let wire_as_xml = ClinvarImpactSignificance::from_source_label("sensitivity_response");
    assert!(wire_as_xml.is_unknown());
    assert_eq!(wire_as_xml.as_str(), "sensitivity_response");

    let unknown_kind = ClinvarImpactAssertionType::from("predictive".to_owned());
    assert!(unknown_kind.is_unknown());
    assert_eq!(unknown_kind.as_str(), "predictive");

    let known_with_unknown = ClinvarClinicalImpact::new(
        ClinvarImpactAssertionType::Therapeutic,
        Some(unknown_sig.clone()),
    )?;
    assert_eq!(
        serde_json::to_value(&known_with_unknown)?,
        json!({"assertion_type": "therapeutic", "significance": "partial sensitivity"})
    );

    let unknown_with_unknown = ClinvarClinicalImpact::new(unknown_kind.clone(), Some(unknown_sig))?;
    assert_eq!(
        serde_json::to_value(&unknown_with_unknown)?,
        json!({"assertion_type": "predictive", "significance": "partial sensitivity"})
    );

    let unknown_with_known = ClinvarClinicalImpact::new(
        unknown_kind.clone(),
        Some(ClinvarImpactSignificance::Resistance),
    )?;
    assert_eq!(
        serde_json::to_value(&unknown_with_known)?,
        json!({"assertion_type": "predictive", "significance": "resistance"})
    );

    let unknown_alone = ClinvarClinicalImpact::new(unknown_kind, None)?;
    assert_eq!(
        serde_json::to_value(&unknown_alone)?,
        json!({"assertion_type": "predictive"})
    );

    // Capitalized assertion type observed on live ClinVar SCV XML stays verbatim in Unknown.
    let capitalized_kind = ClinvarImpactAssertionType::from("Therapeutic".to_owned());
    assert!(capitalized_kind.is_unknown());
    let capitalized_pair = ClinvarClinicalImpact::new(
        capitalized_kind,
        Some(ClinvarImpactSignificance::from_source_label(
            "sensitivity/response",
        )),
    )?;
    assert_eq!(
        serde_json::to_value(&capitalized_pair)?,
        json!({"assertion_type": "Therapeutic", "significance": "sensitivity_response"})
    );

    for wire in [
        json!({"assertion_type": "therapeutic", "significance": "partial sensitivity"}),
        json!({"assertion_type": "predictive", "significance": "partial sensitivity"}),
        json!({"assertion_type": "predictive", "significance": "resistance"}),
        json!({"assertion_type": "predictive"}),
        json!({"assertion_type": "Therapeutic", "significance": "sensitivity_response"}),
    ] {
        let _: ClinvarClinicalImpact = round_trip(wire.clone())?;
        let _: AssertionDetail = round_trip(json!({"clinical_impact": wire}))?;
    }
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
fn published_somatic_impact_vocab_and_detail_shapes_match_contract() -> Check {
    let kind_v = jsonschema::validator_for(&published_schema(
        "biodata.clinvar-impact-assertion-type/1",
    )?)?;
    let sig_v =
        jsonschema::validator_for(&published_schema("biodata.clinvar-impact-significance/1")?)?;
    let detail_schema = published_schema("biodata.assertion-detail/4")?;
    let detail_props = detail_schema["properties"]
        .as_object()
        .ok_or("AssertionDetail properties")?;
    assert!(detail_props.contains_key("clinical_impact"));
    assert!(detail_props.contains_key("impact_therapies"));
    assert!(!detail_props.contains_key("impact_assertion_type"));
    assert!(!detail_props.contains_key("impact_clinical_significance"));

    for valid in ["therapeutic", "diagnostic", "prognostic", "predictive"] {
        assert!(kind_v.is_valid(&json!(valid)), "kind accepts {valid}");
    }
    for valid in [
        "sensitivity_response",
        "resistance",
        "reduced_sensitivity",
        "supports_diagnosis",
        "excludes_diagnosis",
        "better_outcome",
        "poor_outcome",
        "partial sensitivity",
    ] {
        assert!(
            sig_v.is_valid(&json!(valid)),
            "significance accepts {valid}"
        );
    }
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn published_somatic_impact_pair_schemas_enforce_known_pairs() -> Check {
    let impact_v =
        jsonschema::validator_for(&published_schema("biodata.clinvar-clinical-impact/1")?)?;
    let detail_v = jsonschema::validator_for(&published_schema("biodata.assertion-detail/4")?)?;
    let assertion_v = jsonschema::validator_for(&published_schema("biodata.variant-assertion/5")?)?;

    for valid_pair in [
        json!({"assertion_type": "therapeutic", "significance": "sensitivity_response"}),
        json!({"assertion_type": "therapeutic", "significance": "resistance"}),
        json!({"assertion_type": "therapeutic", "significance": "reduced_sensitivity"}),
        json!({"assertion_type": "diagnostic", "significance": "supports_diagnosis"}),
        json!({"assertion_type": "diagnostic", "significance": "excludes_diagnosis"}),
        json!({"assertion_type": "prognostic", "significance": "better_outcome"}),
        json!({"assertion_type": "prognostic", "significance": "poor_outcome"}),
        json!({"assertion_type": "therapeutic"}),
        json!({"assertion_type": "therapeutic", "significance": null}),
        json!({"assertion_type": "therapeutic", "significance": "partial sensitivity"}),
        json!({"assertion_type": "predictive", "significance": "partial sensitivity"}),
        json!({"assertion_type": "predictive", "significance": "resistance"}),
        json!({"assertion_type": "Therapeutic", "significance": "sensitivity_response"}),
    ] {
        assert!(impact_v.is_valid(&valid_pair), "accepts {valid_pair}");
        assert!(detail_v.is_valid(&json!({"clinical_impact": valid_pair})));
        assert!(assertion_v.is_valid(&json!({
            "kind": "scv",
            "domain": "somatic_clinical_impact",
            "detail": {"clinical_impact": valid_pair}
        })));
    }

    for invalid_pair in [
        json!({"assertion_type": "diagnostic", "significance": "resistance"}),
        json!({"assertion_type": "prognostic", "significance": "supports_diagnosis"}),
        json!({"assertion_type": "therapeutic", "significance": "better_outcome"}),
        json!({"assertion_type": "therapeutic", "significance": "excludes_diagnosis"}),
        json!({"assertion_type": "diagnostic", "significance": "poor_outcome"}),
        json!({"assertion_type": "prognostic", "significance": "reduced_sensitivity"}),
        json!({}),
    ] {
        assert!(!impact_v.is_valid(&invalid_pair), "refuses {invalid_pair}");
        assert!(!detail_v.is_valid(&json!({"clinical_impact": invalid_pair})));
        assert!(!assertion_v.is_valid(&json!({
            "kind": "scv",
            "domain": "somatic_clinical_impact",
            "detail": {"clinical_impact": invalid_pair}
        })));
    }
    Ok(())
}
