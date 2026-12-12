# 0040 — Family H records: clinvar and clingen variant assertions

Status: COMPLETE.
Landed: 93c115188dd52814bff46422019569e316f57a3e

## Outcome

BioData declares the record types for this family (clinvar and clingen variant assertions), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family H of the move of BioMCP's remaining content types into BioData.

## Scope

BioData half (M): `variant::statement` gains the assertion record, detail, condition with database and accession, condition relationships, the evidence-repository document and assessments, record kind and domain vocabularies, the included-in relation. Core half (M): `response/variant_assertions.rs`; adapters `clinvar`, `erepo`. JSON: unchanged. Collides with: I on BioData's `variant/statement/` (H and I add separate files).

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.

## Report

- Nine records move from BioMCP's `response/variant_assertions.rs` with their field names unchanged: `VariantAssertion`, `UnmappedAssertion`, `ClinvarIncluded` and `AssertionKind` in `src/variant/statement/assertion.rs`; `AssertionDetail`, `AssertionCondition`, `AssertionConditionRelationship`, `AssertionDocument` and `AssertionAssessment` in `src/variant/statement/assertion_detail.rs`. Family I's files in the same folder are untouched; `statement/mod.rs` and `lib.rs` only gain lines.
- Two fields stay in BioMCP: `matched`, whether a row is the accession the caller asked for, and `outcome_conflict` (moved out of `AssertionAssessment` on review), whether an evidence-repository outcome contradicts its own SEPIO identifier. BioMCP computes both, so BioMCP's row wrapper holds `VariantAssertion` and adds them.
- No existing record already held these fields: `Statement` holds the shared conclusion, and these records hold what ClinVar and ClinGen state that it cannot (native domains, unmapped conclusions, condition database and accession, trait relationships, evidence-repository documents). They reuse `Statement`, `Attribution`, `Concept`, `Curie`, `SourceGeneRef`, `PartialDate`, `Pmid` and `VcvId`.
- `AssertionKind` is closed: the place of a row in the publisher's record (aggregate, condition record, submission, evidence document) decides it, not a publisher spelling. The domain reuses BioData's `ClassificationType` instead of a second vocabulary (review): it is now open, so a type ClinVar adds later keeps its element name (`Unknown`, with a round trip for `SomaticPredispositionClassification`), and its wire values are the `ClinvarClassificationCode` spellings (`germline`, `somatic_clinical_impact`, `oncogenicity`) plus `unclassified`, so its schema moves to `biodata.clinvar-classification-type/2`. `ClinvarClassificationCode` keeps its codes and now refuses an unlisted type. Every publisher wording (classification, review status, relationship type, database name) is free text, so an unknown value is kept as written; the round-trip tests carry unknown wordings and an unknown condition database.
- Methods moved with the records: `VariantAssertion::attribution()` and `AssertionCondition::concept()`, each with a test.
- Proof: `tests/values_variant_assertion_contracts.rs` (one round trip per record, the record scope and classification type vocabularies including an unlisted type, the shared code spelling, and the two methods), object witnesses in `tests/object_inputs.rs`, a `schema_ids.rs` group, nine rows in the reconciliation record's approved additions (`ClassificationType` already has its source row), one line in the neutral-types note. Generated schemas, TypeScript and `published.rs` came from `make update-schemas` and `make update-typescript`.