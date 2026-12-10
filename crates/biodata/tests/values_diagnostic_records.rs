//! Diagnostic records round-trip unchanged: GTR test versions and their rows, FDA device
//! submissions, clearances and recalls, WHO product summaries and companion diagnostic rows.
//! Every value here is synthetic.
use biodata::{
    CompanionBiomarkerText, CompanionRowLinks, CompanionRowText, DeviceClearance, DeviceRecall,
    DeviceRecallHeader, DeviceRecallSummary, DeviceSubmission, DeviceSubmissionHeader,
    DeviceSubmissionMetadata, GtrConditionMention, GtrConditionRelation, GtrConditionRow,
    GtrGeneRelation, GtrGeneRow, GtrLabAddress, GtrLabCertification, GtrLaboratory,
    GtrNativeStatus, GtrTestDetails, GtrTestHeader, GtrTestVersion, WhoIvdSummary,
};
use serde_json::{Value, json};

type Failure = Box<dyn std::error::Error>;

/// Parse the value as `T`, write it back, and require the same JSON.
fn same<T: serde::Serialize + serde::de::DeserializeOwned>(value: &Value) -> Result<(), Failure> {
    let written = serde_json::to_value(serde_json::from_value::<T>(value.clone())?)?;
    assert_eq!(&written, value, "the record writes back what it read");
    Ok(())
}

fn laboratory() -> Value {
    json!({
        "id": "90001",
        "name": "Synthetic Genetics Laboratory",
        "institution": "Synthetic University",
        "state": "Ohio",
        "postcode": "44000",
        "country": "United States"
    })
}

fn status() -> Value {
    json!({
        "now_current": "1",
        "test_currStat": "1",
        "test_pubStat": "1",
        "lab_currStat": "1",
        "lab_pubStat": "1"
    })
}

fn header() -> Value {
    json!({
        "id": "GTR000900001.2",
        "name": "Synthetic hereditary panel",
        "laboratory": laboratory(),
        "method_categories": ["Sequence analysis of the entire coding region"],
        "specimens": ["Peripheral (whole) blood", "Saliva"]
    })
}

fn details() -> Value {
    json!({
        "native_status": status(),
        "last_touch_date": "2026-06-29",
        "test_create_date": "2020-01-15",
        "test_deletion_date": "",
        "manufacturer_test_name": "",
        "test_development": "Test developed by laboratory; no manufacturer test name",
        "lab_test_id": "SYN-1",
        "test_order_code": "",
        "clia_number": "00D0000000",
        "state_licenses": "New York|California",
        "state_license_numbers": "PFI-0000|CDS-0000",
        "laboratory_certifications": [certification()],
        "laboratory_address": address(),
        "laboratory_directors": ["A. Synthetic, PhD"],
        "order_url": "https://lab.example/order",
        "test_url": "https://lab.example/tests/syn-1"
    })
}

fn address() -> Value {
    json!({
        "lines": ["1 Synthetic Way", "Suite 2"],
        "city": "Columbus",
        "state": "Ohio",
        "postcode": "44000",
        "country": "United States"
    })
}

fn certification() -> Value {
    json!({"name": "CAP", "number": "0000000", "expiration_date": "2027-03-31"})
}

#[test]
fn a_gtr_test_version_reads_under_its_reply_names() -> Result<(), Failure> {
    let mut version = header();
    for (key, value) in details().as_object().into_iter().flatten() {
        version[key] = value.clone();
    }
    for key in [
        "genes",
        "condition_identifiers",
        "indication_types",
        "inheritances",
        "methods",
        "platforms",
        "drug_responses",
    ] {
        version[key] = json!("");
    }
    version["genes"] = json!("SYN1|SYN2");
    same::<GtrTestVersion>(&version)?;
    let parsed: GtrTestVersion = serde_json::from_value(version)?;
    assert_eq!(serde_json::to_value(&parsed.header)?, header());
    assert_eq!(serde_json::to_value(&parsed.details)?, details());
    Ok(())
}

#[test]
fn a_gtr_test_header_round_trips() -> Result<(), Failure> {
    same::<GtrTestHeader>(&header())
}

#[test]
fn a_gtr_laboratory_round_trips() -> Result<(), Failure> {
    same::<GtrLaboratory>(&laboratory())?;
    same::<GtrLaboratory>(&json!({"id": "90002"}))
}

