# 0048 — BioData records for the remaining publisher-stated article values

Status: OPEN.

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
