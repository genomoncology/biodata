# 0034 — Family B records: diagnostics

Status: OPEN.

## Outcome

BioData declares the record types for this family (diagnostics), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family B of the move of BioMCP's remaining content types into BioData.

## Scope

Outcome: GTR, PMA, 510(k), device-recall and companion-diagnostic replies are BioData records in BioMCP wrappers. BioData half (M): rename `GtrTestVersion`'s native field names to BioData's own (decision 2) and add laboratory address, certifications, directors and URLs; add a 510(k) clearance record, a device recall record; keep `DeviceSubmission`. This renames existing fields, so BioData's PM orders it (the second consumer is unlikely to use it; confirm). Core half (M): `response/diagnostic.rs`, `device_recall.rs`, `diagnostic_companion.rs`, `gtr_relations.rs`; adapters `gtr`, `fda_pma`, `fda_510k`, `fda_device_recall`, `fda_cdx`. JSON: unchanged if decision 2 is taken as recommended. Collides with: nothing.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.
