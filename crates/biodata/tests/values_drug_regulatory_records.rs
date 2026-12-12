//! Drug regulatory records keep every stated field through a JSON round trip. Every value here
//! is synthetic; none comes from a publisher's data.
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

fn recall_header() -> Value {
    json!({"recall_number":"D-0001-2026","classification":"Class II","status":"Ongoing",
        "firm":"Synthetic Firm","product_description":"Synthetic tablets, 10 mg",
        "initiated":"2026-01-02","reported":"2026-01-09"})
}

fn listing() -> Value {
    json!({"id":"1","url":"https://example.org/eml/1","alternative_to":"synthetic medicine",
        "list":"core","section":"1.1","indication":"synthetic indication","icd11":"XX00",
        "status":"AddedToEml","added":"2023","decisions":[{"decision":"DecisionToAdd",
        "date":"2023-07-26","list":"core"}],"children":true,"alternatives":["synthetic other"],
        "atc":["X00XX00"],"formulations":["Tablet: 10 mg"],"committee":"synthetic text"})
}

round_trips! {
    fda_product: biodata::DrugFdaProduct => json!({"product_number":"001",
        "brand_name":"SYNTHETIC BRAND","active_ingredients":[{"name":"SYNTHETIC INGREDIENT",
        "strength":"10MG"}],"dosage_form":"TABLET","route":"ORAL",
        "marketing_status":"Prescription","reference_drug":"Yes","reference_standard":"Yes",
        "te_code":"AB"});
    fda_ingredient: biodata::DrugFdaIngredient => json!({"name":"SYNTHETIC INGREDIENT",
        "strength":"10MG"});
    fda_submission: biodata::DrugFdaSubmission => json!({"event":{"record":"NDA000001",
        "status":"AP","kind":"SUPPL","dates":[{"role":"submission status date",
        "date":"2026-01-02"}],"attribution":{"source":"drugsfda","record":"NDA000001"}},
        "submission_number":"12","review_priority":"STANDARD",
        "submission_class_code":"EFFICACY",
        "submission_class_code_description":"Efficacy",
        "submission_property_type":[{"code":"Orphan"}]});
    fda_property: biodata::DrugFdaProperty => json!({"code":"Orphan"});
    fda_document: biodata::DrugFdaDocument => json!({"id":"1","url":"https://example.org/letter.pdf",
        "date":"2026-01-02","type":"Letter"});
    fda_original_approval: biodata::DrugFdaOriginalApproval => json!({"date":"2001-01-02",
        "submission_number":"1"});
    fda_latest_submission: biodata::DrugFdaLatestSubmission => json!({"date":"2026-01-02",
        "submission_type":"SUPPL","submission_number":"12","status":"AP",
        "submission_class_code":"LABELING"});
    fda_letter_purpose: biodata::DrugFdaLetterPurpose => json!({"text":"synthetic purpose",
        "document_id":"1","url":"https://example.org/letter.pdf"});
    purple_book_presentation: biodata::PurpleBookPresentation => json!({"bla":"BLA000002",
        "product_number":"001","name":"Synthetic-xyz","proper_name":"synthetic-xyz",
        "applicant":"Synthetic Applicant","reference_name":"Synthetic",
        "reference_proper_name":"synthetic","reference_bla":"BLA000001",
        "reference_bla_candidates":["BLA000001","BLA000003"],"strength":"10 mg/mL",
        "device":"Vial","route":"Intravenous","license_type":"351(k) Interchangeable",
        "interchangeable":true,"approval_date":"01/02/2026",
        "interchangeability_date":"02/03/2026",
        "first_interchangeable_exclusivity_expiration":"03/04/2027"});
    purple_book_designation_count: biodata::PurpleBookDesignationCount =>
        json!({"license_type":"351(k) Biosimilar","count":2});
    purple_book_reference: biodata::PurpleBookReference => json!({"name":"Synthetic",
        "proper_name":"synthetic","bla":"BLA000001","bla_candidates":["BLA000001","BLA000003"]});
    purple_book_product: biodata::PurpleBookProduct => json!({"bla":"BLA000002",
        "name":"Synthetic-xyz","other_names":["Synthetic-abc"],"proper_name":"synthetic-xyz",
        "other_proper_names":["synthetic-abc"],"applicant":"Synthetic Applicant",
        "other_applicants":["Other Applicant"],"references":[{"name":"Synthetic",
        "proper_name":"synthetic","bla":"BLA000001"}],"presentation_count":3,
        "designations":[{"license_type":"351(k) Biosimilar","count":3}],
        "earliest_approval_date":"01/02/2026","approval_dates":["01/02/2026","not a date"],
        "approval_date_unreported":1,"earliest_interchangeability_date":"02/03/2026",
        "interchangeability_dates":["02/03/2026"],"interchangeability_date_unreported":2,
        "first_interchangeable_exclusivity_expirations":["03/04/2027"],
        "first_interchangeable_exclusivity_expiration_unreported":2});
    purple_book_licensed_product: biodata::PurpleBookLicensedProduct =>
        json!({"number":"000001","brand":"Synthetic","proper":"synthetic"});
    recall_header_record: biodata::DrugRecallHeader => recall_header();
    recall: biodata::DrugRecall => json!({"header":recall_header(),"reason":"synthetic reason",
        "distribution_pattern":"Nationwide","code_info":"Lot 1","voluntary_mandated":"Voluntary"});
    safety_communication: biodata::DrugSafetyCommunication => json!({"id":"123456",
        "title":"Synthetic safety communication","date":"2026-01-02","issued":"2026-01-02",
        "updated":"2026-02-03","url":"https://example.org/dsc/123456",
        "applications":["000001"],"drugs":["SYNTHETIC BRAND"]});
    safety_signal: biodata::DrugSafetySignal => json!({"product":"Synthetic class",
        "signal":"Synthetic signal","additional_information":"","quarter":"January - March 2026",
        "url":"https://example.org/signals/2026-q1"});
    withdrawal: biodata::DrugWithdrawal => json!({"drug":"Synthetic","indication":"synthetic indication",
        "approval_date":"1/2/2020","withdrawal_date":"3/4/2026",
        "url":"https://example.org/withdrawals","indication_url":"https://example.org/notice"});
    who_row: biodata::DrugWhoRow => json!({"reference":"SY001","inn_dosage_form_strength":
        "Synthetic Tablet 10mg","product_type":"","therapeutic_area":"Synthetic area",
        "applicant":"Synthetic Applicant","dosage_form":"Tablet","basis_of_listing":"Assessment",
        "date_of_prequalification":"","prequalified_on_status":"not-published"});
    who_row_dated: biodata::DrugWhoRow => json!({"reference":"SY002","inn_dosage_form_strength":"",
        "product_type":"","therapeutic_area":"","applicant":"","dosage_form":"",
        "basis_of_listing":"","date_of_prequalification":"02/01/2026",
        "prequalified_on":"2026-01-02"});
    essential_medicine_listing: biodata::DrugEssentialMedicineListing => listing();
    essential_medicine_decision: biodata::DrugEssentialMedicineDecision =>
        json!({"decision":"DecisionToAdd","date":"2023-07-26","list":"core"});
}

