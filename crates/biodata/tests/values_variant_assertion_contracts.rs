//! ClinVar and ClinGen assertion records keep every stated field through a JSON round trip.
//! Values here are synthetic except the ClinGen Evidence Repository CA199322 retraction case (CC0).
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
    json!({"clinical_impact":{"assertion_type":"therapeutic","significance":"sensitivity_response"},
        "impact_therapies":"synthetic drug A; synthetic drug B","comments":["synthetic comment"],
        "methods":["clinical testing"],"conditions":[condition(), {"id":"MONDO:0000002"}],
        "conditions_missing":true,
        "condition_relationships":[{"relationship_type":"synthetic relation",
            "source_conditions":[condition()],"related_conditions":[unknown_condition()]}],
        "observations":[{"origin":{"label":"germline","codings":[{"system":"clinvar_allele_origin","code":"germline"}]}},{"origin":{"label":"somatic","codings":[{"system":"clinvar_allele_origin","code":"somatic"}]}}],
        "references":[{"role":"classification_support","system":"pubmed","id":"1"},
            {"role":"method","method":"clinical testing","system":"pubmed","id":"2"}],
        "summary":"synthetic summary",
        "unmet_criteria":[{"rule":{"label":"BA1","codings":[{"system":"acmg_amp_2015_criterion","code":"BA1"}]}}],
        "met_criteria":[{"rule":{"label":"PM2","codings":[{"system":"acmg_amp_2015_criterion","code":"PM2"}]},"strength":"supporting"}],"gene_context":{"label":"SYNTH1"},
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
            "review_status":{"label":"synthetic new review status"},"conditions":[unknown_condition()]}});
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
        biodata::ClinvarClassificationCode::UNCLASSIFIED,
    ] {
        let domain = code.classification_type();
        assert!(!domain.is_unknown());
        assert_eq!(domain.as_str(), code.code());
        assert_eq!(
            biodata::ClinvarClassificationCode::try_from(domain),
            Ok(code)
        );
    }
    assert_eq!(
        biodata::ClinvarClassificationCode::try_from(biodata::ClassificationType::NoClassification),
        Ok(biodata::ClinvarClassificationCode::UNCLASSIFIED)
    );
}

