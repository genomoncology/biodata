//! ClinVar and ClinGen assertion records keep every stated field through a JSON round trip.
//! Every value here is synthetic; none comes from a publisher's data.
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn round_trip<T: DeserializeOwned + Serialize>(wire: Value) -> Result<(), serde_json::Error> {
    let value: T = serde_json::from_value(wire.clone())?;
    assert_eq!(
        serde_json::to_value(value)?,
        wire,
        "every stated field returns"
    );
    Ok(())
}

macro_rules! round_trips {
    ($($name:ident: $ty:ty => $wire:expr;)*) => {$(
        #[test]
        fn $name() -> Result<(), serde_json::Error> {
            round_trip::<$ty>($wire)
        }
    )*};
}

fn attribution() -> Value {
    json!({"source":"ClinVar","record":"SCV000000001","version":"1","submitter":"synthetic lab",
        "evaluated":"2026-01-01"})
}

fn condition() -> Value {
    json!({"database":"MONDO","accession":"MONDO:0000001","id":"MONDO:0000001","label":"synthetic disease"})
}

// A database no namespace knows keeps its name and accession, with no identifier invented.
fn unknown_condition() -> Value {
    json!({"database":"Synthetic Registry","accession":"SR-0001"})
}

fn assessment() -> Value {
    json!({"criterion":"PM2","criterion_id":"SYN:1","criterion_iri":"https://example.org/criterion/1",
        "default_strength":"moderate","default_strength_id":"SYN:2",
        "default_strength_iri":"https://example.org/strength/2","outcome":"Met",
        "outcome_id":"SYN:3","outcome_iri":"https://example.org/outcome/3"})
}

fn document() -> Value {
    json!({"uuid":"00000000-0000-4000-8000-000000000001","native_id":"SYN-INTERPRETATION-1",
        "document_type":"VariantPathogenicityInterpretation","outcome_id":"SYN:4",
        "outcome_iri":"https://example.org/outcome/4","assessments":[assessment()]})
}

fn detail() -> Value {
    json!({"impact_assertion_type":"synthetic impact type","impact_clinical_significance":"Tier II",
        "impact_therapies":"synthetic drug A; synthetic drug B","comments":["synthetic comment"],
        "methods":["clinical testing"],"conditions":[condition(), {"id":"MONDO:0000002"}],
        "conditions_missing":true,
        "condition_relationships":[{"relationship_type":"synthetic relation",
            "source_conditions":[condition()],"related_conditions":[unknown_condition()]}],
        "observations":[{"origin":"germline"},{"origin":"somatic"}],
        "references":[{"role":"classification_support","system":"pubmed","id":"1"},
            {"role":"method","method":"clinical testing","system":"pubmed","id":"2"}],
        "summary":"synthetic summary",
        "unmet_criteria":["BA1"],"met_criteria":["PM2"],"gene_context":{"label":"SYNTH1"},
        "published":"2026-01","approved":"2026","document":document(),"versions":["1","2"]})
}

fn statement() -> Value {
    json!({"subject":{"level":"gene","label":"SYNTH1"},"proposition":"pathogenicity",
        "classification":{"label":"Pathogenic"},"attribution":attribution()})
}

round_trips! {
    variant_assertion: biodata::VariantAssertion => json!({"kind":"scv","domain":"germline",
        "record":"SCV000000001","submitter":"synthetic lab","statement":statement(),"detail":detail()});
    unmapped_variant_assertion: biodata::VariantAssertion => json!({"kind":"rcv",
        "domain":"somatic_clinical_impact","record":"RCV000000001","statement_unmapped":true,
        "unmapped":{"classification":"synthetic new category","attribution":attribution(),
            "review_status":"synthetic new review status","conditions":[unknown_condition()]}});
    unclassified_variant_assertion: biodata::VariantAssertion => json!({"kind":"vcv","domain":"unclassified"});
    erepo_variant_assertion: biodata::VariantAssertion => json!({"kind":"erepo","domain":"germline",
        "detail":{"document":document()}});
    unmapped_assertion: biodata::UnmappedAssertion => json!({"attribution":attribution(),
        "conditions":[condition()]});
    assertion_detail: biodata::AssertionDetail => detail();
    assertion_condition: biodata::AssertionCondition => condition();
    assertion_condition_unknown_database: biodata::AssertionCondition => unknown_condition();
    assertion_condition_relationship: biodata::AssertionConditionRelationship =>
        json!({"relationship_type":"synthetic relation","related_conditions":[condition()]});
    assertion_document: biodata::AssertionDocument => document();
    assertion_assessment: biodata::AssertionAssessment => assessment();
    clinvar_included: biodata::ClinvarIncluded => json!({"record":"VCV000000001","version":"2",
        "included_in":["VCV000000002","VCV000000003"]});
}

