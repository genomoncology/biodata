//! adverse-event-types: caller-owned no-I/O report contracts.
use biodata::{FaersReport, MaudeReport};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
fn roundtrip<T: Serialize + DeserializeOwned>(value: Value) -> Result<Value, serde_json::Error> {
    serde_json::to_value(serde_json::from_value::<T>(value)?)
}
#[test]
fn report_records_preserve_array_order_empty_strings_and_missing_reporter_qualification() {
    let drugs: Vec<_> = (0..19)
        .map(|n| json!({"product_name":format!("synthetic-{n}"),"identifiers":{"unii":["A","B"]}}))
        .collect();
    let reactions: Vec<_> = (0..22)
        .map(|n| json!({"term":{"label":format!("synthetic reaction {n}")},"outcome":"1"}))
        .collect();
    let report = json!(
        {"report_id":"26940567","report_version":"1","received":{"kind":"date","value":"2024-01-01"},"received_format":"102","latest_received":{"kind":"source_text","value":"20240201"},"seriousness":{"death":{"status":"recorded","code":"1"},
        "hospitalization":{"status":"not_recorded","code":"2"},"other":{"status":"unrecognized","code":""}},"reporter":{"country":""},"patient":{"age":{"value":42.5,"unit":"801"}},"drugs":drugs,"reactions":reactions}
    );
    assert_eq!(roundtrip::<FaersReport>(report.clone()).unwrap(), report);
    for length in [0, 5] {
        let narrative: Vec<_> = (0..length)
            .map(|n| json!({"kind_code":"N","text":format!("Synthetic narrative {n}")}))
            .collect();
        let mut device = json!({"report_id":"50952244","received":{"kind":"date","value":"2024-02-29"},"event_date":{"kind":"source_text","value":"20240000"},"devices":[{"brand_name":"","implanted":{"kind":"date","value":"2023"}},{"brand_name":"synthetic"}],"narrative":narrative});
        if length == 0 {
            device.as_object_mut().unwrap().remove("narrative");
        }
        assert_eq!(roundtrip::<MaudeReport>(device.clone()).unwrap(), device);
    }
}

#[test]
fn recorded_fda_facts_keep_date_precision_and_native_values() {
    let faers: Value =
        serde_json::from_str(include_str!("fixtures/adverse-event/faers.json")).unwrap();
    assert_eq!(roundtrip::<Vec<FaersReport>>(faers.clone()).unwrap(), faers);
    let maude: Value =
        serde_json::from_str(include_str!("fixtures/adverse-event/maude.json")).unwrap();
    assert_eq!(roundtrip::<Vec<MaudeReport>>(maude.clone()).unwrap(), maude);
}
