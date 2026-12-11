# 0046 — Family N records: article sections

Status: COMPLETE.
Landed: b5d6ed0fb5df60619a8d543c76c5c89d20898a0c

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

## Report

New records, each with a schema ID at `/1`, a field description on every field, an object-input witness and a round trip in `crates/biodata/tests/values_article_sections.rs`:

- `article/sections.rs`: `ArticleIndexing` (MeSH headings, keywords, affiliations and ORCIDs; generic over the affiliation list so a consumer may cap it, defaulting to a full list), `ArticleTldr`, `ArticleCitationCounts`, `AnnotatedEntity` and the vocabulary `AnnotationKind`.
- `article/files.rs`: `FigureCaption`, `SupplementFile` with the vocabulary `SupplementFileKind`, and `PmcRecordVersion`.
- `article/search.rs`: `LitVarCandidate`, `ArticleSentence` and the vocabulary `CitationIntent`.

`ArticleIdentity` gains `semantic_scholar_id`, so a paper known only to Semantic Scholar has an identity. That changes the record's shape, so `article-identity` and `article`, which holds it, move to `/2`. BioMCP's PM approved the change on condition that every identifier an agent passes back keeps its spelling; only the JSON shape of BioMCP's row key changes.

A paper's PDF link reuses `AuthorPaperAccess`, the record that already holds Semantic Scholar's `openAccessPdf` object, so BioData keeps one record for it (review, 2026-12-10). Its access category and license are text kept as the source writes them, so a new category or license label never drops the link and is never read as another value; a round trip covers both. An earlier draft added `ArticlePdfLink` with an `OpenAccessStatus` vocabulary; both are gone. The name `AuthorPaperAccess` comes from the author papers family and reads oddly on an article; renaming it (for example to `PaperAccess`) would change its schema ID, so it is left for the PM to decide. An annotation kind outside the vocabulary is refused, because the consumer reads only the six listed kinds as a scope filter.

`scripts/check-schema-compatibility.py` gains the concrete comparison `ArticleIndexing<Box<[biodata::Text]>>` that a public generic schema needs. Generated schemas and TypeScript come from `make update-schemas` and `make update-typescript`.