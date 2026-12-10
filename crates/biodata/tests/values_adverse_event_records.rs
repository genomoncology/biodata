//! adverse-event-records: typed FAERS codes, report heads and VAERS count tables round-trip.
use biodata::{
    AdverseEventReportSummary, FaersActionTaken, FaersAgeUnit, FaersDrugRole, FaersQualification,
    FaersReactionCount, FaersReactionOutcome, FaersReport, FaersReportHead, FaersSerious, FaersSex,
    MaudeReport, MaudeReportHead, VaersNotice, VaersRow, VaersScope, VaersTable,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn roundtrip<T: Serialize + DeserializeOwned>(value: &Value) -> Result<Value, serde_json::Error> {
    serde_json::to_value(serde_json::from_value::<T>(value.clone())?)
}

/// Each code keeps its published spelling, reads to its meaning, and refuses a mismatched pair.
fn coded<T>(cases: &[(&str, &str)]) -> Result<(), serde_json::Error>
where
    T: Serialize + DeserializeOwned + From<Box<str>>,
{
    for (code, meaning) in cases
        .iter()
        .chain(&[("99", "unrecognized"), ("", "unrecognized")])
    {
        let value = json!({"meaning": meaning, "code": code});
        assert_eq!(
            serde_json::to_value(T::from((*code).into()))?,
            value,
            "code {code:?} reads as {meaning}"
        );
        assert_eq!(roundtrip::<T>(&value)?, value, "code {code:?} round-trips");
    }
    let Some((code, _)) = cases.first() else {
        return Ok(());
    };
    let wrong = json!({"meaning": "unrecognized", "code": code});
    assert!(
        serde_json::from_value::<T>(wrong).is_err(),
        "a meaning that does not match its code is refused"
    );
    Ok(())
}

#[test]
fn faers_codes_pair_each_published_code_with_its_meaning() -> Result<(), serde_json::Error> {
    coded::<FaersSerious>(&[("1", "serious"), ("2", "not_serious")])?;
    coded::<FaersSex>(&[("0", "unknown"), ("1", "male"), ("2", "female")])?;
    coded::<FaersAgeUnit>(&[
        ("800", "decade"),
        ("801", "year"),
        ("802", "month"),
        ("803", "week"),
        ("804", "day"),
        ("805", "hour"),
    ])?;
    coded::<FaersQualification>(&[
        ("1", "physician"),
        ("2", "pharmacist"),
        ("3", "other_health_professional"),
        ("4", "lawyer"),
        ("5", "consumer"),
    ])?;
    coded::<FaersDrugRole>(&[("1", "suspect"), ("2", "concomitant"), ("3", "interacting")])?;
    coded::<FaersActionTaken>(&[
        ("1", "drug_withdrawn"),
        ("2", "dose_reduced"),
        ("3", "dose_increased"),
        ("4", "dose_not_changed"),
        ("5", "unknown"),
        ("6", "not_applicable"),
    ])?;
    coded::<FaersReactionOutcome>(&[
        ("1", "recovered"),
        ("2", "recovering"),
        ("3", "not_recovered"),
        ("4", "recovered_with_sequelae"),
        ("5", "fatal"),
        ("6", "unknown"),
    ])
}

// Synthetic report heads; no value comes from a real report.
#[test]
fn report_heads_round_trip_and_are_the_reports_without_their_rows() -> Result<(), serde_json::Error>
{
    let faers = json!({"report_id":"000123","report_version":"2","received":{"kind":"date","value":"2024-03-01"},
        "serious":{"meaning":"not_serious","code":"2"},"patient":{"sex":{"meaning":"female","code":"2"},"weight":"60"},
        "reporter":{"qualification":{"meaning":"pharmacist","code":"2"},"country":"US"},"case_event_date":"20240215"});
    assert_eq!(roundtrip::<FaersReportHead>(&faers)?, faers);
    let mut full = faers.clone();
    full["drugs"] = json!([{"product_name":"SYNTHETIC","role":{"meaning":"suspect","code":"1"},
        "action_taken":{"meaning":"unknown","code":"5"}}]);
    full["reactions"] =
        json!([{"term":{"label":"Synthetic reaction"},"outcome":{"meaning":"fatal","code":"5"}}]);
    assert_eq!(roundtrip::<FaersReport>(&full)?, full);
    let report: FaersReport = serde_json::from_value(full)?;
    assert_eq!(serde_json::to_value(report.head)?, faers);

    let maude = json!({"report_id":"000456","report_number":"SYN-1","event_type":"Malfunction",
        "received":{"kind":"date","value":"2024-02-29"},"reported_device_count":"1"});
    assert_eq!(roundtrip::<MaudeReportHead>(&maude)?, maude);
    let mut full = maude.clone();
    full["devices"] =
        json!([{"brand_name":"Synthetic","model_number":"M-1","catalog_number":"C-1"}]);
    full["narrative"] = json!([{"kind_code":"D","text":"Synthetic narrative"}]);
    assert_eq!(roundtrip::<MaudeReport>(&full)?, full);
    let report: MaudeReport = serde_json::from_value(full)?;
    assert_eq!(serde_json::to_value(report.head)?, maude);
    Ok(())
}

// Synthetic identity lines and count buckets; no value comes from a real report.
#[test]
fn report_summaries_and_reaction_counts_round_trip() -> Result<(), serde_json::Error> {
    let faers = json!({"id":"000123","version":"2","serious":{"meaning":"serious","code":"1"},
        "first_received":"20240301"});
    assert_eq!(roundtrip::<AdverseEventReportSummary>(&faers)?, faers);
    let maude = json!({"id":"000456","event_type":"","first_received":"20240229"});
    assert_eq!(roundtrip::<AdverseEventReportSummary>(&maude)?, maude);
    let bare = json!({"id":"000789"});
    assert_eq!(roundtrip::<AdverseEventReportSummary>(&bare)?, bare);
    assert!(roundtrip::<AdverseEventReportSummary>(&json!({"id":"SYN-1"})).is_err());
    assert!(roundtrip::<AdverseEventReportSummary>(&json!({"version":"1"})).is_err());
    let bucket = json!({"term":"Synthetic reaction","count":42});
    assert_eq!(roundtrip::<FaersReactionCount>(&bucket)?, bucket);
    assert!(roundtrip::<FaersReactionCount>(&json!({"term":"Synthetic reaction"})).is_err());
    assert!(
        roundtrip::<FaersReactionCount>(&json!({"term":"Synthetic reaction","count":-1})).is_err()
    );
    Ok(())
}

// Synthetic CDC WONDER cells shaped like a symptom table; the counts are invented.
#[test]
fn vaers_tables_keep_every_cell_attribute_as_text() -> Result<(), serde_json::Error> {
    let row =
        json!({"label":{"l":"Synthetic symptom"},"reports":{"v":"1,234"},"percent":{"v":"12.5"}});
    assert_eq!(roundtrip::<VaersRow>(&row)?, row);
    let notice = json!({"kind":"caveats","text":"Synthetic <b>caveat</b>."});
    assert_eq!(roundtrip::<VaersNotice>(&notice)?, notice);
    let scope = json!({"variable":{"code":"D8.V12","name":"State / Territory"},"value":{"code":"00","label":"The United States"}});
    assert_eq!(roundtrip::<VaersScope>(&scope)?, scope);
    let table = json!({"vaccine":{"code":"MMR","label":"Synthetic vaccine"},"scope":scope,
        "grouping":{"code":"D8.V13-level2"},"dataset":{"vintage":"2024-01-01"},
        "measures":[{"code":"D8.M1"},{"code":"D8.M2"}],"report_total":"9,876",
        "footer":{"label":{"c":"1"},"reports":{"dt":"2,000"},"percent":{"dt":"120.5"}},
        "rows":[row],"notices":[notice]});
    assert_eq!(roundtrip::<VaersTable>(&table)?, table);
    let mut empty = table.clone();
    empty["rows"] = json!([]);
    assert_eq!(
        roundtrip::<VaersTable>(&empty)?,
        empty,
        "an empty table still names its rows"
    );
    Ok(())
}
