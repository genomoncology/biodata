# 0102 — Two missing Sequence Ontology effects: start lost and protein altering

Status: OPEN.

Worth: B, because a consumer's annotation service gives a changed start codon no Sequence Ontology code, and writes the code for a protein-altering change by hand, since `SoTerm` has neither.

Files: `crates/biodata/src/annotation.rs`, `crates/biodata/tests/annotation_values.rs`, `schemas/`, `crates/biodata/schemas/`, `bindings/typescript/`

Small fix

## Outcome

`SoTerm` has the two effects it lacks, with the codes and names of the [Sequence Ontology](https://github.com/The-Sequence-Ontology/SO-Ontologies/blob/master/Ontology_Files/so.obo), read on 2026-12-28:

| Value | Code | Name there | Its definition |
| --- | --- | --- | --- |
| `SoTerm::StartLost` | `SO:0002012` | `start_lost` | A codon variant that changes at least one base of the canonical start codon |
| `SoTerm::ProteinAltering` | `SO:0001818` | `protein_altering_variant` | A sequence variant which is predicted to change the protein encoded in the coding sequence |

`SoCode` and `FrameworkCode` read and write both, and `TranscriptConsequence::new` takes them.

## Starts from

`SoTerm`, `SoTerm::ALL` and `SoTerm::code` in `crates/biodata/src/annotation.rs`. `SoCode` in `crates/biodata/src/coding/mod.rs` reads its codes and its schema from `SoTerm::ALL`, so it needs no change of its own.

## Decisions

PM decision, 2026-12-28:

- These two terms only. A code BioData doesn't list is still refused. `initiator_codon_variant` (`SO:0001582`) isn't added: it is the wider term above `start_lost`, for transcripts whose first codon isn't a methionine, and no consumer writes it.
- Both go at the end of the enum and of `ALL`, so the order of the existing values, which `Ord` follows, stays.
- BioData says what a code is. It doesn't decide which change gets it, and adds no order of severity.
- The schemas list the codes, so a longer list is a structural change: whoever holds the old file would refuse a new code under the same ID. So **all 21 schemas that list the codes move to the next major ID** in `schemas/ids.json`: those where `grep -l SO:0001619 schemas/*.schema.json` finds one. Changed on 2026-12-28; the first version of this ticket moved only `so-code`, `term` and `uniprot-feature`.
- `make check-schema-majors` asks for those three only, because it compares with a snapshot of 2026-12-13, and the other 18 had moved past it before. That is not enough here: BioMCP 1.0.3 is released with files such as `biodata.statement/8` and `biodata.population-frequency/9`.

## Keeps

- The 14 existing values keep their names, codes and order.
- JSON for every value that can be written today is unchanged, byte for byte.

## Proof

Write the tests first and see them fail on main. They go through the public API: `sequence_ontology_codes_keep_their_published_identity` gets both rows, and one test reads each code into a `FrameworkCode` through JSON, builds a `TranscriptConsequence` with it, and writes the same code back. `SO:0001582` is still refused. `make update-schemas && make update-typescript` leave no further change, and `relay ticket check` passes.

## Lands

The PM tells the consumers the commit, and the 21 schema IDs that moved.

## Defers

A snapshot that matches what a released consumer carries is in [the plan](../plan.md), under the items to settle before 1.0.
