//! Publisher text a consumer held under a plain field name keeps its JSON as a named value: each
//! value reads and writes the bare string, `Box<str>` values keep the text exactly, checked values
//! hold `Text`, and the two new record shapes keep every stated field. Every value here is
//! synthetic; none comes from a publisher's data.
use biodata::{
    DocumentText, DrugLabelWording, DrugSafetyCommunicationText, GeneMatch, MatchKind,
    NciTrialText, OncokbText, PmaApprovalOrderText, SupplementCellText, SupplementFile,
    SupplementUrl, VariantComponentNote,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn round_trip<T: DeserializeOwned + Serialize>(wire: Value) -> Result<T, serde_json::Error> {
    let value: T = serde_json::from_value(wire.clone())?;
    assert_eq!(
        serde_json::to_value(&value)?,
        wire,
        "every stated field returns"
    );
    Ok(value)
}

macro_rules! round_trips {
    ($($name:ident: $ty:ty => $wire:expr;)*) => {$(
        #[test]
        fn $name() -> Result<(), serde_json::Error> {
            round_trip::<$ty>($wire).map(drop)
        }
    )*};
}

round_trips! {
    drug_label_wording_slice: DrugLabelWording => json!("  Synthetic wording,\n  as printed. ");
    drug_label_wording_excerpt: DrugLabelWording => json!("... a synthetic match in context ...");
    drug_safety_communication_text: DrugSafetyCommunicationText =>
        json!("The synthetic agency is warning that a synthetic drug may cause a synthetic effect.");
    document_text: DocumentText => json!("Synthetic page one.\n\n  Synthetic page two.\u{c}");
    document_text_unread: DocumentText => json!("");
    pma_approval_order_text: PmaApprovalOrderText =>
        json!("Approval for a change to the synthetic device's labeling. ");
    nci_trial_text: NciTrialText => json!(" a synthetic summary fragment\twith a tab ");
    oncokb_text: OncokbText => json!("a synthetic narrative fragment, untrimmed ");
    supplement_cell_text: SupplementCellText => json!("  synthetic cell  ");
    supplement_cell_text_empty: SupplementCellText => json!("");
    supplement_url: SupplementUrl => json!("https://example.org/synthetic/table-s1.csv");
    variant_component_note: VariantComponentNote =>
        json!("Synthetic component values are from an older synthetic release.");
    gene_match: GeneMatch => json!({"kind": "alias", "text": "SYNTH1A"});
    gene_match_band: GeneMatch => json!({"kind": "band", "text": "1p36.33"});
    supplement_file_with_url: SupplementFile => json!({"name": "synthetic.csv", "kind": "csv",
        "label": "Table S1", "url": "https://example.org/synthetic/synthetic.csv"});
    supplement_file_without_url: SupplementFile => json!({"name": "synthetic.csv", "kind": "csv"});
}

#[test]
fn verbatim_values_keep_whitespace_and_empty_text() -> Result<(), serde_json::Error> {
    let slice: DrugLabelWording = round_trip(json!("\n  indented wording  "))?;
    assert_eq!(slice.as_str(), "\n  indented wording  ");
    let unread: DocumentText = round_trip(json!(""))?;
    assert_eq!(unread.as_str(), "");
    assert_eq!(
        NciTrialText::from(String::from(" a ")).to_string(),
        " a ",
        "display is the text as supplied"
    );
    Ok(())
}

#[test]
fn checked_values_hold_text_and_refuse_empty_text() -> Result<(), Box<dyn std::error::Error>> {
    // These held `Text` in the consumer, so they keep its checks: trimmed and nonempty.
    let note: VariantComponentNote = serde_json::from_value(json!("  synthetic caveat "))?;
    assert_eq!(note.as_str(), "synthetic caveat");
    assert_eq!(serde_json::to_value(&note)?, json!("synthetic caveat"));
    assert!(serde_json::from_value::<VariantComponentNote>(json!("  ")).is_err());
    assert!(serde_json::from_value::<DrugSafetyCommunicationText>(json!("")).is_err());
    assert!(serde_json::from_value::<SupplementUrl>(json!("")).is_err());
    let text = biodata::Text::new("Synthetic page")?;
    assert_eq!(
        DrugSafetyCommunicationText::from(text.clone()).text(),
        &text
    );
    Ok(())
}

#[test]
fn a_match_kind_outside_the_list_is_refused_with_its_code() -> Result<(), serde_json::Error> {
    // The kind names which of the record's values matched; a reader sets it, so a kind it does
    // not know is an error, as before the move, never text kept as published.
    let error = serde_json::from_value::<GeneMatch>(json!({"kind": "synthetic_kind", "text": "X"}))
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default();
    assert!(error.contains("gene.match_kind.unknown"), "{error}");
    let alias: GeneMatch = round_trip(json!({"kind": "previous_symbol", "text": "SYNTH0"}))?;
    assert_eq!(alias.kind, MatchKind::PreviousSymbol);
    assert_eq!(alias.text.as_str(), "SYNTH0");
    Ok(())
}

#[test]
fn a_supplement_file_of_another_format_keeps_its_url() -> Result<(), serde_json::Error> {
    // A format outside the named ones is `other`; the address returns unchanged with it.
    let file: SupplementFile = round_trip(json!({"name": "synthetic.sav", "kind": "other",
        "url": "https://example.org/synthetic/synthetic.sav"}))?;
    assert_eq!(
        file.url.as_ref().map(SupplementUrl::as_str),
        Some("https://example.org/synthetic/synthetic.sav")
    );
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn schemas_describe_a_plain_string() {
    let url = schemars::schema_for!(SupplementUrl).to_value();
    assert_eq!(url["type"], "string");
    assert_eq!(url["format"], "uri");
    let wording = schemars::schema_for!(DrugLabelWording).to_value();
    assert_eq!(wording["type"], "string");
    assert!(
        wording["description"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
}