#[test]
fn gtr_test_details_round_trip() -> Result<(), Failure> {
    same::<GtrTestDetails>(&details())
}

#[test]
fn gtr_status_flags_keep_their_source_codes() -> Result<(), Failure> {
    let mut flags = status();
    flags["lab_currStat"] = json!("72");
    same::<GtrNativeStatus>(&flags)
}

#[test]
fn a_gtr_laboratory_address_round_trips() -> Result<(), Failure> {
    same::<GtrLabAddress>(&address())?;
    same::<GtrLabAddress>(&json!({"country": "Canada"}))
}

#[test]
fn a_gtr_laboratory_certification_round_trips() -> Result<(), Failure> {
    same::<GtrLabCertification>(&certification())?;
    same::<GtrLabCertification>(&json!({"name": "CLIA"}))
}

#[test]
fn a_gtr_gene_row_is_its_relation_without_the_test() -> Result<(), Failure> {
    let row = json!({
        "test_type": "Clinical",
        "gene": {"label": "SYN1", "ncbi_gene_id": "900001"},
        "native_medgen": "MedGen:C0000001",
        "mim_number": "",
        "object_name": "SYN1"
    });
    same::<GtrGeneRow>(&row)?;
    let mut relation = row.clone();
    relation["test_id"] = json!("GTR000900001.2");
    let relation: GtrGeneRelation = serde_json::from_value(relation)?;
    assert_eq!(serde_json::to_value(GtrGeneRow::from(relation))?, row);
    Ok(())
}

#[test]
fn a_gtr_condition_row_may_name_a_condition_by_label_alone() -> Result<(), Failure> {
    let labelled = json!({
        "condition": {"label": "Synthetic syndrome"},
        "mim_number": "",
        "snomed_ct_id": ""
    });
    same::<GtrConditionRow>(&labelled)?;
    let relation: GtrConditionRelation = serde_json::from_value(json!({
        "test_id": "GTR000900001.2",
        "test_type": "Research",
        "condition": {"id": "MedGen:C0000002", "label": "Synthetic disorder"},
        "mim_number": "600000",
        "snomed_ct_id": "1000000"
    }))?;
    let row = serde_json::to_value(GtrConditionRow::from(relation))?;
    assert_eq!(row["condition"]["id"], "MedGen:C0000002");
    assert!(row.get("test_id").is_none());
    same::<GtrConditionRow>(&row)
}

#[test]
fn a_gtr_condition_mention_round_trips() -> Result<(), Failure> {
    same::<GtrConditionMention>(&json!({"id": "MedGen:C0000002", "label": "Synthetic disorder"}))?;
    same::<GtrConditionMention>(&json!({"label": "Synthetic syndrome"}))
}

fn submission() -> Value {
    json!({
        "pma_number": "P900001",
        "supplement_number": "S002",
        "trade_name": "SYNTHETIC CDX",
        "applicant": "Synthetic Diagnostics, Inc.",
        "generic_name": "Next generation sequencing oncology panel",
        "decision_date": "2026-02-03",
        "decision_code": "APPR",
        "date_received": "2025-11-01",
        "fed_reg_notice_date": "",
        "advisory_committee": "PA",
        "advisory_committee_description": "Pathology",
        "product_code": "PQP",
        "supplement_type": "Real-Time Process",
        "supplement_reason": "Labeling Change - Indications/instructions/shelf life/tradename",
        "ao_statement": "Approval for a synthetic labeling change."
    })
}

#[test]
fn a_device_submission_header_is_the_submission_identity_and_decision() -> Result<(), Failure> {
    let full: DeviceSubmission = serde_json::from_value(submission())?;
    let header = serde_json::to_value(DeviceSubmissionHeader::from(&full))?;
    assert_eq!(
        header,
        json!({
            "pma_number": "P900001",
            "supplement_number": "S002",
            "trade_name": "SYNTHETIC CDX",
            "applicant": "Synthetic Diagnostics, Inc.",
            "decision_date": "2026-02-03",
            "decision_code": "APPR"
        })
    );
    same::<DeviceSubmissionHeader>(&header)?;
    same::<DeviceSubmissionHeader>(&json!({"pma_number": "P900001", "supplement_number": ""}))
}

