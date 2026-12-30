//! A publisher date BioData cannot read keeps its text. Every value here is synthetic.
use biodata::{PartialDate, PublisherDate, ReportDate, SourceRelease};
use serde_json::json;

#[test]
fn a_readable_date_round_trips_as_today() {
    for text in ["2024", "2024-02", "2024-02-29"] {
        let date = PublisherDate::from_text(text);
        assert_eq!(
            date,
            PublisherDate::Date(text.parse::<PartialDate>().unwrap())
        );
        assert_eq!(date.date(), Some(text.parse().unwrap()));
        assert_eq!(date.source_text(), None);
        assert_eq!(serde_json::to_value(&date).unwrap(), json!(text));
        assert_eq!(
            serde_json::from_value::<PublisherDate>(json!(text)).unwrap(),
            date
        );
    }
}

#[test]
fn an_unreadable_date_keeps_its_text_with_the_unreadable_status() {
    for text in ["Spring 2024", "2023-02-29", "13/2024", "", " 2024 "] {
        let date = PublisherDate::from_text(text);
        assert_eq!(date, PublisherDate::SourceText(text.into()));
        assert_eq!(date.date(), None);
        assert_eq!(date.source_text(), Some(text));
        let wire = json!({"kind": "source_text", "value": text});
        assert_eq!(serde_json::to_value(&date).unwrap(), wire);
        assert_eq!(serde_json::from_value::<PublisherDate>(wire).unwrap(), date);
        // Text that does not read is never taken for a date without its status.
        assert!(serde_json::from_value::<PublisherDate>(json!(text)).is_err());
    }
    assert_eq!(
        PublisherDate::read("Q3 2024", None),
        PublisherDate::SourceText("Q3 2024".into())
    );
    let parsed = PartialDate::new(2024, Some(7), None).unwrap();
    assert_eq!(
        PublisherDate::read("July 2024", Some(parsed)),
        PublisherDate::from(parsed)
    );
}

#[test]
fn an_adverse_event_date_is_the_same_value_and_reads_its_earlier_tagged_form() {
    let date: ReportDate = ReportDate::from_e2b("20240229".into(), Some("102"));
    assert_eq!(date, PublisherDate::from_text("2024-02-29"));
    assert_eq!(serde_json::to_value(&date).unwrap(), json!("2024-02-29"));
    assert_eq!(
        serde_json::from_value::<ReportDate>(json!({"kind": "date", "value": "2024-02-29"}))
            .unwrap(),
        date
    );
    assert!(
        serde_json::from_value::<ReportDate>(json!({"kind": "date", "value": "2024-02-30"}))
            .is_err()
    );
}

#[test]
fn a_record_field_carries_either_form() {
    for (updated, read) in [
        (json!("2026-11"), PublisherDate::from_text("2026-11")),
        (
            json!({"kind": "source_text", "value": "November 2026"}),
            PublisherDate::SourceText("November 2026".into()),
        ),
    ] {
        let wire = json!({"version": "50.0", "updated": updated});
        let release: SourceRelease = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(release.updated, Some(read));
        assert_eq!(serde_json::to_value(&release).unwrap(), wire);
    }
}

#[cfg(feature = "schema")]
#[test]
fn the_schema_admits_both_forms_and_nothing_else() {
    let validator = jsonschema::validator_for(&schemars::schema_for!(PublisherDate).to_value())
        .expect("the publisher date schema compiles");
    for wire in [
        json!("2024"),
        json!("2024-02-29"),
        json!({"kind": "source_text", "value": "Spring 2024"}),
        json!({"kind": "source_text", "value": ""}),
    ] {
        assert!(validator.is_valid(&wire), "{wire}");
        assert!(serde_json::from_value::<PublisherDate>(wire).is_ok());
    }
    for wire in [
        json!("Spring 2024"),
        json!({"kind": "source_text"}),
        json!({"kind": "other", "value": "2024"}),
        json!({"kind": "source_text", "value": "x", "extra": 1}),
        json!(2024),
    ] {
        assert!(!validator.is_valid(&wire), "{wire}");
    }
}

#[test]
fn date_or_timestamp_keeps_written_day_and_refuses_non_dates() {
    for (raw, expected) in [
        ("2024-08-29T17:00:00.000Z", "2024-08-29"),
        ("2024-08-29T23:30:00-05:00", "2024-08-29"),
        ("2024-08-29T00:30:00+05:00", "2024-08-29"),
        ("2017-02-10T00:00:00", "2017-02-10"),
        ("2018-03-30 13:31:56", "2018-03-30"),
        ("2018-10-12T00:00:00.000000Z", "2018-10-12"),
        ("2026-06-04T07:00:00.000Z", "2026-06-04"),
        ("2025-12-19", "2025-12-19"),
        ("2025-12", "2025-12"),
        ("2025", "2025"),
    ] {
        let date = PublisherDate::from_date_or_timestamp(raw);
        assert_eq!(
            date,
            PublisherDate::Date(expected.parse::<PartialDate>().unwrap()),
            "{raw}"
        );
        assert_eq!(
            serde_json::to_value(&date).unwrap(),
            json!(expected),
            "{raw} serializes as {expected}"
        );
    }

    for invalid in [
        "",
        "not a date",
        "Spring 2024",
        " 2024-08-29",
        "2024-08-29 ",
        "2024-08-29T17:00:00.000Z ",
        "2023-02-29T17:00:00.000Z",
        "2024-02-30T00:00:00Z",
        "2024-08-29T24:00:00Z",
        "2024-08-29T17:60:00Z",
        "2024-08-29T17:00:00+24:00",
        "2024-08-29T17:00",
        "2024-08-29T",
        "2024-08-29 garbage",
        "2024-08-29T17:00:00Z extra",
        "2024-08-29  17:00:00",
        "2024-08T00:00:00Z",
    ] {
        let date = PublisherDate::from_date_or_timestamp(invalid);
        assert_eq!(date, PublisherDate::SourceText(invalid.into()), "{invalid}");
        assert_eq!(date.date(), None, "{invalid}");
        assert_eq!(date.source_text(), Some(invalid), "{invalid}");
        assert!(
            serde_json::from_value::<PublisherDate>(json!(invalid)).is_err(),
            "wire must refuse {invalid:?}"
        );
    }
    assert!(
        serde_json::from_value::<PublisherDate>(json!("2024-08-29T17:00:00.000Z")).is_err(),
        "wire keeps day only, not unstripped timestamp"
    );
}
