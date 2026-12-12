# 0048 — BioData records for the remaining publisher-stated article values

Status: COMPLETE.
Landed: bfb1264b4e331314febecb0475e2ff0627beddaf

## Outcome

BioData has records for the publisher-stated article values that BioMCP still holds itself: open-access, influential and citation-count indicators, Semantic Scholar venue, year and citation counts, citing sentences, LitVar record IDs, JATS body text with titles, headings and article and reference IDs, supplement sheet names and cells, and the article's indexing terms. Each is reused from an existing BioData record where one fits, with no duplicate records.

## Why

Family N's first move (ticket 0046 and its core pair) left 32 publisher-value fields on BioMCP's pending list: values a publisher states belong in BioData, and the 1.0 release needs zero allow-list entries.

## Starts from

- Starts from: the 32 fields named in the core pair's handoff; BioData's article records added by 0046 (`ArticleIdentity`, `ArticleCitation` and the rest); unknown publisher values are kept, never refused.

## Keeps

- Keeps: every existing BioData schema's major version unless its shape changes (then /N+1); synthetic test values only.

## Proof

- Proof: one record or field per listed value with a sample from each source's saved reply; `make gate`.

## Report

New records and values, each with a schema ID, a schema ID test case, an object witness and a synthetic round trip in `crates/biodata/tests/values_article_values.rs`:

- Search rows: `ArticleAccess` (an archive's open-access flag and stated license) and `CitationClassification` (a citation's intents, any reason outside the listed intents kept as text in `unlisted_intents`, and its influential flag; absent is not false). A row's iCite count reuses `ArticleCitationCounts`, which with `FiniteNumber` now implements `Eq`, so the consumer row keeps its equality.
- Citing passages: `CitationContext`, the passage unchanged as the index supplies it, so a consumer's offsets into it stay exact.
- `LitVarId`: `litvar@` and a non-empty key without trailing whitespace or unsafe controls; anything else is refused with the article ID code.
- `Affiliation`: checked text for one affiliation, so a consumer can cap a list of them and still hold BioData values.
- Full-text body: `ArticleFrontMatter` (title and typed identifiers), `ArticleReference` (a reference list entry's own label, PMID and DOI), `ArticleParagraph`, `ArticleBodyBlock` (a block's plain text, Markdown, cited labels and paragraphs), `ArticleBodyPart` with `ArticleBodyPartKind` (section or table), `ArticleBodyContext` (headings above body text and a table's caption and column headings) and `ArticleBodyExcerpt` (body Markdown with its headings). Paragraph and block text is `SourceText`, so an empty paragraph keeps its place.
- Supplementary spreadsheets: `SupplementSheet` (name and last row number) and `SupplementSheetRow` (optional sheet name, row number and cells, empty cells kept).

No existing schema changed shape, so no major version moved. Samples are synthetic rather than taken from the sources' saved replies, because this repository republishes no provider text.