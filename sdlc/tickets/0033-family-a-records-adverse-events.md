# 0033 — Family A records: adverse events

Status: COMPLETE.
Landed: 8689f51d4145bae0ee5a4480c534b3b761c769eb

## Outcome

BioData declares the record types for this family (adverse events and vaers), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family A of the move of BioMCP's remaining content types into BioData.

## Scope

Outcome: FAERS and MAUDE replies carry BioData's `FaersDrug`, `FaersReaction`, `MaudeDevice`, `MaudeNarrative` and report heads, VAERS replies carry a BioData count table, and no `_label` field remains. BioData half (S): type the patient sex, age unit, reporter qualification, drug role, action taken and reaction outcome codes as `FaersSeriousness` was typed (native code kept); split a report head from `FaersReport` and `MaudeReport` so a card can hold it without the row lists; add `adverse_event::vaers` (4 types; cells stay text maps). Core half (M): `adverse_event/response.rs`, `adverse_event/response/rows.rs`, `adverse_event/vaers.rs`; `crates/biomcp-query/src/adverse_event_maude/rows.rs`; adapters `faers`, `maude`, `vaers`. JSON changes: the seven `_label` fields are replaced by BioData's typed code objects; `model` and `catalog` become `model_number` and `catalog_number`; narrative rows gain `kind_code`. Everything else keeps its name. This completes 1394's written outcome. Collides with: nothing in this wave.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.

## Notes from the build

- Seven FAERS codes are code and meaning pairs, read like `FaersSeriousnessFlag`: `FaersSerious` (report-level `serious`), `FaersSex`, `FaersAgeUnit`, `FaersQualification`, `FaersDrugRole`, `FaersActionTaken` and `FaersReactionOutcome`, each with a `...Meaning` vocabulary that ends in `unrecognized`. The meanings and their descriptions follow openFDA's drug event field reference. `FaersAgeUnit` changes from a code enum to the pair, so an off-list unit keeps its code.
- `FaersReportHead` and `MaudeReportHead` are the reports without their row lists; `FaersReport` and `MaudeReport` flatten them, so their JSON and schemas keep the same properties. `FaersReportHead` gains `case_event_date` (`patient.summary.narrativeincludeclinical`), which the consumer used to carry beside the record.
- A changed shape gets a new schema version (PM ruling after review). `FaersAgeUnit` and every existing record whose JSON changed with it move to version 2: `biodata.faers-age-unit/2`, `biodata.with-unit-finite-number-faers-age-unit/2`, `biodata.faers-patient/2`, `biodata.faers-reporter/2`, `biodata.faers-drug/2`, `biodata.faers-reaction/2` and `biodata.faers-report/2`. The MAUDE records and `FaersSeriousness` keep version 1; their JSON is unchanged.
- `AdverseEventReportSummary` is the identity line a consumer repeats on each search row and section page: `id`, `version`, `serious`, `event_type` and `first_received`, under those names (PM ruling on question 460). `first_received` stays the source's text, as search rows show it.
- `FaersReactionCount` is one `term` and `count` bucket from an openFDA count reply (PM ruling: count reply terms are publisher content).
- CDC WONDER VAERS tables: `VaersTable`, `VaersRow`, `VaersScope`, `VaersNotice`, with cells as `VaersCell` text maps.
- Tests: `values_adverse_event_records.rs` round-trips every new record from synthetic values, including the summary and the count bucket; the recorded FAERS fixture is unchanged and its test converts the `serious` code.