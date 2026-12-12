//! The last publisher values a consumer held itself keep every stated field through a JSON round
//! trip, and text values keep what the publisher wrote. Every value here is synthetic; none comes
//! from a publisher's data.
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

round_trips! {
    drug_fda_application: biodata::DrugFdaApplication => json!({"name":"SYNTHETIC BRAND",
        "products":[{"product_number":"001","brand_name":"SYNTHETIC BRAND"}],
        "latest_submission":{"date":"2026-01-02","submission_type":"SUPPL","submission_number":"12",
        "status":"AP","submission_class_code":"LABELING"},
        "original_approval":{"date":"2001-01-01","submission_number":"1"}});
    drug_fda_application_without_brand: biodata::DrugFdaApplication => json!({});
    drug_fda_letter_reference: biodata::DrugFdaLetterReference => json!({"document_id":"SYNTH-LTR-1",
        "url":"https://example.org/letters/1.pdf"});
    drug_fda_letter_reference_without_link: biodata::DrugFdaLetterReference => json!({});
    drug_safety_signal_report: biodata::DrugSafetySignalReport => json!({"caution":
        "A synthetic listing does not mean the synthetic agency found a risk."});
    drug_label_table_context: biodata::DrugLabelTableContext => json!({
        "table_header":"Synthetic Reaction | Synthetic Arm (%)","table_caption":"Table 1. Synthetic caption"});
    device_product_code_count: biodata::DeviceProductCodeCount => json!({"product_code":"XXX","count":3});
    trial_document_cover: biodata::TrialDocumentCover => json!({"version":"Synthetic Version 2.0"});
    trial_document_cover_without_version: biodata::TrialDocumentCover => json!({});
    author_list: biodata::AuthorList => json!({"authors":["Synthetic A","Synthetic B","Synthetic A"]});
    hgvs_normalization: biodata::HgvsNormalization => json!({"normalized":"NM_000001.1:c.1del",
        "corrected":"NM_000001.1:c.1del","mappings":[{"field":"synthetic/genomic","value":"NC_000001.11:g.100del"}],
        "version":[{"field":"synthetic_version","value":" 1.0 "}],"hgvs":"NM_000002.1:c.1A>T",
        "fits":[{"hgvs":"NM_000003.1:c.1A>T","genomic":"NC_000001.11:g.100A>T"},{"hgvs":"NM_000004.1:c.4A>T"}]});
    hgvs_normalization_unavailable: biodata::HgvsNormalization => json!({});
    hgvs_normalization_field: biodata::HgvsNormalizationField => json!({"field":"GRCh38","value":""});
    hgvs_transcript_fit: biodata::HgvsTranscriptFit => json!({"hgvs":"NM_000003.1:c.1A>T"});
    hgvs_normalization_message: biodata::HgvsNormalizationMessage => json!("Synthetic warning: reference base differs");
    source_release_date: biodata::SourceReleaseDate => json!("2026-11-30");
    source_release_month: biodata::SourceReleaseDate => json!("November 2026");
    source_release_version: biodata::SourceReleaseVersion => json!("2026-11");
    pgx_phenotype: biodata::PgxPhenotype => json!("Synthetic Metabolizer");
}

#[test]
fn a_release_date_in_an_unfamiliar_form_is_kept_as_written() -> Result<(), serde_json::Error> {
    // A form no parser knows, with its spacing, returns unchanged rather than refused.
    for wire in [
        " Q3 2026 (synthetic, provisional) ",
        "2026/11/30 synthetic",
        "",
    ] {
        let date: biodata::SourceReleaseDate = serde_json::from_value(json!(wire))?;
        assert_eq!(date.as_str(), wire, "the date stays as written");
        assert_eq!(
            serde_json::to_value(&date)?,
            json!(wire),
            "JSON keeps the text"
        );
    }
    Ok(())
}

#[test]
fn a_release_version_is_publisher_text_and_never_empty() -> Result<(), serde_json::Error> {
    let version: biodata::SourceReleaseVersion =
        serde_json::from_value(json!("synthetic release 7b (unlisted form)"))?;
    assert_eq!(
        version.as_str(),
        "synthetic release 7b (unlisted form)",
        "an unfamiliar version is kept"
    );
    assert!(
        serde_json::from_value::<biodata::SourceReleaseVersion>(json!("  ")).is_err(),
        "a blank version is no version"
    );
    Ok(())
}

