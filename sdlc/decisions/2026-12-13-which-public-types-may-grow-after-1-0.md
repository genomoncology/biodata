# Which public BioData types may grow after 1.0

Date: 2026-12-13. Ticket 0066. Proposed by the developer and approved as written by BioData's PM on 2026-12-13.

## Ruling

Every public type is growable, frozen or an extension point. A growable type may gain optional fields in place after 1.0. A frozen type never changes shape; it grows only through a new sibling type with its own schema ID. An extension point is an enum that will gain members.

**From when (BioData's PM, 2026-12-30):** these rules bind from the first release on. Until then a frozen type may still change, by a ticket with a type review, if everything it reads today gives the same value and the same JSON. Tickets 0107 and 0109 do so for `TranscriptConsequence` and `Region`.

## Growable records

Every publisher-content record declared with the growable arm of `object_record!`. Explicitly frozen records use its `frozen` arm. That includes `Statement`, `Variant`, `VariantAssertion`, `AssertionDetail`, `SourceReference`, `AssertionObservation`, the CIViC records, `UncheckedRepresentation`, `PublisherRecord`, `Attribution`, `Concept`, `Term`, and the trial, article, drug, gene, disease, phenotype, pathway, protein, cell line, study, diagnostic, adverse event, GWAS and PGx records.

A growable record is `#[non_exhaustive]`. It implements `Default` when every field can be omitted, and otherwise has `new` taking its required fields. Fields with a wire default use that default. Optional fields stay public and are set by assignment after construction. Code outside the crate matches it with `..`.

## Frozen types

Checked values and records that carry an invariant:

- identifiers and accessions: `Pmid`, `Pmcid`, `Doi`, `HgncId`, `NcbiGeneId`, `Accession`, `AccessionBase`, `TranscriptReference`, `TranscriptId`, the `VariantId` family, and the ClinVar and ClinGen IDs;
- coordinates: `Position1`, `Span0`, `UncertainSpan0`, `Bound`, `GenomicInterval`, `Allele`, `SequenceLocation`, `vcf::Site`;
- notations: `Expression`, `HgvsText`, and the `hgvs`, `iscn` and `alteration` values;
- `Representation`, `ProteinSite`, `Region`, `GeneRef`, `TranscriptConsequence`, `Parsed`, `Outcome`, `Refusal`, `Text`, `SourceText`, `Markdown`, `FiniteNumber`, `WithUnit`, `PublisherDate` and `PartialDate`.

Frozen enums: `Strand`, `Base`, `Molecule`, `RefSeqPrefix`, `EnsemblFeature` and `LrgPart`.

## Extension points

These enums are `#[non_exhaustive]`:

- `Coding`, for new systems;
- `Category`, the `Subject` and `VariantRef` levels, and `AlterationKind` and its change enums;
- every refusal code enum (`Code`, `HgvsCode`, `NaCode`, `ProteinCode`, `AlterationCode`, `IscnCode`, `AccessionCode`, `Error`), since codes keep being added;
- `ExpressionSyntax`, and `Build` (already);
- every `wire_enum!` marked `x-enum-open`, such as `Proposition` and `Direction`;
- every `native_enum!`. It already keeps an unknown publisher value on the wire, and `#[non_exhaustive]` makes a new known value non-breaking in Rust.

A closed `wire_enum!` without `x-enum-open` stays exhaustive.

## Document identity and mixed versions

A BioData document is identified by its schema ID, the BioData revision that produced it, and the SHA-256 digest of its JSON bytes. A schema's number goes up only when an older reader could misread a record or generated types would break; refusing a new word in a list, a new kind in a tagged choice, or dropping a non-reversing optional field isn't a misreading. Checked against every commit consumers pin, a schema goes up at most once between joint moves, and consumers still move together on a common pin as 2026-11-11-consumers-build-changes-and-pin-commits rules.

## Proof

A consumer-style test builds and matches each growable record through `Default` or `new`, without struct literals.

## Reason

The 1.0 cross-project review found that adding one optional field broke a consumer's Rust code in 29 places across 20 files, though the JSON stayed compatible. Without these rules, every later addition after 1.0 is a breaking change.
