//! A single trial record accepts trial identities and vocabularies from different publishers.
#![cfg(feature = "serde")]

use biodata::TrialProtocol;
use serde_json::json;

#[test]
fn trial_protocol_keeps_registry_identity_and_native_values() {
    for (namespace, id, status, phase, secondary_ids) in [
        (
            "nci",
            "NCI-2026-00001",
            "Closed to Accrual",
            "I_II",
            json!([]),
        ),
        (
            "nct",
            "NCT00000001",
            "ACTIVE_NOT_RECRUITING",
            "PHASE1",
            json!([{"namespace": "sponsor", "id": "SP-00001"}]),
        ),
    ] {
        let mut data = json!({
            "id": {"namespace": namespace, "id": id},
            "status": status,
            "phases": [phase],
            "url": "https://example.org/trial"
        });
        if secondary_ids != json!([]) {
            data["secondary_ids"] = secondary_ids;
        }
        let trial: TrialProtocol = serde_json::from_value(data.clone()).unwrap();
        assert_eq!(serde_json::to_value(trial).unwrap(), data);
    }
}
