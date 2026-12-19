# 0053 — BioData holds the last publisher values core's closing tickets need

Status: COMPLETE.
Landed: f760b5abbb073c4e82cbf3a7f937f73552562c22

## Outcome

BioData holds the records and values that core's closing tickets C2 to C5 need, as listed under each ticket's "BioData half" in core's `sdlc/records/2026-12-12-closing-classification.md`:
- **C2:** `DrugFdaApplication`, a letter reference, FDA's safety-signal report caveat, and `DrugLabelTableContext`.
- **C3:** a release-date and a release-version value that keep the publisher's text as written, and the two checked timestamp values, moved in with their checks.
- **C4:** `DeviceProductCodeCount`, a `PgxPhenotype` text value, and an optional cover version on `TrialDocument`.
- **C5:** an author-list record and `variant::HgvsNormalization` (normalized and corrected HGVS, the resolved description, the mapping and version rows, transcript fits).

## Why

The 1.0 release has no one-off data models outside BioData, and core's content-type guard must reach zero pending entries. Doing every half in one ticket means BioData lands once and core re-pins once.

## Starts from

The core record named above, which gives each field's source and reasoning. Use existing BioData records where it names them: `Identifier`, `SupplementSheet`, `SupplementSheetRow`, `TrialLocation`, `TrialDocument`, `DrugLabelOutline`.

## Keeps

Existing records unchanged, except the additive optional fields named. Field names match core's reply keys, so core can flatten them without changing JSON. An unknown publisher value is kept as text.

## Proof

One round trip per new record or value, including an unknown-value case where a vocabulary exists. Schemas and TypeScript come from the make targets. The gate.

## Report

Every type below is new, at schema version 1; no existing record changed. Field names, types, optionality and descriptions follow the core fields they replace, so a core wrapper can flatten the record (or hold the value) and keep its reply keys. Flattening may move a key's position within its object, not its name.

- **C2.** `DrugFdaApplication` (`drug/regulatory/fda.rs`): `name` (brand shared by every product), `products`, `latest_submission`, `original_approval`, beside the existing product and submission records; a Drugs@FDA candidate keeps `id` and its identity and flattens this. `DrugFdaLetterReference` (same file): `document_id` and `url`, both optional, for the unavailable-purpose letter. `DrugFdaLetterPurpose` is unchanged: its two fields are required, so flattening the optional reference into it would change its shape. `DrugSafetySignalReport { caution }` (`notices.rs`), which the signals conversion fills with FDA's wording. `DrugLabelTableContext { table_header, table_caption }` (`drug/label.rs`), in the excerpt's key order. `DrugLabelOutline` already holds the label part's two copied fields; nothing new is needed for it.
- **C3.** `SourceReleaseDate` (`source_release.rs`): a release date or month exactly as written, any text, never refused or reformatted, for `data_date` and `release_month`. `SourceReleaseVersion` (same file): checked `Text`, as core's `RegistryVersion` is today. `SourceTimestampValue` and `SourceLocalTimestampValue` (`source_timestamp.rs`) moved with their checks unchanged (RFC 3339, calendar day, month-end leap second; same `date.invalid` refusal), rewritten without slicing for the crate's lints; core's tests for them are carried over. `SourceRecord` uses the existing `Identifier<Text>`.
- **C4.** `DeviceProductCodeCount { product_code, count }` (`diagnostic/device.rs`), as `FaersReactionCount`. `PgxPhenotype` (`pgx/cpic.rs`), CPIC's wording as any text; `CpicRecommendation.phenotypes` is unchanged (additive only). `TrialDocumentCover { version }` (`trial_publications.rs`), beside `TrialDocument` rather than on it, by the PM's answer to question 1572: core's document-text reply holds `document` nested with `version` beside it, so a field on `TrialDocument` would move the key and every other use of `TrialDocument` would advertise a version it never fills. `TrialSiteCount` uses the existing `TrialLocation`.
- **C5.** `AuthorList { authors }` (`author/records.rs`), names as `Text`, as `Article`'s default author list. `HgvsNormalization` (`variant/normalization.rs`): `normalized`, `corrected`, `mappings`, `version`, `hgvs`, `fits`, with `HgvsNormalizationField { field, value }` rows and `HgvsTranscriptFit { hgvs, genomic }`, all `SourceText` as in core. Messages, their counts and the outcome stay with core (class (a)). The supplement sheet uses the existing `SupplementSheet` and `SupplementSheetRow`.
- **Unknown values.** None of the new types has a closed list. The text values keep what the publisher wrote: tests read a release date in an unfamiliar form (with its spacing), an unlisted release version and a later CPIC phenotype back unchanged.
- **Tests.** `tests/values_closing_records.rs`: a round trip per record (filled and empty where fields are optional) and per value, the kept-as-written cases and the two timestamp check tables. `object_inputs.rs` adds a witness per record; `schema_ids.rs` lists every new type. Schemas, `ids.json` and TypeScript come from `make update-schemas` and `make update-typescript`.
- **Tooling.** The schema export's generated example raised its macro recursion limit from 2048 to 4096 (`scripts/check-schema-compatibility.py`): fifteen more types overflowed `schemars::json_schema!` while expanding. It is a compiler expansion limit, not a check. No existing schema file or binding changed.
- **Jobs.** Regeneration job (first regen; found the recursion limit, clippy, reconciliation and TypeScript passed); second regeneration job (regen from the make targets, public schema and TypeScript checks, schema ID, published schema, witness and round-trip tests passed).
