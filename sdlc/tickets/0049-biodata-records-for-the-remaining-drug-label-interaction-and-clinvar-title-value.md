# 0049 — BioData records for the remaining drug label, interaction and ClinVar title values

Status: COMPLETE.
Landed: 88f8a3d8c61e2efb4cffc3386725b5adeb109dc5

## Outcome

BioData has records for the publisher-stated drug label, drug interaction and ClinVar title values that BioMCP still holds itself: a label heading as the label prints it, the label's own recent major changes lines and section headings, DDInter's interaction level as published, ClinVar's own variation title, and the kind (brand or research code) of a drug record's other names. Each is reused from an existing BioData record where one fits; a new record is made only where none fits.

## Why

The core pair (BioMCP ticket 1452) empties BioMCP's family L and family J pending lists: values a publisher states belong in BioData, and the 1.0 release needs zero allow-list entries. The drug-name kind lets BioMCP's abbreviation rule tell a brand from an abbreviation (core ticket 1473 found that adapters flatten every name into `alternate_names`).

## Starts from

- Starts from: `DrugLabelSection`, `DrugLabelReference` and `DrugRecordDetails` in `src/drug/`; `Variant` in `src/variant/model.rs`; `DrugInteractionClaim` in `src/drug/interaction.rs`; unknown publisher values are kept, never refused.

## Keeps

- Keeps: every existing BioData schema's major version unless its shape changes (then /N+1); synthetic test values only.

## Proof

- Proof: one record or field per listed value with a synthetic sample; `make gate`.

## Changes

- New records, each because no existing record fits: `DrugLabelHeading` (`src/drug/label.rs`), one heading as the label prints it, which BioMCP's label text and ambiguous-subsection answer hold; `DrugLabelPassage` (same file), the subsection heading above a passage, which the label may not name, for BioMCP's label-version match; `DrugLabelOutline` (same file), the label's own recent major changes lines and section headings; `DrugInteractionLevel` (`src/drug/interaction.rs`), an interaction level as the source publishes it; `ClinvarVariationTitle` (`src/variant/statement/assertion.rs`), ClinVar's own variation title, absent when ClinVar gives none. Fields BioMCP's replies state as optional stay optional here, so its reply schemas keep their types. `DrugLabelSection` and `DrugLabelReference` hold a section's text and a label's identity, not a heading alone or the label's outline; `DrugInteractionClaim` is a whole pair; `Variant` sits under BioMCP's `identity` key, so a title there would move BioMCP's `label` key.
- `DrugRecordDetails` gains `brand_names` and `code_names`, the names the record types as brand or research code, and its four name lists now partition the record's names: each name appears once, as official, else brand, else code, else among `alternate_names` (PM, question 1324: repeating names grew drug cards past their byte budgets). Its schema ID rises to `biodata.drug-record-details/2`. JSON is unchanged when a record types no name.
- A release on BioMCP's drug row pages uses the existing `SourceRelease`, unchanged: its `version` holds only a release number the publisher states. A content digest BioMCP computes for a file the publisher does not number (DDInter's `sha256:` revision) is BioMCP's own value and stays out of it (review). `DrugLabelOutline.sections` says a search of the label may keep only the sections that matched.
- Each new record has a synthetic witness, a schema-ID group entry, a round-trip test and a reconciliation row; schemas and TypeScript bindings are regenerated.

## Report

Gate: job 689 passed on c27dca7 (`relay ticket check`); job 227 ran `make gate` on the regenerated tree. BioMCP ticket 1452 pairs with it, pinned to this tip. Review: the `SourceRelease.version` description edit was reverted, since a digest BioMCP computes is not a publisher value; the `code_names` description no longer depends on field order, which the schema sorts; round-trip samples keep each name in one list.