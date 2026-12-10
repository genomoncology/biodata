# 0038 — Family F records: disease, phenotype and pathway

Status: COMPLETE.
Landed: ff454c30371c90552e9491fd1002b6e17a7209c5

## Outcome

BioData declares the record types for this family (disease, phenotype and pathway leftovers), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family F of the move of BioMCP's remaining content types into BioData.

## Scope

Outcome: SEER sites, Orphanet epidemiology, HPO disease matches, Monarch phenotype matches and pathway search rows are BioData records. BioData half (S): 8 new types across `disease` and `phenotype`. Core half (M): `response/disease.rs`, `disease_hpo.rs`, `phenotype/mod.rs`, `response/pathway.rs`; adapters `seer`, `orphadata`, `hpo`, `monarch`, `mydisease` (3 carriers), `reactome`, `wikipathways`. JSON: unchanged. This completes the disease half of 1396. Collides with: D (see D).

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.

## Notes (developer, 2026-12-10)

- Thirteen plain records: `DiseaseSite`, `DiseaseXref`, `OrphanetPrevalence`, `OrphanetEpidemiology`, `HpoTermMatch`, `HpoGeneLink`, `HpoDiseaseMatch` under `disease/`, and `PhenotypeMatch`, `PhenotypeBestMatch`, `PhenotypeMatchTerm`, `PhenotypeMatchMethod`, `PhenotypeAncestor`, `PhenotypeTermStatus` under `phenotype/`. Fields, names and serialization are BioMCP's as they were, so its replies do not change.
- Beyond the eight the scope counted: `HpoTermMatch` (held by `HpoDiseaseMatch`), `DiseaseXref` (a relation plus the publisher's outbound link), `PhenotypeMatchTerm` and `PhenotypeAncestor` (the existing `PhenotypeHeader` and `PhenotypeHierarchyLink` require fields these rows do not carry), and `PhenotypeTermStatus` (OLS's obsolete flag and named replacements).
- `OrphanetEpidemiology` leaves out the per-export attributions and the reuse notice; BioMCP's wrapper keeps those.
- Pathway search rows need no new record: they are `Pathway` without its description, summaries or references.
- Each record has a synthetic object witness in `tests/object_inputs.rs`, which reads it, writes it back, reads it from the binary layout and refuses a positional array.