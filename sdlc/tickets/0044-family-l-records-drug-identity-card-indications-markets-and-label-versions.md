# 0044 — Family L records: drug identity, card, indications, markets and label versions

Status: OPEN.

## Outcome

BioData declares the record types for this family (drug identity, card, indications, markets and label versions), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family L of the move of BioMCP's remaining content types into BioData.

## Scope

BioData half (S): a market authorization summary, a label version record, the date-role vocabulary; `DrugIdentity` gains what `DrugHeader` copies (`version`, `effective_date`, `application_numbers`, `route`). Core half (L): `drug/response.rs`, `drug/indication.rs`, `drug/markets.rs`, `drug/history.rs`. `DrugHeader` is named in 53 files and the drug query module is where the December wrong answers clustered, so the type keeps its name and JSON and only its insides change. JSON: unchanged. Must land alone in its batch half or first, per the plan's rule for a change that spans many routes. Collides with: M on `drug/response.rs` re-exports and `drug/sections.rs`; L lands first and M rebases.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.
