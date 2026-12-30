//! CIViC profile and claim records and curated knowledge-base records keep every stated field
//! through a JSON round trip, and keep a value the publisher adds later.
//! Every value here is synthetic; none comes from a publisher's data.
use biodata::{
    CivicDirection, CivicFeatureType, CivicKind, CivicSignificance, CivicStatus,
    CivicTherapyInteractionType,
};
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

fn record(id: &str) -> Value {
    json!({"namespace":"unknown","id":id,"url":format!("https://example.org/records/{id}")})
}

fn attribution() -> Value {
    json!({"source":"synthetic source"})
}

fn member() -> Value {
    json!({"record":record("2"),"label":"SYNTH1 A1T","feature":"SYNTH1","feature_record":"synthetic-feature:1",
        "feature_type":"gene","ncit_id":"C0001","iscn_name":"synthetic region",
        "hgvs_descriptions":["NM_000001.1:c.1G>A","NP_000001.1:p.Ala1Thr"],
        "subject":{"level":"protein","gene":{"label":"SYNTH1"},"label":"p.A1T"},"reference_build":"GRCh38"})
}

fn statement() -> Value {
    json!({"subject":{"level":"gene","label":"SYNTH1"},"proposition":"therapeutic_response",
        "classification":{"label":"SENSITIVITYRESPONSE"},"attribution":attribution()})
}

fn implication() -> Value {
    json!({"level":{"label":"SYNTHETIC_LEVEL"},
        "tumor_type":{"id":"synthetic:1","label":"synthetic tumor"},
        "drugs":[{"id":"synthetic:2","label":"synthetic drug"},{"label":"another synthetic drug"}],
        "alterations":["A1T","Synthetic group"],"statement_unmapped":true,"citations":["1","2"],
        "abstracts":[{"text":" synthetic abstract ","link":"https://example.org/abstract/1"}],
        "description":"synthetic description ","excluded_tumor_types":[{"label":"synthetic excluded tumor"}],
        "approved_indications":["synthetic indication"],"fda_level":{"label":"SYNTHETIC_FDA_LEVEL"}})
}

round_trips! {
    publisher_record: biodata::PublisherRecord => record("1");
    civic_profile: biodata::CivicProfile => json!({"record":record("1"),"label":"SYNTH1 A1T AND SYNTH2 B2C",
        "raw_name":"#VID2 AND #VID3","subject":{"level":"protein","gene":{"label":"SYNTH1"},"label":"p.A1T"},"compound":true,
        "members":[member(),{"record":record("3")}]});
    civic_profile_name: biodata::CivicProfileName => json!({"id":"1","label":"SYNTH1 A1T","compound":false});
    civic_member: biodata::CivicMember => member();
    civic_statement: biodata::CivicStatement => json!({"statement":{"subject":{"level":"gene","label":"SYNTH1"},
        "proposition":"therapeutic_response","classification":{"label":"SENSITIVITYRESPONSE"},
        "attribution":attribution()},
        "record":record("4"),"kind":"PREDICTIVE","status":"ACCEPTED","direction":"SUPPORTS",
        "significance":"SENSITIVITYRESPONSE","amp_level":"NA","therapy_interaction_type":"COMBINATION"});
    civic_unmapped_statement: biodata::CivicStatement => json!({"statement_unmapped":true,
        "native":{"classification":{"label":"NA"},"strength":{"label":"B"},
            "condition":{"id":"DOID:1","label":"synthetic disease"},
            "therapies":[{"id":{"namespace":"CIViC","id":5},"label":"synthetic therapy"},{"label":"synthetic therapy two"}],
            "allele_origin":{"label":"SOMATIC"},"citations":["1"],"attribution":attribution()},
        "record":record("5"),"kind":"FUNCTIONAL","status":"SUBMITTED","direction":"NA","significance":"NA"});
    civic_native_claim: biodata::CivicNativeClaim => json!({"condition":{"label":"synthetic disease"},
        "attribution":attribution()});
    civic_therapy: biodata::CivicTherapy => json!({"id":{"namespace":"CIViC","id":5},"label":"synthetic therapy"});
    curated_variant: biodata::CuratedVariant => json!({"hugo_symbol":"SYNTH1","alteration":"A1T",
        "data_version":"v0.0","last_update":"01/01/2026","variant_exist":true,"gene_exist":true,"vus":false,
        "hotspot":false,"allele_exist":true});
    curated_implication: biodata::CuratedImplication => implication();
    curated_implication_with_statement: biodata::CuratedImplication => json!({"statement":statement(),
        "statement_unmapped":false});
    text_citation: biodata::TextCitation => json!({"text":"synthetic abstract","link":"https://example.org/abstract/1"});
    drug_concept: biodata::DrugConcept => json!({"id":"synthetic:2","label":"synthetic drug"});
}

