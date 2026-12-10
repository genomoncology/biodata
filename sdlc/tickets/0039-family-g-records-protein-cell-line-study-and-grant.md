# 0039 — Family G records: protein, cell line, study and grant

Status: COMPLETE.
Landed: f731e6296cddde5b9103470442d6ba1139d2a214

## Outcome

BioData declares the record types for this family (protein, cell line, study and grant leftovers), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family G of the move of BioMCP's remaining content types into BioData.

## Scope

Outcome: STRING interactions, ChEMBL targets and cell records, cBioPortal sample, mutation, copy-number and structural-variant rows, and NIH grants are BioData records; `CellLineHeader` and `CellLineCard` hold `CellLineIdentity`. BioData half (S): about 13 small types, a new `grant` module. Core half (M): `protein/response.rs`, `cell_line/response.rs`, `study/response.rs`, `study/structural_variants.rs`, `response/recurrence.rs` (`RecurrenceStudy`), `response/grant.rs`; adapters `string_db`, `chembl`, `cellosaurus`, `cbioportal`, `nih_reporter`. JSON: unchanged. Collides with: nothing.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.

## Notes

- Records added: `ProteinInteraction`, `InteractionEvidence`, `ProteinChemblTarget` (`protein/interaction.rs`); `CellLineChemblRecord` (`cell_line/chembl.rs`); `SourceRelease` (`source_release.rs`); `StudySample`, `StudyMutation`, `StudyMutationAllele`, `StudyStructuralVariant`, `StudyCopyNumberCounts` (`study/rows.rs`); `Grant`, `GrantInstitute`, `GrantOrganization`, `GrantInvestigator` (new `grant` module). Fourteen in all.
- Field names stay as BioMCP publishes them. The cBioPortal rows keep snake case, unlike the camel-case study metadata records. STRING scores use `FiniteNumber`, as other BioData scores do.
- BioMCP's cell line header and card hold `CellLineIdentity`, and its recurrence study holds `Study`. BioData does not hold a second record for either (review of the first handoff). Decision 4 lets BioMCP's reply JSON change before 1.0, so the reply carries complete species and disease lists.
- The publisher release is `SourceRelease`, not a cell line record, because Cellosaurus and ChEMBL both state one. `Attribution` has a different shape from `{version, updated}`.
- `StudyMutationAllele` is the genomic allele BioMCP reads for page-local recurrence counts; it is not in BioMCP's replies.