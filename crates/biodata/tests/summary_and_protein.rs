//! ClinVar summaries and UniProt comments. Cases here are synthetic (MIT) except public ClinVar
//! accession VCV004507303 (NCBI public domain).
use biodata::{
    ClassificationType, ClinvarSummaryClassification, ClinvarVariationTitle, ProteinDiseaseComment,
    ProteinIsoform, ProteinIsoformTranscript,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn round_trip<T: DeserializeOwned + Serialize>(wire: Value) -> Result<(), serde_json::Error> {
    let record: T = serde_json::from_value(wire.clone())?;
    assert_eq!(
        serde_json::to_value(record)?,
        wire,
        "keep all source fields"
    );
    Ok(())
}

#[test]
fn title_keeps_each_classification_with_its_own_review() -> Result<(), serde_json::Error> {
    round_trip::<ClinvarVariationTitle>(json!({
        "label":"Example variation",
        "classifications":[
            {"domain":"germline","classification":"First label",
             "review_status":{"label":"Example review"},"evaluated":"2025-04-01"},
            {"domain":"somatic_clinical_impact","classification":"Second label"},
            {"domain":"oncogenicity","classification":"Third label","evaluated":"2024"}
        ]
    }))
}

#[test]
fn unclassified_summary_reads_vcv004507303_and_round_trips() -> Result<(), serde_json::Error> {
    let wire = json!({
        "domain":"unclassified",
        "classification":"evidence_only"
    });
    let summary: ClinvarSummaryClassification = serde_json::from_value(wire.clone())?;
    assert_eq!(summary.domain, ClassificationType::NoClassification);
    assert_eq!(summary.classification.as_str(), "evidence_only");
    assert_eq!(serde_json::to_value(summary)?, wire);

    round_trip::<ClinvarVariationTitle>(json!({
        "label":"VCV004507303",
        "classifications":[wire]
    }))
}

#[test]
fn future_clinvar_domain_summary_round_trips() -> Result<(), serde_json::Error> {
    let wire = json!({
        "domain":"SomaticPredispositionClassification",
        "classification":"predisposing"
    });
    let summary: ClinvarSummaryClassification = serde_json::from_value(wire.clone())?;
    assert!(summary.domain.is_unknown());
    assert_eq!(
        summary.domain,
        ClassificationType::Unknown("SomaticPredispositionClassification".into())
    );
    assert_eq!(summary.classification.as_str(), "predisposing");
    assert_eq!(serde_json::to_value(summary)?, wire);
    Ok(())
}

#[test]
fn empty_summary_classification_is_refused() {
    for domain in [
        "germline",
        "unclassified",
        "SomaticPredispositionClassification",
    ] {
        assert!(
            serde_json::from_value::<ClinvarSummaryClassification>(json!({
                "domain": domain,
                "classification": ""
            }))
            .is_err(),
            "empty classification must be refused for domain {domain}"
        );
    }
}

#[test]
fn known_domain_summaries_stay_unchanged() -> Result<(), serde_json::Error> {
    for domain in ["germline", "somatic_clinical_impact", "oncogenicity"] {
        round_trip::<ClinvarSummaryClassification>(json!({
            "domain": domain,
            "classification": "Pathogenic"
        }))?;
    }
    Ok(())
}

#[test]
fn isoform_keeps_transcript_versions_and_optional_protein_ids() -> Result<(), serde_json::Error> {
    round_trip::<ProteinIsoform>(json!({
        "ids":["P12345-2"],"direct_sequence":"not_checked",
        "transcripts":[
            {"database":"RefSeq","transcript":"NM_123456.7","protein_id":"NP_123456.2"},
            {"database":"Ensembl","transcript":"ENST00000123456.11"}
        ]
    }))
}

#[cfg(feature = "schema")]
#[test]
fn disease_schema_accepts_a_note_without_a_named_disease() -> Result<(), serde_json::Error> {
    let (_, document) = biodata::schema::published()
        .iter()
        .find(|(id, _)| *id == "biodata.protein-disease-comment/1")
        .expect("publish the UniProt disease comment schema");
    let schema: Value = serde_json::from_str(document)?;
    assert!(
        jsonschema::is_valid(&schema, &json!({"notes":[{"text":"Example note"}]})),
        "a note can stand alone"
    );
    Ok(())
}

#[test]
fn classifications_and_transcripts_can_be_omitted() -> Result<(), serde_json::Error> {
    let title: ClinvarVariationTitle = serde_json::from_value(json!({"classifications":[]}))?;
    assert_eq!(serde_json::to_value(title)?, json!({}));
    round_trip::<ClinvarVariationTitle>(json!({
        "classifications":[{"domain":"germline","classification":"Only label"}]
    }))?;
    round_trip::<ProteinIsoform>(json!({"direct_sequence":"not_available"}))
}

#[test]
fn disease_comments_keep_separate_evidence_for_each_note() -> Result<(), serde_json::Error> {
    round_trip::<ProteinDiseaseComment>(json!({
        "molecule":"Isoform A",
        "disease":{
            "name":"Example condition", "id":"DI-00001", "acronym":"EC",
            "description":"Example description", "xref":{"namespace":"MIM","id":"123456"},
            "evidence":[{"code":"ECO:0000001"}]
        },
        "notes":[
            {"text":"First note","evidence":[{"code":"ECO:0000002","source":"PubMed","id":"123"}]},
            {"text":"Second note","evidence":[{"code":"ECO:0000003"}]}
        ]
    }))?;
    round_trip::<ProteinDiseaseComment>(json!({"disease":{"name":"Example"}}))?;
    round_trip::<ProteinDiseaseComment>(json!({"notes":[{"text":"Standalone note"}]}))
}

#[test]
fn constructors_refuse_missing_content_and_transcript_versions()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        ProteinDiseaseComment::new(None, Box::default(), None)
            .unwrap_err()
            .code(),
        "protein.disease.empty"
    );
    let transcript = "NM_123456".parse()?;
    let database = "RefSeq".parse()?;
    assert_eq!(
        ProteinIsoformTranscript::new(database, transcript, None)
            .unwrap_err()
            .code(),
        "protein.transcript.version_required"
    );
    Ok(())
}

