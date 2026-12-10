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
    drug_record_details: biodata::DrugRecordDetails => json!({"alternate_names":["SYNTHAMIDE","SYN-001"],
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
    pgx_drug_identity: biodata::PgxDrugIdentity => json!({"name":"synthamide","clinpgxid":"PA000001"});
}

// A market record that states nothing but its number still round-trips, and a role the
// regulator gives no caption keeps only its role.
round_trips! {
    drug_market_authorization_sparse: biodata::DrugMarketAuthorization => json!({"record":"SYN-0002"});
    authorization_date_role_bare: biodata::AuthorizationDateRole => json!({"role":"unlisted_role"});
}
