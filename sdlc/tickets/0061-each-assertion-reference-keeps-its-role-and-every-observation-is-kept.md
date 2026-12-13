# 0061 — Each assertion reference keeps its role and every observation is kept

Status: COMPLETE.
Landed: 09a69db3975fc7135211f73fbb217bd605840f0b

## Outcome

A ClinVar or CIViC assertion record keeps every reference the publisher states with its role (classification support or method), its identifier system (PubMed, DOI, Bookshelf or other) and its original ID, and keeps one observation per observation the publisher lists, so a consumer can project supporting PubMed IDs without taking method references as support.

## Why

The BioData 1.0 cross-project review (2026-12-13, rank 1, High) replayed a saved ClinVar reply through the shipped converter: SCV000605739 cites five classification PMIDs (including 22889855) and method PMID 24033266, and came back supported by 24033266 alone; SCV002025914 cites DOI 10.3389/fgene.2022.834265 and came back with only its method PMID; SCV000145310 lists three observations with the same origin and came back with one. The record shapes give a consumer nowhere to keep the role, the non-PubMed identifiers or the repeats.

## Starts from

`crates/biodata/src/variant/statement/mod.rs` (supporting PMIDs) and `crates/biodata/src/variant/statement/assertion_detail.rs` (origins, citations), and the CIViC claim records.

## Decisions

- PM decision 2026-12-13: add a source reference value (role, identifier system, original ID) to the native assertion detail, grouped by method where the publisher groups them; observations become a list that keeps repeats, with any unique summary derived separately. The statement's supporting PubMed list stays, as a projection of the references whose role is classification support.
- Additive where possible; list any field whose JSON changes.

## Proof

Synthetic cases modelled on the three submissions above and one with two unrelated methods: the right IDs, roles and counts, and no method reference in support. `make gate` through `relay ticket check`.

## Defers

The consumer's adapter change is its own ticket.
