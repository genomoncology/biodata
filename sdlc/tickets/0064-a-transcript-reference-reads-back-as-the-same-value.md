# 0064 — A transcript reference reads back as the same value

Status: COMPLETE.
Landed: 8affb5340a76b93b459f289f38c4e85df77982ed

## Outcome

A transcript or protein-site reference reads back from JSON as the same Rust value it was written from: each spelling has exactly one valid state, LRG transcripts keep their base form, and a chromosome or protein accession is refused where a transcript is required.

## Why

The BioData 1.0 cross-project review (2026-12-13, rank 3, High): `crates/biodata/src/source_shapes.rs` and `crates/biodata/src/protein_site.rs` try the untagged `Versioned(Accession)` arm before `Base(AccessionBase)`; LRG spellings fit both, so Base `LRG_199t1` came back as Versioned with no version, and `NC_000007.14` and `NP_004324.2` were accepted as transcript IDs. The string-to-string schema contract tests miss it.

## Decisions

- PM decision 2026-12-13: both wrappers share one checked implementation; keep the string wire; restrict `schema_compat/transcript_reference.rs` to the forms the reader accepts.

## Proof

Rust round trips of equal values for versioned, base and LRG cases, and refusals for chromosome and protein accessions. `make gate` through `relay ticket check`.

## Defers

A consumer that writes base transcript IDs replays its writer in its own ticket.
