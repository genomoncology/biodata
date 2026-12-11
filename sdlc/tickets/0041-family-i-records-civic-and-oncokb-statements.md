# 0041 — Family I records: civic and oncokb statements

Status: COMPLETE.
Landed: b35626a941c51076a4b3d59b1cb7d150281c0ece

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

## Report

Added 16 public types, every field described, each with a schema ID (`make update-schemas`), TypeScript (`make update-typescript`), an object witness, a `schema_ids.rs` entry, a reconciliation row and a line in the neutral-types note.

- `variant/statement/civic.rs`: `CivicProfile` (record, name, raw expression, subject, complex flag, members; no claims, so the drug route and the variant route hold the same record), `CivicProfileName`, `CivicMember` (gains `reference_build`, which the drug route's member added, so BioMCP's `DrugCivicMember` goes), `CivicStatement`, `CivicCommonStatement` (flattens `Statement`), `CivicNativeClaim`, `CivicTherapy`, and the `CivicStatus`, `CivicKind`, `CivicSignificance` and `CivicFeatureType` vocabularies. Each vocabulary keeps a value CIViC adds later as published; `CivicFeatureType` was a closed list in BioMCP and is now open too.
- `variant/statement/record.rs`: `PublisherRecord` (namespace, identifier, link), the shape of BioMCP's own `SourceRecord`, which CIViC profiles, members and claims carry. BioMCP keeps `SourceRecord` for problems and headers (its closing ticket can make it a re-export).
- `variant/statement/curated.rs`, neutral names, shapes only, no OncoKB data anywhere: `CuratedVariant` (resolved gene and alteration, release, curation flags), `CuratedImplication`, `TextCitation`, `DrugConcept`.
- Reused, not duplicated: `CivicCondition` and OncoKB's tumor concept were `DiseaseConcept` field for field, so both use it; `Statement`, `Term`, `Attribution`, `Pmid`, `Curie`, `VariantRef` and `Identifier` as before. Family D's `CivicGene` and OncoKB gene records are untouched.
- Left in BioMCP as wrappers, because BioMCP adds them: the allele match class, claim pages and counts of BioMCP's own query, the OncoKB request echo, and the OncoKB narrative text windows with their field names and positions.

Proof: `crates/biodata/tests/values_civic_curated_contracts.rs` round-trips every record from synthetic values and checks that an unlisted CIViC status, kind, significance and feature type are kept, and that each claim type reads only its own vocabulary.