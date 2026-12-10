# 0032 — crate-carries-published-schemas

Status: COMPLETE.
Landed: 552588ceede84d26f8251a0a14be7a5f89aa3b3f

## Outcome

With the `schema` feature, `biodata::schema::published()` returns each published `(id, document)` pair, byte-identical to the files under `schemas/`.

## Why

BioMCP serves 83 `biodata.*` schema documents and today generates its own copies, 40 of which differ in text from the files published here under the same ID. BioMCP will serve these documents from this crate instead (BioMCP ticket 1438), so one ID names one document. First step of finishing the move of BioMCP's content types into BioData (Ian, 2026-12-03 and 2026-12-09).

## Starts from

- Starts from: `schemas/ids.json`, `crates/biodata/tests/schema_ids.rs`, the `check-public-schemas` Make target, and how the `schema` feature is declared.

## Keeps

- Keeps: every existing ID and document; no existing type or layout changes. The change only adds, so it lands with a notice to consumers.

## Proof

- Proof: a test that compares each returned document with its file and fails when a file is missing from the list or the list names a missing file; `make gate`.

## Notes

- The crate folder carries its own copy of the documents and their list (`crates/biodata/schemas/`), because a vendored or packaged crate holds only that folder. `make update-schemas` writes both copies and `check-public-schemas` fails when either is stale; `check-crate-alone` in `make gate` packages the crate and builds the packaged copy with every feature.
- Limit: the repository holds each document twice, about 3 MB more, and a consumer's binary that enables `schema` embeds all of them.