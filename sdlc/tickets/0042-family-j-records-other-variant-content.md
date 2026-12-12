# 0042 — Family J records: other variant content

Status: COMPLETE.
Landed: f4f8ecdc58e68cbf1615c56dbe769fc69106d881

## Outcome

BioData declares the record types for this family (other variant content), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family J of the move of BioMCP's remaining content types into BioData.

## Scope

Hotspots, COSMIC record, predictor context, AlphaGenome (12 types and 6 vocabularies), transcript rows. BioData half (S). Core half (M): `response/variant_hotspots.rs`, `predictor.rs`, `response/alphagenome*.rs`, `response/variant.rs`; adapters `hotspots`, `myvariant`, `alphagenome`. JSON: `CosmicCoordinates`, `AlphaGenomeVariant` and `AlphaGenomeInterval` become BioData's interval and site shapes (field names change: `start`/`end` to BioData's `span`); otherwise unchanged. Collides with: nothing.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.

## Notes (developer, 2026-12-10)

- New records under `src/variant/`: `HotspotRecord` and `HotspotAlternate` (`hotspot.rs`), `CosmicRecord` (`cosmic.rs`, a shape only; every fixture value is synthetic), `PredictorContext` (`predictor.rs`), `VariantTranscript` (`transcript_annotation.rs`), and `AlphaGenomeOntology`, `AlphaGenomeBiosample`, `AlphaGenomeTrack`, `AlphaGenomeGene`, `AlphaGenomeValue`, `AlphaGenomeScalar` with the six vocabularies `AlphaGenomeStrand`, `AlphaGenomeOntologyType`, `AlphaGenomeBiosampleType`, `AlphaGenomeEndedness`, `AlphaGenomeDataType` and `AlphaGenomeNonfiniteKind` (`alphagenome.rs`, `alphagenome/vocabulary.rs`).
- What BioMCP assigns stays in BioMCP's wrappers: hotspot membership, the COSMIC identity class and the aggregator record key, the transcript match flag and the source.
- `CosmicRecord.hg19` is a `GenomicInterval` (GRCh37, zero-based half-open), as the plan names; BioMCP converts the carried one-based start and end.
- AlphaGenome's requested variant and interval need no new record: `vcf::Site` gains JSON reading and writing and a schema (`VcfSite`, alternates spelled as VCF writes them), and the interval is a `GenomicInterval`.
- A vocabulary number AlphaGenome sends outside its list is kept, as a 64-bit integer (BioMCP's reply schema contract has no 32-bit format), in `unlisted_type`, `unlisted_strand` or `unlisted_endedness` while the typed field stays empty, so a new publisher value never drops a track or gene. The track strand becomes optional for that reason. An ontology term whose vocabulary number is outside the list is kept on the track as `unlisted_ontology_namespace` and `unlisted_ontology_id`, so `AlphaGenomeOntology` keeps a required vocabulary, as BioMCP's identifier rule (every `x-identifier` object requires `namespace` and `id`) asks.
- AlphaGenome publisher text fields are `Box<str>` and the track's nonzero mean is a `FiniteNumber`; JSON is unchanged.