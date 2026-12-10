//! Article section records round-trip unchanged: indexing, summaries, citation counts,
//! text-mined concepts, figure captions, supplementary files, PDF links, PMC record versions,
//! variant candidates and matching sentences. Every value here is synthetic.
use biodata::{
    AnnotatedEntity, Article, ArticleCitationCounts, ArticleIdentity, ArticleIndexing,
    ArticlePdfLink, ArticleSentence, ArticleTldr, CitationIntent, FigureCaption, LitVarCandidate,
    OpenAccessStatus, PmcRecordVersion, SupplementFile,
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

const PAPER: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn a_semantic_scholar_paper_id_alone_identifies_an_article() -> Result<(), Failure> {
    let identity: ArticleIdentity = same(&json!({"semantic_scholar_id": PAPER}))?;
    assert_eq!(
        identity.semantic_scholar_id().map(ToString::to_string),
        Some(PAPER.to_owned())
    );
    same::<Article>(&json!({"semantic_scholar_id": PAPER, "authors": []}))?;
    assert!(serde_json::from_value::<ArticleIdentity>(json!({})).is_err());
    Ok(())
}

#[test]
fn indexing_summary_and_counts_round_trip() -> Result<(), Failure> {
    same::<ArticleIndexing>(&json!({
        "mesh": [{
            "descriptor": "Synthetic topic", "major": true,
            "qualifiers": [{"name": "Synthetic qualifier", "major": false}]
        }],
        "keywords": ["synthetic keyword"],
        "affiliations": ["Synthetic Institute, Synthetic City"],
        "orcids": ["0000-0002-1825-0097"]
    }))?;
    same::<ArticleTldr>(&json!({
        "text": "A synthetic paper reports a synthetic finding.",
        "model": "synthetic-model@1.0",
        "machine_written": true,
        "cited_by": 12,
        "influential_cited_by": 3
    }))?;
    same::<ArticleCitationCounts>(&json!({
        "cited_by": 40, "cited_by_clinical": 2, "references": 31, "rcr": 1.5
    }))?;
    Ok(())
}

#[test]
fn text_mined_concepts_round_trip_by_kind() -> Result<(), Failure> {
    same::<AnnotatedEntity>(&json!({
        "kind": "variant", "name": "p.V600E", "count": 4, "hgvs": "p.V600E", "rsid": "rs113488022"
    }))?;
    same::<AnnotatedEntity>(&json!({
        "kind": "cell-line", "name": "Synthetic cell line", "count": 1, "identifier": "CVCL:0000"
    }))?;
    assert!(
        serde_json::from_value::<AnnotatedEntity>(json!({"kind": "organ", "count": 1})).is_err(),
        "a concept category outside the list is not read as a listed one"
    );
    Ok(())
}

#[test]
fn figures_files_and_record_versions_round_trip() -> Result<(), Failure> {
    same::<FigureCaption>(&json!({"label": "Figure 1", "caption": "Synthetic caption."}))?;
    same::<SupplementFile>(&json!({
        "name": "synthetic_table_s1.xlsx", "kind": "xlsx", "label": "Table S1",
        "caption": "Synthetic supplementary table."
    }))?;
    same::<SupplementFile>(&json!({"name": "synthetic.bin", "kind": "other"}))?;
    same::<PmcRecordVersion>(&json!({"processing_version": 2, "manuscript": false}))?;
    Ok(())
}

#[test]
fn a_pdf_link_keeps_an_access_category_outside_the_list() -> Result<(), Failure> {
    let listed: ArticlePdfLink = same(&json!({
        "url": "https://example.org/synthetic.pdf", "status": "green", "license": "cc_by"
    }))?;
    assert_eq!(listed.status, Some(OpenAccessStatus::Green));
    let unlisted: ArticlePdfLink = same(&json!({
        "url": "https://example.org/synthetic.pdf", "unlisted_status": "DIAMOND", "license": "other"
    }))?;
    assert_eq!(unlisted.status, None);
    assert_eq!(
        unlisted.unlisted_status.as_ref().map(|s| s.as_str()),
        Some("DIAMOND")
    );
    Ok(())
}

#[test]
fn search_candidates_and_sentences_round_trip() -> Result<(), Failure> {
    same::<LitVarCandidate>(&json!({
        "rsid": "rs113488022", "gene": ["BRAF"], "name": "p.V600E", "count": 25
    }))?;
    same::<ArticleSentence>(&json!({
        "license": "cc_by", "section": "RESULTS", "text": "A synthetic sentence."
    }))?;
    assert_eq!(
        serde_json::from_value::<CitationIntent>(json!("methodology"))?,
        CitationIntent::Methodology
    );
    Ok(())
}