#[test]
fn unclassified_clinvar_classification_code_is_accepted_and_unknown_is_refused()
-> Result<(), Box<dyn std::error::Error>> {
    let coding =
        biodata::FrameworkCode::from_system_code("clinvar_classification_type", "unclassified")?;
    assert_eq!(coding.system(), "clinvar_classification_type");
    assert_eq!(coding.code(), "unclassified");
    assert_eq!(
        coding,
        biodata::FrameworkCode::ClinvarClassificationType(
            biodata::ClinvarClassificationCode::UNCLASSIFIED
        )
    );
    round_trip::<biodata::FrameworkCode>(json!({
        "system": "clinvar_classification_type",
        "code": "unclassified"
    }))?;

    let code = biodata::ClinvarClassificationCode::try_from(
        biodata::ClassificationType::NoClassification,
    )?;
    assert_eq!(code, biodata::ClinvarClassificationCode::UNCLASSIFIED);
    assert_eq!(code.code(), "unclassified");
    assert_eq!(
        code.classification_type(),
        biodata::ClassificationType::NoClassification
    );

    let future =
        biodata::ClassificationType::from("SomaticPredispositionClassification".to_owned());
    assert!(
        biodata::ClinvarClassificationCode::try_from(future).is_err(),
        "an unlisted domain has no shared classification code"
    );
    assert!(
        biodata::FrameworkCode::from_system_code(
            "clinvar_classification_type",
            "SomaticPredispositionClassification"
        )
        .is_err(),
        "an unlisted domain code is refused"
    );

    let uncoded = biodata::Term::new("SomaticPredispositionClassification".parse()?);
    assert!(
        uncoded.codings.is_empty(),
        "an unknown domain leaves Term.codings empty"
    );
    let mut coded = biodata::Term::new("no classification".parse()?);
    coded.codings = Box::new([coding]);
    let coded_wire = json!({
        "label": "no classification",
        "codings": [{"system": "clinvar_classification_type", "code": "unclassified"}]
    });
    assert_eq!(serde_json::to_value(&coded)?, coded_wire);
    round_trip::<biodata::Term>(coded_wire)?;
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn clinvar_classification_code_schema_accepts_unclassified_and_refuses_unknown()
-> Result<(), Box<dyn std::error::Error>> {
    let (_, document) = biodata::schema::published()
        .iter()
        .find(|(id, _)| *id == "biodata.clinvar-classification-code/1")
        .ok_or("biodata.clinvar-classification-code/1 must be published")?;
    let schema: Value = serde_json::from_str(document)?;
    let validator = jsonschema::validator_for(&schema)?;
    for valid in [
        "germline",
        "somatic_clinical_impact",
        "oncogenicity",
        "unclassified",
    ] {
        assert!(validator.is_valid(&json!(valid)), "schema accepts {valid}");
    }
    assert!(
        !validator.is_valid(&json!("SomaticPredispositionClassification")),
        "closed code schema refuses unlisted domain"
    );
    Ok(())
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

// ClinGen Evidence Repository (CC0) retracted curation CA199322 (MECP2).
#[test]
fn retracted_erepo_assertion_round_trips_with_retracted_true() -> Result<(), serde_json::Error> {
    let wire = json!({
        "kind": "erepo",
        "domain": "germline",
        "record": "88dbea59-2fc0-49e6-9200-9a675d39f17a",
        "retracted": true,
        "statement": {
            "subject": {
                "level": "allele",
                "id": "CA199322",
                "hgvs": "NM_001110792.2:c.1250C>T"
            },
            "proposition": "pathogenicity",
            "classification": { "label": "Benign" },
            "condition": { "id": "MONDO:0010726", "label": "Rett syndrome" },
            "gene_context": { "label": "MECP2" },
            "attribution": {
                "source": "ClinGen Evidence Repository",
                "record": "88dbea59-2fc0-49e6-9200-9a675d39f17a"
            }
        }
    });
    let value: biodata::VariantAssertion = serde_json::from_value(wire.clone())?;
    assert_eq!(value.retracted, Some(true));
    let output = serde_json::to_value(&value)?;
    assert_eq!(output.get("retracted"), Some(&json!(true)));
    assert_eq!(output, wire);
    let reread: biodata::VariantAssertion = serde_json::from_value(output)?;
    assert_eq!(reread, value);

    let unmapped_retracted = json!({
        "kind": "erepo",
        "domain": "germline",
        "retracted": true,
        "statement_unmapped": true,
        "unmapped": {
            "classification": "Benign",
            "attribution": {
                "source": "ClinGen Evidence Repository",
                "record": "88dbea59-2fc0-49e6-9200-9a675d39f17a"
            }
        }
    });
    let unmapped: biodata::VariantAssertion = serde_json::from_value(unmapped_retracted.clone())?;
    assert_eq!(unmapped.retracted, Some(true));
    assert_eq!(serde_json::to_value(&unmapped)?, unmapped_retracted);
    Ok(())
}

#[test]
fn explicit_retracted_false_differs_from_absent() -> Result<(), serde_json::Error> {
    let explicit_false_wire = json!({
        "kind": "erepo",
        "domain": "germline",
        "retracted": false
    });
    let absent_wire = json!({
        "kind": "erepo",
        "domain": "germline"
    });
    let explicit_false: biodata::VariantAssertion =
        serde_json::from_value(explicit_false_wire.clone())?;
    let absent: biodata::VariantAssertion = serde_json::from_value(absent_wire.clone())?;
    assert_eq!(explicit_false.retracted, Some(false));
    assert_eq!(absent.retracted, None);
    assert_ne!(
        explicit_false, absent,
        "explicit retracted: false must differ from absent retracted"
    );
    let false_out = serde_json::to_value(&explicit_false)?;
    assert_eq!(false_out, explicit_false_wire);
    assert_eq!(false_out.get("retracted"), Some(&json!(false)));
    let absent_out = serde_json::to_value(&absent)?;
    assert_eq!(absent_out, absent_wire);
    assert_eq!(absent_out.get("retracted"), None);

    let null_retracted: biodata::VariantAssertion = serde_json::from_value(json!({
        "kind": "erepo",
        "domain": "germline",
        "retracted": null
    }))?;
    assert_eq!(null_retracted.retracted, None);
    assert_eq!(null_retracted, absent);
    assert_eq!(serde_json::to_value(&null_retracted)?, absent_wire);

    let mut constructed = biodata::VariantAssertion::new(
        biodata::AssertionKind::Erepo,
        biodata::ClassificationType::Germline,
    );
    assert_eq!(constructed.retracted, None);
    constructed.retracted = Some(false);
    assert_eq!(serde_json::to_value(&constructed)?, explicit_false_wire);
    constructed.retracted = Some(true);
    assert_eq!(
        serde_json::to_value(&constructed)?.get("retracted"),
        Some(&json!(true))
    );

    for bad in [json!("true"), json!("false"), json!(1), json!(0)] {
        assert!(
            serde_json::from_value::<biodata::VariantAssertion>(json!({
                "kind": "erepo",
                "domain": "germline",
                "retracted": bad
            }))
            .is_err(),
            "non-boolean retracted value must be refused: {bad}"
        );
    }
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn variant_assertion_schema_is_version_5_and_retires_version_4()
-> Result<(), Box<dyn std::error::Error>> {
    let published = biodata::schema::published();
    let (_, document) = published
        .iter()
        .find(|(id, _)| *id == "biodata.variant-assertion/5")
        .ok_or("biodata.variant-assertion/5 must be published")?;
    assert!(
        !published
            .iter()
            .any(|(id, _)| *id == "biodata.variant-assertion/4"),
        "biodata.variant-assertion/4 must be retired"
    );
    let schema: Value = serde_json::from_str(document)?;
    let validator = jsonschema::validator_for(&schema)?;
    for valid in [
        json!({"kind":"erepo","domain":"germline","retracted":true}),
        json!({"kind":"erepo","domain":"germline","retracted":false}),
        json!({"kind":"erepo","domain":"germline","retracted":null}),
        json!({"kind":"erepo","domain":"germline"}),
    ] {
        assert!(validator.is_valid(&valid), "schema accepts {valid}");
    }
    for invalid in [
        json!({"kind":"erepo","domain":"germline","retracted":"true"}),
        json!({"kind":"erepo","domain":"germline","retracted":1}),
    ] {
        assert!(!validator.is_valid(&invalid), "schema refuses {invalid}");
    }
    Ok(())
}

#[test]
fn existing_variant_assertions_without_retracted_stay_unchanged() -> Result<(), serde_json::Error> {
    for wire in [
        json!({"kind":"scv","domain":"germline","record":"SCV000000001","submitter":"synthetic lab","statement":statement(),"detail":detail()}),
        json!({"kind":"rcv","domain":"somatic_clinical_impact","record":"RCV000000001","statement_unmapped":true,"unmapped":{"classification":"synthetic new category","attribution":attribution(),"review_status":{"label":"synthetic new review status"},"conditions":[unknown_condition()]}}),
        json!({"kind":"vcv","domain":"unclassified"}),
        json!({"kind":"erepo","domain":"germline","detail":{"document":document()}}),
    ] {
        let value: biodata::VariantAssertion = serde_json::from_value(wire.clone())?;
        assert_eq!(value.retracted, None, "absent retracted reads as None");
        let output = serde_json::to_value(&value)?;
        assert_eq!(
            output, wire,
            "existing VariantAssertion JSON stays identical"
        );
        assert_eq!(output.get("retracted"), None, "retracted stays omitted");
    }
    Ok(())
}
