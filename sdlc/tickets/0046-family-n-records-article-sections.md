# 0046 — Family N records: article sections

Status: OPEN.

## Outcome

BioData declares the record types for this family (article sections), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family N of the move of BioMCP's remaining content types into BioData.

## Scope

Indexing, TLDR, citation counts, PubTator annotations, figure captions, supplement files, LitVar candidates, LitSense sentences, PDF links, three vocabularies; `ArticleKey` becomes `ArticleIdentity`; `ArticleItem` holds `ArticleCitation`. BioData half (S). Core half (M): `article/indexing.rs`, `response/article.rs`, `article_sections.rs`, `article_text.rs` (`FigureCaption` only), `response/article/pdf.rs`, `supplement.rs`; adapters `pubmed`, `semantic_scholar` (2 carriers), `icite`, `pubtator`, `litvar` (1 carrier), `litsense`, `europepmc`, `pmc_oa`. JSON: unchanged. This completes the article half of 1396. Collides with: nothing.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.
