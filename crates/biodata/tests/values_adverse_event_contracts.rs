//! adverse-event-types: caller-owned no-I/O report contracts.
use biodata::{FaersReport, FaersSerious, MaudeReport, ReportDate};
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
        .map(|n| json!({"term":{"label":format!("synthetic reaction {n}")},"outcome":{"meaning":"recovered","code":"1"}}))
        .collect();
    let report = json!(
        {"report_id":"26940567","report_version":"1","received":{"kind":"date","value":"2024-01-01"},"received_format":"102","latest_received":{"kind":"source_text","value":"20240201"},"seriousness":{"death":{"status":"recorded","code":"1"},
        "hospitalization":{"status":"not_recorded","code":"2"},"other":{"status":"unrecognized","code":""}},"reporter":{"country":""},"serious":{"meaning":"serious","code":"1"},"case_event_date":"20240101","patient":{"age":{"value":42.5,"unit":{"meaning":"year","code":"801"}},"sex":{"meaning":"unrecognized","code":""}},"drugs":drugs,"reactions":reactions}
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
fn recorded_faers_dates_round_trip_to_the_published_text() {
    let recorded: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/adverse-event/faers.json")).unwrap();
    for raw in recorded {
        let mut report = raw.clone();
        let code = report["serious"].take();
        report["serious"] =
            serde_json::to_value(FaersSerious::from(Box::<str>::from(code.as_str().unwrap())))
                .unwrap();
        faers_dates(&mut report, |date, format| {
            *date =
                serde_json::to_value(ReportDate::from_e2b(date.as_str().unwrap().into(), format))
                    .unwrap();
        })
        .unwrap();
        let mut restored = roundtrip::<FaersReport>(report).unwrap();
        faers_dates(&mut restored, |date, _| restore_date_text(date).unwrap()).unwrap();
        let serious = restored["serious"]["code"].take();
        restored["serious"] = serious;
        assert_eq!(restored, raw);
    }
}

fn faers_dates(
    report: &mut Value,
    mut visit: impl FnMut(&mut Value, Option<&str>),
) -> Result<(), &'static str> {
    for (field, format) in [
        ("received", "received_format"),
        ("latest_received", "latest_received_format"),
        ("transmitted", "transmitted_format"),
    ] {
        visit_e2b_field(report, field, format, &mut visit);
    }
    let drugs = report["drugs"]
        .as_array_mut()
        .ok_or("expected recorded FAERS drug rows")?;
    for drug in drugs {
        for (field, format) in [
            ("start_date", "start_date_format"),
            ("end_date", "end_date_format"),
        ] {
            visit_e2b_field(drug, field, format, &mut visit);
        }
    }
    Ok(())
}

fn visit_e2b_field(
    row: &mut Value,
    field: &str,
    format: &str,
    visit: &mut impl FnMut(&mut Value, Option<&str>),
) {
    let format = row.get(format).and_then(Value::as_str).map(str::to_owned);
    if let Some(date) = row.get_mut(field) {
        visit(date, format.as_deref());
    }
}

#[test]
fn recorded_maude_dates_round_trip_to_the_published_text() {
    let recorded: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/adverse-event/maude.json")).unwrap();
    for raw in recorded {
        let fields = ["event_date", "received", "reported"];
        let mut report = raw.clone();
        for field in fields {
            let text = raw[field].as_str().unwrap();
            let date = ReportDate::from_compact(text.into(), 8);
            assert!(
                matches!(date, ReportDate::Date(_)),
                "date must parse: {text}"
            );
            report[field] = serde_json::to_value(date).unwrap();
        }
        let mut restored = roundtrip::<MaudeReport>(report).unwrap();
        for field in fields {
            restore_date_text(&mut restored[field]).unwrap();
        }
        assert_eq!(restored, raw);
    }
}

fn restore_date_text(value: &mut Value) -> serde_json::Result<()> {
    let date: ReportDate = serde_json::from_value(value.take())?;
    *value = json!(date.to_source_text());
    Ok(())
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
