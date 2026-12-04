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