#[test]
fn an_implication_without_the_flag_has_no_common_statement() -> Result<(), serde_json::Error> {
    let implication: biodata::CuratedImplication = serde_json::from_value(json!({}))?;
    assert!(
        implication.statement_unmapped,
        "an implication says it has no common statement unless it states otherwise"
    );
    Ok(())
}

#[test]
fn a_civic_value_added_later_is_kept_as_published() -> Result<(), serde_json::Error> {
    let status: CivicStatus = serde_json::from_value(json!("SYNTHETIC_STATUS"))?;
    assert!(status.is_unknown(), "an unlisted status is marked unknown");
    assert_eq!(serde_json::to_value(&status)?, json!("SYNTHETIC_STATUS"));
    let claim: biodata::CivicStatement = serde_json::from_value(json!({"record":record("6"),
        "kind":"SYNTHETIC_KIND","direction":"SYNTHETIC_DIRECTION","significance":"SYNTHETIC_SIGNIFICANCE",
        "status":"SYNTHETIC_STATUS","therapy_interaction_type":"SYNTHETIC_INTERACTION"}))?;
    assert!(
        claim.kind.as_ref().is_some_and(CivicKind::is_unknown),
        "an unlisted kind keeps the claim"
    );
    assert!(
        claim
            .direction
            .as_ref()
            .is_some_and(CivicDirection::is_unknown),
        "an unlisted direction keeps the claim"
    );
    assert_eq!(
        claim.significance.as_ref().map(CivicSignificance::as_str),
        Some("SYNTHETIC_SIGNIFICANCE")
    );
    assert!(
        claim
            .therapy_interaction_type
            .as_ref()
            .is_some_and(CivicTherapyInteractionType::is_unknown),
        "an unlisted therapy interaction type keeps the claim"
    );
    let feature = CivicFeatureType::from_graphql("SYNTHETIC_FEATURE");
    assert!(
        feature.is_unknown(),
        "an unlisted feature type is marked unknown"
    );
    assert_eq!(serde_json::to_value(&feature)?, json!("SYNTHETIC_FEATURE"));
    assert_eq!(
        CivicFeatureType::from_graphql("FUSION"),
        CivicFeatureType::Fusion
    );
    Ok(())
}

#[test]
fn each_civic_claim_type_reads_only_its_own_vocabulary() {
    assert!(
        CivicDirection::from_assertion("NA".into()).is_unknown(),
        "assertions have no NA direction"
    );
    assert_eq!(
        CivicDirection::from_assertion("SUPPORTS".into()),
        CivicDirection::Supports
    );
    assert!(
        CivicKind::from_assertion("FUNCTIONAL".into()).is_unknown(),
        "assertions have no functional type"
    );
    assert_eq!(
        CivicKind::from_assertion("PREDICTIVE".into()),
        CivicKind::Predictive
    );
    assert!(
        CivicSignificance::from_evidence("ONCOGENIC".into()).is_unknown(),
        "evidence has no oncogenic significance"
    );
    assert!(
        CivicSignificance::from_assertion("GAIN_OF_FUNCTION".into()).is_unknown(),
        "assertions have no functional significance"
    );
    assert_eq!(
        CivicSignificance::from_assertion("ONCOGENIC".into()),
        CivicSignificance::Oncogenic
    );
}
