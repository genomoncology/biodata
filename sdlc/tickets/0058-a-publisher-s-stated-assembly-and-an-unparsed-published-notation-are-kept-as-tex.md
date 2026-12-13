# 0058 — A publisher's stated assembly and an unparsed published notation are kept as text

Status: OPEN.

## Outcome

BioData can hold a reference assembly a publisher names and a published sequence notation BioData cannot parse, each kept exactly as the publisher wrote it, so a consumer never has to drop either.

## Why

A consumer's rule (decided 2026-12-13): a value a publisher states from its own vocabulary that the consumer does not recognise is kept as text; a value the consumer calculates with is refused when it does not parse. The ClinGen Allele Registry names the assembly of each genomic form (`referenceGenome`: `GRCh38`, `GRCh37`, `NCBI36`) and lists GenBank notations such as `CM000679.2:g.…`. `Build` holds only GRCh37 and GRCh38 and is the build a caller selects and maps chromosomes with, so it must stay closed; the publisher's stated assembly needs its own native vocabulary value. `Expression` checks HGVS on RefSeq accessions and refuses the GenBank form, which today leaves the consumer nothing to keep it in.

## Starts from

`crates/biodata/src/reference.rs` (`Build`), the native vocabulary macro in `crates/biodata/src/macros.rs` ("new values are retained unchanged"), `crates/biodata/src/variant/notation.rs` (`Expression`), and the published variant representation records.

## Decisions

- Add a native vocabulary type for a publisher's stated reference assembly, with known values GRCh38, GRCh37 and NCBI36, retaining any other value unchanged. `Build` does not change.
- A published notation that does not parse is kept in a text value that says it was not checked; it never becomes an `Expression`.
- The assembly and the unchecked notation each get a place on the variant representation record.
- Open forms, retaining any unknown value unchanged, for the closed vocabularies the consumer reads from publishers: HGNC locus group and locus type, ClinicalTrials.gov contact role, official role, site status and reference kind, GTR test type, UniProt isoform status, and publication type (PM decision 2026-12-13, from the consumer's classification).
- A general publisher date value that holds a `PartialDate` when the text parses and keeps the text when it does not, so any record can use it; the adverse-event `ReportDate` already has this shape, so generalise it or build on it rather than adding a second form.
- Known values serialise exactly as today, so the JSON of existing records does not change for any value BioData already knows. Prefer forms that keep existing Rust APIs; if a change breaks one, say which in the handoff, because a second consumer reads these types.
- Each new or opened type lands with a synthetic case.
- This is a minor version; tag it as the next minor release. Publishing to the registry waits.

## Proof

Unit tests: an unknown assembly name round-trips unchanged through serde; NCBI36 and the two GRC names read as known values; a GenBank notation is kept as text and is not an `Expression`; the regenerated schemas show the new types. `make gate` through `relay ticket check`.

## Defers

Nothing.