#[test]
fn a_phenotype_cpic_adds_later_is_kept_as_written() -> Result<(), serde_json::Error> {
    let phenotype: biodata::PgxPhenotype =
        serde_json::from_value(json!("Synthetic Later Phenotype (Provisional)"))?;
    assert_eq!(
        phenotype.as_str(),
        "Synthetic Later Phenotype (Provisional)",
        "the wording returns unchanged"
    );
    Ok(())
}

#[test]
fn a_normalization_message_keeps_its_whitespace_and_may_be_empty() -> Result<(), serde_json::Error>
{
    // A service's message body returns exactly as written, spacing and line breaks included.
    for wire in ["  Synthetic message\n  with a second line  ", ""] {
        let message: biodata::HgvsNormalizationMessage = serde_json::from_value(json!(wire))?;
        assert_eq!(message.as_str(), wire, "the message stays as written");
        assert_eq!(
            serde_json::to_value(&message)?,
            json!(wire),
            "JSON keeps the text"
        );
    }
    Ok(())
}

#[test]
fn source_timestamp_values_check_rfc3339_without_changing_offset_or_precision() {
    use biodata::SourceTimestampValue;
    for native in [
        "2024-05-03T10:00:00+02:00",
        "2024-05-03T10:00:00.000100-04:30",
        "2024-02-29t00:00:00.123456789012z",
        "2024-05-03T10:00:00-00:00",
        "1990-12-31T23:59:60Z",
        "1990-12-31T15:59:60-08:00",
        "1991-01-01T00:59:60+01:00",
    ] {
        let checked: SourceTimestampValue = native.parse().unwrap();
        assert_eq!(checked.as_str(), native, "the text is kept");
        let wire = json!(native);
        assert_eq!(
            serde_json::to_value(&checked).unwrap(),
            wire,
            "JSON keeps the text"
        );
        assert_eq!(
            serde_json::from_value::<SourceTimestampValue>(wire).unwrap(),
            checked,
            "JSON reads back"
        );
    }
    for native in [
        "2024",
        "2024-05-03",
        "2024-05-03T10:00:00",
        "2023-02-29T10:00:00Z",
        "2024-04-31T10:00:00Z",
        "2024-05-03T24:00:00Z",
        "2024-05-03T10:60:00Z",
        "2024-05-03T10:00:61Z",
        "2024-05-03T10:00:60Z",
        "2024-05-03T10:00:00.Z",
        "2024-05-03T10:00:00+24:00",
        "2024-05-03T10:00:00+02:60",
        "2024-05-03T10:00:00+0200",
        "2024-05-03T10:00:00Z\n",
        "2024-05-03T10:00:00.1.2Z",
        "2024-05-03T10:00:00＋02:00",
        "0000-01-01T00:00:00Z",
    ] {
        assert!(native.parse::<SourceTimestampValue>().is_err(), "{native}");
        assert!(
            serde_json::from_value::<SourceTimestampValue>(json!(native)).is_err(),
            "{native}"
        );
    }
}

#[test]
fn local_source_timestamps_keep_precision_without_a_timezone() {
    use biodata::SourceLocalTimestampValue;
    for native in [
        "2020-05-08T17:33:59.756164",
        "2020-05-08T17:33:59",
        "2020-05-08t17:33:60",
    ] {
        let checked: SourceLocalTimestampValue = native.parse().unwrap();
        assert_eq!(checked.as_str(), native, "the text is kept");
        assert_eq!(
            serde_json::from_value::<SourceLocalTimestampValue>(json!(native)).unwrap(),
            checked,
            "JSON reads back"
        );
    }
    for native in [
        "2024-02-30T10:00:00",
        "2024-05-03T24:00:00",
        "2024-05-03T10:00:00.",
        "2024-05-03T10:00",
        "2024-05-03 10:00:00",
        "2024-05-03T10:00:00Z",
        "0000-01-01T00:00:00",
    ] {
        assert!(
            native.parse::<SourceLocalTimestampValue>().is_err(),
            "{native}"
        );
    }
}

#[test]
fn an_impossible_timestamp_day_keeps_the_date_invalid_code() {
    let invalid = "2024-02-30T12:00:00";
    let local = invalid
        .parse::<biodata::SourceLocalTimestampValue>()
        .expect_err("invalid local date");
    let timestamp = format!("{invalid}Z")
        .parse::<biodata::SourceTimestampValue>()
        .expect_err("invalid date");
    assert_eq!(
        local.to_string(),
        "date.invalid",
        "local date error remains stable"
    );
    assert_eq!(
        timestamp.to_string(),
        "date.invalid",
        "date error remains stable"
    );
}