#[test]
fn device_submission_metadata_keeps_empty_apart_from_absent() -> Result<(), Failure> {
    let full: DeviceSubmission = serde_json::from_value(submission())?;
    let metadata = serde_json::to_value(DeviceSubmissionMetadata::from(&full))?;
    assert_eq!(metadata["fed_reg_notice_date"], "");
    assert_eq!(metadata["advisory_committee_description"], "Pathology");
    assert!(metadata.get("ao_statement").is_none());
    same::<DeviceSubmissionMetadata>(&metadata)
}

#[test]
fn a_510k_clearance_keeps_openfda_text_as_given() -> Result<(), Failure> {
    same::<DeviceClearance>(&json!({
        "k_number": "DEN900001",
        "device_name": "Synthetic assay",
        "applicant": "Synthetic Diagnostics, Inc.",
        "decision_code": "DENG",
        "decision_description": "Unknown",
        "decision_date": "2026-01-02",
        "date_received": "2025-06-01",
        "product_code": "QAA"
    }))?;
    same::<DeviceClearance>(&json!({"k_number": "K900001", "device_name": ""}))
}

fn recall_header() -> Value {
    json!({
        "recall_number": "Z-0001-2026",
        "event_number": "90001",
        "firm": "Synthetic Devices, Inc.",
        "product_code": "QBJ",
        "status": "Open, Classified",
        "initiated": "2026-01-05"
    })
}

#[test]
fn a_device_recall_header_round_trips() -> Result<(), Failure> {
    same::<DeviceRecallHeader>(&recall_header())?;
    same::<DeviceRecallHeader>(&json!({"recall_number": "Z-0001-03"}))
}

#[test]
fn a_device_recall_joins_its_enforcement_fields() -> Result<(), Failure> {
    same::<DeviceRecall>(&json!({
        "header": recall_header(),
        "reason": "Synthetic software defect.",
        "root_cause": "Software design",
        "product_description": "Synthetic monitor app, versions 1.0 through 1.2.",
        "distribution_pattern": "US Nationwide",
        "classification": "Class II",
        "voluntary_mandated": "Voluntary: Firm initiated",
        "initial_firm_notification": "Letter",
        "product_quantity": "120 units",
        "classified": "2026-02-01",
        "reported": "2026-02-08",
        "k_numbers": ["K900001"],
        "pma_numbers": ["P900001"]
    }))?;
    same::<DeviceRecall>(&json!({"header": {"recall_number": "Z-0002-2026"}}))
}

#[test]
fn a_device_recall_summary_round_trips() -> Result<(), Failure> {
    same::<DeviceRecallSummary>(&json!({
        "header": recall_header(),
        "classification": "Class I",
        "product_description": "Synthetic monitor app.",
        "reason": "Synthetic signal loss."
    }))
}

#[test]
fn a_who_product_summary_keeps_its_cells_unmodified() -> Result<(), Failure> {
    same::<WhoIvdSummary>(&json!({
        "id": "0466-046-00",
        "product_name": "Synthetic HIV 1/2 Test ",
        "manufacturer": "Synthetic Biotech",
        "marker": "HIV-1/2 antibodies",
        "prequalification_year": "2026"
    }))
}

#[test]
fn companion_row_text_round_trips() -> Result<(), Failure> {
    same::<CompanionRowText>(&json!({
        "row_date": "2026-07-01",
        "diagnostic": "Synthetic CDx (Synthetic Diagnostics, Inc.)",
        "indication": "Non-small cell lung cancer - Tissue",
        "device": "P900001/S002 07/01/2026",
        "drug": "SYNTHETIX (synthetinib) NDA900001"
    }))?;
    same::<CompanionRowText>(&json!({}))
}

#[test]
fn companion_biomarker_text_round_trips() -> Result<(), Failure> {
    same::<CompanionBiomarkerText>(&json!({
        "biomarker": "SYN1 exon 19 deletions",
        "biomarker_details": "Not MSI-High"
    }))
}

#[test]
fn companion_row_links_name_the_cell_that_holds_each_link() -> Result<(), Failure> {
    let links = json!({
        "device": [{"href": "https://device.example/P900001", "label": "P900001/S002"}],
        "drug": [{"href": "https://drug.example/NDA900001"}]
    });
    same::<CompanionRowLinks>(&links)?;
    let parsed: CompanionRowLinks = serde_json::from_value(links)?;
    assert!(!parsed.is_empty());
    assert!(CompanionRowLinks::default().is_empty());
    Ok(())
}