#[test]
fn record_scope_and_domain_keep_their_spellings() -> Result<(), serde_json::Error> {
    for kind in ["vcv", "rcv", "scv", "erepo"] {
        round_trip::<biodata::AssertionKind>(json!(kind))?;
    }
    for domain in [
        "germline",
        "somatic_clinical_impact",
        "oncogenicity",
        "unclassified",
    ] {
        round_trip::<biodata::ClassificationType>(json!(domain))?;
    }
    Ok(())
}

#[test]
fn a_classification_type_clinvar_adds_later_keeps_its_element_name() -> Result<(), serde_json::Error>
{
    // Synthetic: ClinVar has no such element today.
    let element = "SomaticPredispositionClassification";
    let domain: biodata::ClassificationType = serde_json::from_value(json!(element))?;
    assert!(
        domain.is_unknown(),
        "an unlisted type is not read as a known one"
    );
    assert_eq!(domain.as_str(), element);
    assert!(
        biodata::ClinvarClassificationCode::try_from(domain).is_err(),
        "an unlisted type has no shared classification code"
    );
    let row = json!({"kind":"scv","domain":element,"statement_unmapped":true,
        "unmapped":{"classification":"Predisposing",
            "attribution":{"source":"ClinVar","record":"SCV000000001"}}});
    round_trip::<biodata::VariantAssertion>(row)?;
    Ok(())
}

#[test]
fn the_shared_classification_code_and_the_type_use_one_spelling() {
    for code in [
        biodata::ClinvarClassificationCode::GERMLINE,
        biodata::ClinvarClassificationCode::SOMATIC_CLINICAL_IMPACT,
        biodata::ClinvarClassificationCode::ONCOGENICITY,
    ] {
        let domain = code.classification_type();
        assert!(!domain.is_unknown());
        assert_eq!(domain.as_str(), code.code());
        assert_eq!(
            biodata::ClinvarClassificationCode::try_from(domain),
            Ok(code)
        );
    }
    assert!(
        biodata::ClinvarClassificationCode::try_from(biodata::ClassificationType::NoClassification)
            .is_err()
    );
}

#[test]
fn attribution_comes_from_the_statement_or_the_unmapped_conclusion() -> Result<(), serde_json::Error>
{
    let mapped: biodata::VariantAssertion =
        serde_json::from_value(json!({"kind":"scv","domain":"germline","statement":statement()}))?;
    let unmapped: biodata::VariantAssertion = serde_json::from_value(json!({"kind":"rcv",
        "domain":"germline","statement_unmapped":true,
        "unmapped":{"attribution":{"source":"ClinVar","record":"RCV000000001"}}}))?;
    let bare: biodata::VariantAssertion =
        serde_json::from_value(json!({"kind":"vcv","domain":"unclassified"}))?;
    let record = |row: &biodata::VariantAssertion| {
        row.attribution()
            .and_then(|attribution| attribution.record.as_ref())
            .map(|record| record.as_str().to_owned())
    };
    assert_eq!(record(&mapped).as_deref(), Some("SCV000000001"));
    assert_eq!(record(&unmapped).as_deref(), Some("RCV000000001"));
    assert_eq!(
        record(&bare),
        None,
        "a row with no conclusion has no attribution"
    );
    Ok(())
}

#[test]
fn a_condition_is_a_concept_only_when_labelled() -> Result<(), serde_json::Error> {
    let labelled: biodata::AssertionCondition = serde_json::from_value(condition())?;
    let concept = labelled.concept().map(serde_json::to_value).transpose()?;
    assert_eq!(
        concept,
        Some(json!({"id":"MONDO:0000001","label":"synthetic disease"}))
    );
    let id_only: biodata::AssertionCondition =
        serde_json::from_value(json!({"id":"MONDO:0000002"}))?;
    assert!(
        id_only.concept().is_none(),
        "an identifier alone is not a concept"
    );
    Ok(())
}
