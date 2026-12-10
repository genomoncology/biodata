# 0033 — Family A records: adverse events

Status: OPEN.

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