#[test]
fn unknown_publisher_values_are_kept() -> Result<(), serde_json::Error> {
    round_trip::<biodata::DrugRecallHeader>(json!({"recall_number":"D-0002-2026",
        "classification":"Not Yet Classified"}))?;
    round_trip::<biodata::DrugEssentialMedicineDecision>(json!({"decision":"NewDecisionKind",
        "list":"another list"}))
}

#[test]
fn an_unknown_purple_book_license_type_is_kept() -> Result<(), serde_json::Error> {
    let unknown = "351(z) Synthetic Pathway";
    round_trip::<biodata::PurpleBookPresentation>(json!({"bla":"BLA000004",
        "product_number":"001","name":"Synthetic-new","proper_name":"synthetic-new",
        "reference_name":"","reference_proper_name":"","unlisted_license_type":unknown,
        "interchangeable":false}))?;
    round_trip::<biodata::PurpleBookDesignationCount>(json!({"unlisted_license_type":unknown,
        "count":1}))?;
    round_trip::<biodata::PurpleBookProduct>(json!({"bla":"BLA000004","name":"Synthetic-new",
        "proper_name":"synthetic-new","presentation_count":1,
        "designations":[{"unlisted_license_type":unknown,"count":1}]}))
}

#[test]
fn unknown_submission_marketing_recall_and_eml_values_are_kept() -> Result<(), serde_json::Error> {
    round_trip::<biodata::DrugFdaSubmission>(json!({"event":{"record":"NDA000001",
        "status":"SYNTHETIC-STATUS","kind":"SYNTHETIC-TYPE",
        "attribution":{"source":"drugsfda","record":"NDA000001"}},"submission_number":"2"}))?;
    round_trip::<biodata::DrugFdaLatestSubmission>(json!({"date":"2026-01-02",
        "submission_type":"SYNTHETIC-TYPE","submission_number":"3",
        "status":"SYNTHETIC-STATUS"}))?;
    round_trip::<biodata::DrugFdaProduct>(json!({"product_number":"002",
        "brand_name":"SYNTHETIC BRAND",
        "marketing_status":"Synthetic Marketing Status"}))?;
    round_trip::<biodata::DrugRecallHeader>(json!({"recall_number":"D-0003-2026",
        "status":"Synthetic Recall Status"}))?;
    round_trip::<biodata::DrugEssentialMedicineListing>(json!({"id":"2",
        "url":"https://example.org/eml/2","list":"synthetic list",
        "status":"SyntheticEmlStatus"}))
}

#[test]
fn an_empty_property_list_is_not_a_missing_one() -> Result<(), serde_json::Error> {
    let missing: biodata::DrugFdaSubmission = serde_json::from_value(json!({
        "event":{"record":"NDA000001","attribution":{"source":"drugsfda"}},
        "submission_number":"1"}))?;
    assert_eq!(missing.submission_property_type, None);
    let empty: biodata::DrugFdaSubmission = serde_json::from_value(json!({
        "event":{"record":"NDA000001","attribution":{"source":"drugsfda"}},
        "submission_number":"1","submission_property_type":[]}))?;
    assert_eq!(empty.submission_property_type.as_deref(), Some(&[][..]));
    Ok(())
}
