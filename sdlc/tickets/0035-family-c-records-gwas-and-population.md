# 0035 — Family C records: GWAS and population

Status: OPEN.

## Outcome

BioData declares the record types for this family (gwas and population counts), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family C of the move of BioMCP's remaining content types into BioData.

## Scope

Outcome: GWAS associations, studies, loci and ancestries, and gnomAD group counts, are BioData records. BioData half (S): `gwas` module gains 11 types; `variant::population` gains the group count record extending `PopulationFrequency`. Core half (M): `gwas/response.rs`, `response/variant_population.rs` (both the GWAS and gnomAD halves, which is why they are one ticket); adapters `gwas`, `gnomad` (7 carriers). JSON: unchanged. Collides with: nothing, provided ticket I leaves `variant_population.rs` alone.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.