#[cfg(feature = "schema")]
fn refuses<T: DeserializeOwned + schemars::JsonSchema>(
    cases: &[Value],
) -> Result<(), Box<dyn std::error::Error>> {
    let schema = schemars::schema_for!(T).to_value();
    let validator = jsonschema::validator_for(&schema)?;
    for value in cases {
        assert!(
            serde_json::from_value::<T>(value.clone()).is_err(),
            "reader accepted {value}"
        );
        assert!(!validator.is_valid(value), "schema accepted {value}");
    }
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn summary_schemas_accept_unclassified_and_future_domains() -> Result<(), Box<dyn std::error::Error>>
{
    for (id, wire) in [
        (
            "biodata.clinvar-summary-classification/2",
            json!({"domain":"unclassified","classification":"evidence_only"}),
        ),
        (
            "biodata.clinvar-summary-classification/2",
            json!({"domain":"SomaticPredispositionClassification","classification":"predisposing"}),
        ),
        (
            "biodata.clinvar-variation-title/2",
            json!({
                "label":"VCV004507303",
                "classifications":[{"domain":"unclassified","classification":"evidence_only"}]
            }),
        ),
    ] {
        let (_, document) = biodata::schema::published()
            .iter()
            .find(|(published_id, _)| *published_id == id)
            .ok_or_else(|| format!("{id} must be published"))?;
        let schema: Value = serde_json::from_str(document)?;
        assert!(
            jsonschema::is_valid(&schema, &wire),
            "{id} must accept {wire}"
        );
    }
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn readers_and_schemas_refuse_incomplete_rows() -> Result<(), Box<dyn std::error::Error>> {
    refuses::<biodata::ClinvarSummaryClassification>(&[
        json!({}),
        json!({"domain":"germline"}),
        json!({"classification":"Example"}),
        json!({"domain":"germline","classification":""}),
        json!({"domain":"unclassified","classification":""}),
    ])?;
    refuses::<ProteinIsoformTranscript>(&[
        json!({}),
        json!({"database":"RefSeq"}),
        json!({"transcript":"NM_123456.1"}),
        json!({"database":"RefSeq","transcript":"NP_123456.1"}),
        json!({"database":"RefSeq","transcript":"NM_123456"}),
    ])?;
    refuses::<ProteinDiseaseComment>(&[
        json!({}),
        json!({"molecule":"Isoform A"}),
        json!({"disease":null,"notes":[]}),
        json!({"disease":{}}),
        json!({"notes":[{}]}),
        json!({"notes":[{"text":""}]}),
        json!({"notes":[{"text":"Example","evidence":[{}]}]}),
    ])
}
