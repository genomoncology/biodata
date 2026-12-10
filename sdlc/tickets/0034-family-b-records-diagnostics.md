# 0034 — Family B records: diagnostics

Status: COMPLETE.
Landed: 0f8c8ac461ee468b4e7a8b1f0f39fbc07a522b58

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

## Notes

- The second consumer reads no diagnostic record: its main branch names no `GtrTestVersion`, `DeviceSubmission` or companion type, so the GTR rename (PM decision 3) proceeds.
- `GtrTestVersion` now uses the names BioMCP's diagnostic replies show. It flattens `GtrTestHeader` and `GtrTestDetails`, so BioMCP's header and card hold those two records, and keeps the report's other list cells whole. Laboratory address, certifications, directors and links from GTR's XML release are in `GtrTestDetails`.
- `DeviceSubmission` is kept as it is. `DeviceSubmissionHeader` and `DeviceSubmissionMetadata` are its two parts that BioMCP's PMA rows show, with `From<&DeviceSubmission>`; `GtrGeneRow` and `GtrConditionRow` are the relation rows without the test identifier, with `From` the relation records. `GtrConditionRow` has its own `GtrConditionMention`, because a condition taken from the version's list of labels has no MedGen identifier and `GtrConditionReference` requires one.
- Search rows that show part of a record get a short form: `DeviceRecallSummary` and `WhoIvdSummary`. Companion diagnostic rows get `CompanionRowText`, `CompanionBiomarkerText` and `CompanionRowLinks`, the cell text BioMCP's rows state once under one name in both tables; the header-keyed `CompanionIndividualCells` and `CompanionGroupCells` stay.