# 0036 — Family D records: gene sections

Status: COMPLETE.
Landed: e579f085a905adf966044de421d0979cad3f0f3e

## Outcome

BioData declares the record types for this family (gene sections), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family D of the move of BioMCP's remaining content types into BioData.

## Scope

Outcome: ClinGen, GenCC, constraint, expression, OncoKB gene, CIViC gene and withdrawn-gene content are BioData records. BioData half (M): new `gene::annotations`; validity and GenCC records extend `DiseaseAssociation` as the move list says. Core half (M): `response/gene/*.rs`, `response/gene_discovery.rs`, `response/disease_validity.rs` (it embeds the validity and GenCC types); adapters `clingen`, `gencc`, `gnomad` constraint, `hpa`, `oncokb` gene, `civic` gene, `hgnc`. JSON: unchanged. Collides with: C on `crates/biomcp-adapters/src/gnomad/` (different files: `mod.rs` constraint against `variant.rs`); F on nothing if F leaves `disease_validity.rs` to D.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.

## Changes

- `gene::clingen`: `ClinGenDosage` (the gene dosage summary row, with `dosage_date` so BioMCP's reply keeps its field name when it flattens the record), `ClinGenGeneDosage`, `ClinGenActionabilityRow`, `ClinGenActionabilityPair`, `ClinGenRegion`, `ClinGenRegionDosage`.
- `disease::curation`: `ClinGenValidity` and `GenccSubmission`, beside `DiseaseAssociation`. They move as they are (PM decision 10): the shapes are not merged into `DiseaseAssociation`.
- `gene::expression`: `GeneExpression`, `TissueNtpm`, `CancerPtpm`, `RnaAbundance`, `RnaUnit`. `gene::oncokb`: `Oncokb`, `OncokbCard`, `OncokbTranscript`, `OncokbGeneType` (shapes only; every test value is synthetic). `gene::annotations`: `Constraint`, `CivicGene`. `gene::model`: `WithdrawnGene`.
- Field names, types and serialization rules are BioMCP's. Descriptions were reworded where the schema description check found they only restated the field name.
- Kept in BioMCP as wrappers, with the reason recorded in BioMCP's ticket: `ClinGenGene` and `ClinGenActionability` (they hold BioMCP's read outcomes), `GeneHeader` (a search-row projection of `Gene`) and `DiseaseCurationGene` (two BioData identifiers).
- Proof: `crates/biodata/tests/values_gene_section_contracts.rs` round-trips one synthetic value per record; `object_inputs.rs` has a witness per record; `schema_ids.rs` registers each type.