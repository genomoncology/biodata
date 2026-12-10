//! A single trial record accepts trial identities and vocabularies from different publishers.
#![cfg(feature = "serde")]

use biodata::TrialProtocol;
use serde_json::json;

#[test]
fn trial_protocol_keeps_registry_identity_and_native_values()
-> Result<(), Box<dyn std::error::Error>> {
    for (namespace, id, status, phase, secondary_ids) in [
        ("nci", "NCI-2026-00001", "Closed to Accrual", "I_II", None),
        (
            "nct",
            "NCT00000001",
            "ACTIVE_NOT_RECRUITING",
            "PHASE1",
            Some(json!([{"namespace": "sponsor", "id": "SP-00001", "id_type": "OTHER"}])),
        ),
    ] {
        let mut data = json!({
            "id": {"namespace": namespace, "id": id},
            "status": status,
            "phases": [phase],
            "study_type": "Registry-specific design",
            "url": "https://example.org/trial"
        });
        if let Some(secondary_ids) = secondary_ids {
            data.as_object_mut()
                .ok_or("synthetic trial must be an object")?
                .insert("secondary_ids".into(), secondary_ids);
        }
        let trial: TrialProtocol = serde_json::from_value(data.clone())?;
        assert_eq!(
            serde_json::to_value(trial)?,
            data,
            "{namespace} trial changed on round trip"
        );
    }
    Ok(())
}

#[test]
fn trial_protocol_keeps_registry_titles_stop_reason_enrollment_and_results_dates()
-> Result<(), Box<dyn std::error::Error>> {
    let data = json!({
        "id": {"namespace": "nct", "id": "NCT00000002"},
        "title": "Synthetic brief title",
        "acronym": "SYN-2",
        "official_title": "A Synthetic Official Title",
        "status": "A_STATUS_THE_REGISTRY_ADDS_LATER",
        "why_stopped": "Synthetic reason: slow accrual",
        "phases": ["PHASE2"],
        "study_type": "INTERVENTIONAL",
        "primary_purpose": "TREATMENT",
        "enrollment": {"count": 40, "kind": "ESTIMATED"},
        "has_results": true,
        "results_first_posted": "2020-02"
    });
    let trial: TrialProtocol = serde_json::from_value(data.clone())?;
    assert_eq!(serde_json::to_value(trial)?, data);
    Ok(())
}

#[test]
fn trial_protocol_summary_keeps_what_a_search_row_shows() -> Result<(), Box<dyn std::error::Error>>
{
    let data = json!({
        "id": {"namespace": "nct", "id": "NCT00000003"},
        "title": "Synthetic brief title",
        "acronym": "SYN-3",
        "status": "TERMINATED",
        "why_stopped": "Synthetic sponsor decision",
        "phases": ["PHASE1", "PHASE2"],
        "primary_purpose": "TREATMENT",
        "sponsor": "Synthetic Sponsor",
        "start": {"date": "2019-01", "kind": "ACTUAL"},
        "updated": "2021-06-30",
        "has_results": false,
        "url": "https://example.org/trial"
    });
    let summary: biodata::TrialProtocolSummary = serde_json::from_value(data.clone())?;
    assert_eq!(serde_json::to_value(summary)?, data);
    Ok(())
}
