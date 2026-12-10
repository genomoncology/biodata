# 0041 — Family I records: civic and oncokb statements

Status: OPEN.

## Outcome

BioData declares the record types for this family (civic and oncokb statements), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family I of the move of BioMCP's remaining content types into BioData.

## Scope

BioData half (M): CIViC profile, member, claim and its four vocabularies; OncoKB variant record and citation, in neutral names, with no OncoKB data in fixtures (decision 4). Core half (L): `response/variant_civic.rs`, `civic_vocabulary.rs`, `variant_oncokb.rs`, `drug/civic.rs` (`DrugCivicProfile`, `DrugCivicMember` reuse the moved types); adapters `civic`, `oncokb`. JSON: unchanged. L because CIViC claims feed both the variant and drug routes and two paging paths. Collides with: L and M on the `drug/` folder (I owns `drug/civic.rs` only).

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.
