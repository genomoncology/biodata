//! Drug identity, card, indication, market and label version records keep every stated field
//! through a JSON round trip. Every value here is synthetic; none comes from a publisher's data.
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

fn identity() -> Value {
    json!({"id":"SYNTH-0001","namespace":"openfda-label","name":"SYNTHETIC BRAND",
        "identity_level":"spl_set","type":"HUMAN PRESCRIPTION DRUG","version":"3",
        "effective_date":"2026-01-02","application_numbers":["NDA000001","ANDA000002"],
        "route":["ORAL","TOPICAL"],"url":"https://example.org/label/SYNTH-0001"})
}

fn attribution() -> Value {
    json!({"source":"synthetic source","record":"SYNTH-0001"})
}

round_trips! {
    drug_identity: biodata::DrugIdentity => identity();
    drug_record_details: biodata::DrugRecordDetails => json!({"alternate_names":["SYN-001"],
        "official_names":["SYNTHAMIDE"],"version":"7","updated":"2026-02"});
    drug_indication: biodata::DrugIndication => json!({"indication":"synthetic condition in adults",
        "disease_references":[{"namespace":"synthetic","id":"SYN:1","label":"synthetic condition"}],
        "stage":{"field":"max_phase_for_ind","value":"4"},
        "references":[{"ref_type":"synthetic","ref_id":"1","ref_url":"https://example.org/ref/1"}],
        "population":"adults","combination":[identity()]});
    drug_indication_claim: biodata::DrugIndicationClaim => json!({"drug":identity(),
        "indication":"synthetic condition","population":"adults","attribution":attribution()});
    drug_market_authorization: biodata::DrugMarketAuthorization => json!({"record":"NDA000001",
        "name":"SYNTHETIC BRAND","holder":"Synthetic Sponsor","status":["Prescription","Discontinued"],
        "first_approval":{"role":"submission_status_date","date":"2001-03-04"},
        "url":"https://example.org/application/NDA000001"});
    authorization_date_role: biodata::AuthorizationDateRole => json!({"role":"marketing_authorisation_date",
        "label":"Marketing authorisation date","procedure":"SYN/H/C/000001"});
    drug_label_version: biodata::DrugLabelVersion => json!({"approved":"2019-05-06","submission":"SUPPL 4",
        "label":"https://example.org/label/SUPPL-4.pdf","letter":"https://example.org/letter/SUPPL-4.pdf"});
    pgx_drug_identity: biodata::PgxDrugIdentity => json!({"name":"synthamide","clinpgxid":"PA100001"});
}

// A market record that states nothing but its number still round-trips, and a role the
// regulator gives no caption keeps only its role.
round_trips! {
    drug_market_authorization_sparse: biodata::DrugMarketAuthorization => json!({"record":"SYN-0002"});
    authorization_date_role_bare: biodata::AuthorizationDateRole => json!({"role":"unlisted_role"});
}

// Ticket 0049: the kind of a record's other names, a label's own headings and outline, a
// published interaction level and ClinVar's own variation title keep their published wording.
round_trips! {
    drug_record_details_name_kinds: biodata::DrugRecordDetails => json!({"alternate_names":["SYNTHAMINE"],
        "official_names":["SYNTHAMIDE"],"brand_names":["SYNTHABRAND"],"code_names":["SYN-001"]});
    drug_label_heading: biodata::DrugLabelHeading => json!({"heading":"6.2 Synthetic Postmarketing Experience"});
    drug_label_outline: biodata::DrugLabelOutline => json!({"recent_major_changes":["Synthetic Warnings (5.1) 01/2026"],
        "sections":["1 SYNTHETIC USAGE","5 SYNTHETIC WARNINGS"]});
    drug_label_outline_empty: biodata::DrugLabelOutline => json!({});
    drug_interaction_level: biodata::DrugInteractionLevel => json!({"level":"Synthetic level"});
    drug_interaction_level_absent: biodata::DrugInteractionLevel => json!({});
    drug_label_passage: biodata::DrugLabelPassage => json!({"heading":"6.2 Synthetic Postmarketing Experience"});
    drug_label_passage_unnamed: biodata::DrugLabelPassage => json!({});
    clinvar_variation_title: biodata::ClinvarVariationTitle => json!({"label":"GRCh38/hg38 1p36.33(chr1:1-2)x1"});
    clinvar_variation_title_absent: biodata::ClinvarVariationTitle => json!({});
}

fn relation(id: &str, relation: &str) -> Value {
    json!({"identity":{"id":id,"namespace":"synthetic source","identity_level":"unknown"},
        "relation":relation,"attribution":attribution()})
}

// Ticket 0052: one drug card as one record, with every list filled and with every list empty.
round_trips! {
    drug_record_every_list: biodata::DrugRecord => json!({"identity":identity(),
        "alternate_names":["SYNTHAMINE"],"official_names":["SYNTHAMIDE"],
        "brand_names":["SYNTHABRAND"],"code_names":["SYN-001"],"version":"7","updated":"2026-02",
        "cross_references":[relation("SYN:X1","synthetic cross-reference")],
        "parents":[relation("SYN:P1","synthetic parent")],
        "products":[relation("SYN:R1","synthetic product")],
        "formulations":[relation("SYN:F1","synthetic formulation")]});
    drug_record_no_list: biodata::DrugRecord => json!({"identity":identity()});
}

#[test]
fn drug_record_lists_each_name_once() -> Result<(), serde_json::Error> {
    let details: biodata::DrugRecordDetails = serde_json::from_value(json!({
        "alternate_names":["SYNTHAMINE","SYNTHAMIDE","SYNTHABRAND","SYN-001","SYNTHAMINE"],
        "official_names":["SYNTHAMIDE"],"brand_names":["SYNTHABRAND","SYNTHAMIDE"],
        "code_names":["SYN-001"]}))?;
    // Each name stays in its first kind, official before brand before code before the others,
    // and a name the publisher states only once is never left out.
    assert_eq!(
        serde_json::to_value(details.partitioned())?,
        json!({"alternate_names":["SYNTHAMINE"],"official_names":["SYNTHAMIDE"],
            "brand_names":["SYNTHABRAND"],"code_names":["SYN-001"]})
    );
    Ok(())
}

// The details sit flattened beside the record's own fields, so a details field named like one of
// them would be read into the record's field and silently drop the details' value. A round trip
// cannot see that, so compare the two key sets.
#[cfg(feature = "schema")]
#[test]
fn drug_record_details_keys_stay_apart_from_the_records_own() {
    use std::collections::BTreeSet;
    fn keys(schema: &schemars::Schema) -> BTreeSet<String> {
        schema
            .get("properties")
            .and_then(Value::as_object)
            .map(|properties| properties.keys().cloned().collect())
            .unwrap_or_default()
    }
    let details = keys(&schemars::schema_for!(biodata::DrugRecordDetails));
    let own: BTreeSet<String> = [
        "identity",
        "cross_references",
        "parents",
        "products",
        "formulations",
    ]
    .map(String::from)
    .into();
    assert!(
        details.is_disjoint(&own),
        "a details key repeats a record key"
    );
    assert_eq!(
        keys(&schemars::schema_for!(biodata::DrugRecord)),
        &details | &own,
        "the record holds its own fields and every details field"
    );
}
