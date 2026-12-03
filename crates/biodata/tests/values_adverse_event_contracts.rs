//! adverse-event-types: caller-owned no-I/O report contracts.
use biodata::{FaersReport, MaudeReport, ReportDate};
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

#[test]
fn report_dates_check_precision_and_preserve_unreadable_text() {
    for (text, format, expected) in [
        ("0007", Some("602"), Some("0007")),
        ("202402", Some("610"), Some("2024-02")),
        ("20240229", Some("102"), Some("2024-02-29")),
        ("20230229", Some("102"), None),
        ("2024", Some("102"), None),
        ("20240229", Some("unknown"), None),
        ("20240229", None, None),
        ("", Some("102"), None),
        ("é024", Some("602"), None),
    ] {
        let date = ReportDate::from_e2b(text.into(), format);
        match expected {
            Some(expected) => assert_eq!(date, ReportDate::Date(expected.parse().unwrap())),
            None => assert_eq!(date, ReportDate::SourceText(text.into())),
        }
        assert_eq!(date.to_source_text().as_ref(), text);
    }
    assert_eq!(
        ReportDate::from_compact("20240".into(), 5),
        ReportDate::SourceText("20240".into())
    );
}
