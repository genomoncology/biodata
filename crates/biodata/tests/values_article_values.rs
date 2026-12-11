//! The remaining publisher-stated article values round-trip unchanged: a paper's access and
//! citation classification, citing passages, LitVar record IDs, affiliations, full-text body
//! records and supplementary spreadsheet rows. Every value here is synthetic.
use biodata::{
    Affiliation, ArticleAccess, ArticleBodyBlock, ArticleBodyContext, ArticleBodyExcerpt,
    ArticleBodyPart, ArticleBodyPartKind, ArticleFrontMatter, ArticleParagraph, ArticleReference,
    CitationClassification, CitationContext, CitationIntent, LitVarId, SupplementSheet,
    SupplementSheetRow,
};
use serde_json::{Value, json};

type Failure = Box<dyn std::error::Error>;

/// Parse the value as `T`, write it back, and require the same JSON.
fn same<T: serde::Serialize + serde::de::DeserializeOwned>(value: &Value) -> Result<T, Failure> {
    let read = serde_json::from_value::<T>(value.clone())?;
    let written = serde_json::to_value(&read)?;
    assert_eq!(&written, value, "the record writes back what it read");
    Ok(read)
}

#[test]
fn access_and_citation_classification_round_trip() -> Result<(), Failure> {
    let access: ArticleAccess = same(&json!({"open_access": false, "license": "cc_by_nc"}))?;
    assert_eq!(access.open_access, Some(false));
    same::<ArticleAccess>(&json!({}))?;
    let cited: CitationClassification = same(&json!({
        "intents": ["background", "methodology"],
        "influential": true
    }))?;
    assert_eq!(
        cited.intents.as_deref(),
        Some(&[CitationIntent::Background, CitationIntent::Methodology][..])
    );
    // A reason outside the listed intents is kept as the index spells it.
    let unlisted: CitationClassification = same(&json!({
        "intents": ["result"],
        "unlisted_intents": ["synthetic-extension"]
    }))?;
    assert_eq!(unlisted.unlisted_intents.len(), 1);
    assert_eq!(unlisted.unlisted_intents[0].as_str(), "synthetic-extension");
    // Absent influence is not false, and absent intents are not an empty list.
    let unknown: CitationClassification = same(&json!({}))?;
    assert_eq!(unknown, CitationClassification::default());
    Ok(())
}

#[test]
fn citing_passages_and_affiliations_keep_their_text() -> Result<(), Failure> {
    let passage: CitationContext = same(&json!("  as synthetic work showed [1] "))?;
    assert_eq!(passage.as_str(), "  as synthetic work showed [1] ");
    let affiliation: Affiliation = same(&json!("Synthetic Institute, Synthetic City"))?;
    assert_eq!(affiliation.as_str(), "Synthetic Institute, Synthetic City");
    assert!(serde_json::from_value::<Affiliation>(json!("  ")).is_err());
    Ok(())
}

#[test]
fn litvar_ids_keep_the_record_key_and_refuse_other_spellings() -> Result<(), Failure> {
    for id in ["litvar@rs0000001##", "litvar@#0000#p.A1T"] {
        let parsed: LitVarId = same(&json!(id))?;
        assert_eq!(parsed.as_str(), id);
    }
    for bad in [
        "litvar@",
        "rs0000001",
        "litvar@rs1 ",
        "LITVAR@rs1",
        "litvar@rs\u{7}1",
    ] {
        assert!(bad.parse::<LitVarId>().is_err(), "{bad:?} is refused");
    }
    Ok(())
}

#[test]
fn full_text_front_matter_references_and_paragraphs_round_trip() -> Result<(), Failure> {
    same::<ArticleFrontMatter>(&json!({
        "title": "A synthetic article",
        "identifiers": [
            {"namespace": "pmcid", "id": "PMC0000001"},
            {"namespace": "synthetic-publisher-id", "id": "syn-0001"}
        ]
    }))?;
    let reference: ArticleReference = same(&json!({
        "id": "synthetic-ref1", "pmid": "1", "doi": "10.0000/synthetic.1"
    }))?;
    assert_eq!(reference.id.as_str(), "synthetic-ref1");
    same::<ArticleReference>(&json!({"id": "synthetic-ref2"}))?;
    // A paragraph that renders to no text keeps its place.
    same::<ArticleParagraph>(&json!({"markdown": ""}))?;
    same::<ArticleBodyBlock>(&json!({
        "plain": "Synthetic finding cited twice.",
        "markdown": "Synthetic *finding* cited twice.",
        "references": ["synthetic-ref1", "synthetic-ref2"],
        "paragraphs": [{
            "markdown": "Synthetic *finding* cited twice.",
            "references": ["synthetic-ref1", "synthetic-ref2"]
        }]
    }))?;
    Ok(())
}

#[test]
fn body_parts_context_and_excerpts_round_trip() -> Result<(), Failure> {
    let part: ArticleBodyPart = same(&json!({"title": "Table 1", "kind": "table"}))?;
    assert_eq!(part.kind, ArticleBodyPartKind::Table);
    same::<ArticleBodyPart>(&json!({"kind": "section"}))?;
    assert!(serde_json::from_value::<ArticleBodyPart>(json!({"kind": "figure"})).is_err());
    same::<ArticleBodyContext>(&json!({
        "heading_path": ["Results", "Synthetic cohort"],
        "table_heading": "**Table 1.** Synthetic caption\n\n| Group | Count |\n| --- | --- |"
    }))?;
    same::<ArticleBodyExcerpt>(&json!({
        "markdown": "| Synthetic group | 3 |",
        "heading_path": ["Results"]
    }))?;
    assert!(serde_json::from_value::<ArticleBodyExcerpt>(json!({"markdown": ""})).is_err());
    Ok(())
}

#[test]
fn supplementary_sheets_and_rows_keep_empty_cells() -> Result<(), Failure> {
    same::<SupplementSheet>(&json!({"name": "Synthetic sheet", "rows": 12}))?;
    let row: SupplementSheetRow = same(&json!({
        "sheet": "Synthetic sheet", "row": 4, "cells": ["", "synthetic value", " "]
    }))?;
    assert_eq!(row.cells.len(), 3);
    same::<SupplementSheetRow>(&json!({"row": 1}))?;
    Ok(())
}
