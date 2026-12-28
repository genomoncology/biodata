# 0102 — Two missing Sequence Ontology effects: start lost and protein altering

Status: COMPLETE.
Landed: b7d08e9c462319f6ad35faf42f32007e7858ab75

Worth: B, because a consumer's annotation service gives a changed start codon no Sequence Ontology code, and writes the code for a protein-altering change by hand, since `SoTerm` has neither. The same consumer read every value of ClinVar's May 2026 file with BioData's types, and four of ClinVar's own words were refused, one of them used 532,875 times.

Files: `crates/biodata/src/annotation.rs`, `crates/biodata/src/clinvar_value.rs`, `crates/biodata/tests/annotation_values.rs`, `schemas/`, `crates/biodata/schemas/`, `bindings/typescript/`

Small fix

## Outcome

`SoTerm` has the two effects it lacks, with the codes and names of the [Sequence Ontology](https://github.com/The-Sequence-Ontology/SO-Ontologies/blob/master/Ontology_Files/so.obo), read on 2026-12-28:

| Value | Code | Name there | Its definition |
| --- | --- | --- | --- |
| `SoTerm::StartLost` | `SO:0002012` | `start_lost` | A codon variant that changes at least one base of the canonical start codon |
| `SoTerm::ProteinAltering` | `SO:0001818` | `protein_altering_variant` | A sequence variant which is predicted to change the protein encoded in the coding sequence |

`SoCode` and `FrameworkCode` read and write both, and `TranscriptConsequence::new` takes them.

`ReviewStatus` and `AlleleOrigin` have the four words of ClinVar's file that they refuse today. The words are those of ClinVar's own [XML schema, version 2.6](https://ftp.ncbi.nlm.nih.gov/pub/clinvar/xsd_public/ClinVar_VCV_2.6.xsd):

| Value | ClinVar's word | Code | Uses in the file |
| --- | --- | --- | --- |
| `ReviewStatus::FlaggedSubmission` | `flagged submission` | `flagged_submission` | 3,175 submissions |
| `ReviewStatus::NoClassificationsFromUnflaggedRecords` | `no classifications from unflagged records` | `no_classifications_from_unflagged_records` | 132 summaries |
| `AlleleOrigin::NotApplicable` | `not applicable` | `not_applicable` | 532,875 |
| `AlleleOrigin::NotReported` | `not-reported`, with its hyphen | `not_reported` | 1 |

## Starts from

`SoTerm`, `SoTerm::ALL` and `SoTerm::code` in `crates/biodata/src/annotation.rs`. `SoCode` in `crates/biodata/src/coding/mod.rs` reads its codes and its schema from `SoTerm::ALL`, so it needs no change of its own. `ReviewStatus` and `AlleleOrigin`, each with `ALL`, `code` and `as_str`, in `crates/biodata/src/clinvar_value.rs`; their two schemas there repeat the codes by hand, and `crates/biodata/src/coding/vocab.rs` reads both.

## Decisions

PM decision, 2026-12-28:

- These two effects only. A code BioData doesn't list is still refused. `initiator_codon_variant` (`SO:0001582`) isn't added: it is the wider term above `start_lost`, for transcripts whose first codon isn't a methionine, and no consumer writes it.
- The four ClinVar words are the ones that its May 2026 file uses. The XML schema allows a few more that no record there uses, such as `tested-inconclusive`; they are still refused and wait for a record.
- `ClassificationType` stays as it is. ClinVar's element `NoClassification` is `unclassified` in BioData, released replies carry that word, and BioData takes one spelling for each value ([ruling](../decisions/2026-10-31-biodata-makes-no-backwards-compatibility-promises.md)).
- The two schemas of `ReviewStatus` and `AlleleOrigin` take their codes from `ALL` instead of a second list.
- New values go at the end of each enum and of its `ALL`, so the order of the existing values, which `Ord` follows, stays.
- BioData says what a code is. It doesn't decide which change gets it, and adds no order of severity.
- The schemas list the codes, so a longer list is a structural change: whoever holds the old file would refuse a new code under the same ID. So **all 23 schemas that list any of these codes move to the next major ID** in `schemas/ids.json`: those where `grep -lE 'SO:0001619|uniparental|no_classification_for_the_individual_variant' schemas/*.schema.json` finds one. They move once, for all six values. Changed on 2026-12-28; the first version of this ticket had two values and moved only `so-code`, `term` and `uniprot-feature`.
- `make check-schema-majors` asks for only some of them, because it compares with a snapshot of 2026-12-13, and the others had moved past it before. That is not enough here: BioMCP 1.0.3 is released with files such as `biodata.statement/8` and `biodata.population-frequency/9`.

## Keeps

- The existing values of all three enums keep their names, codes and order.
- JSON for every value that can be written today is unchanged, byte for byte.

## Proof

Write the tests first and see them fail on main. They go through the public API: `sequence_ontology_codes_keep_their_published_identity` gets both rows, and one test reads each code into a `FrameworkCode` through JSON, builds a `TranscriptConsequence` with it, and writes the same code back. `SO:0001582` is still refused. For each of the four ClinVar words, one test reads the word with `parse`, writes the same word, and reads and writes its code through JSON alone and in a `FrameworkCode`; `tested-inconclusive` is still refused. `make update-schemas && make update-typescript` leave no further change, and `relay ticket check` passes.

## Lands

The PM tells the consumers the commit, and the 23 schema IDs that moved.

## Defers

A snapshot that matches what a released consumer carries is in [the plan](../plan.md), under the items to settle before 1.0.

## Where this stands

- Added both Sequence Ontology effects, both review statuses and both allele origins. All 23 affected schema IDs advanced once from the revised ticket's starting point.
- Removed only the duplicate ClinVar schema code lists. Both schemas now use the same values as their readers. The existing values retain their order and spelling.
- Focused checks passed. Review and the full gate remain pending.

## Report

Before adding the ClinVar values, parsing failed with `ReviewStatus` for `flagged submission` and `no classifications from unflagged records`, and with `AlleleOrigin` for `not applicable` and `not-reported`. All four now round-trip through text, standalone JSON and `FrameworkCode`. Both `tested-inconclusive` and `SO:0001582` remain invalid.

The ticket's search matched 23 schemas. All moved up one major from `fcbfc29`, including the four in the earlier report. The two schema copies, TypeScript declarations, indexes and registry differ only by the six new codes and 23 ID changes. Repeating both generators left all files unchanged.

All 108 Rust tests across `annotation_values`, `schema_contract`, `schema_ids`, `joint_values`, `frozen_operations` and `values_variant_values` passed. The 30 script tests, formatting, Clippy, public schema and major checks, and strict TypeScript checks passed. Only `SoTerm` derives `Ord`. The two ClinVar enums preserve declaration and list order without adding a comparison trait.

### First implementation under the original scope

The revised decision above supersedes the four-ID plan below.

- Added `StartLost` and `ProteinAltering` after the existing 14 terms. Both round-trip through JSON and the transcript constructor. No values were removed. `SO:0001582` remains invalid.
- Updated both schema copies and TypeScript. Four IDs moved to /2. Review and the full gate remain pending.
- The focused checks passed. The only correction to the plan was the fourth ID required by the baseline check.

Before the change, reading `SO:0002012` as a `FrameworkCode` failed with `coding.value.invalid`. Adding both identity rows then failed compilation with E0599 for both missing variants. The identity test now covers 16 terms. The JSON test reads each new code through `FrameworkCode`, passes the resulting `SoCode` consequence to `TranscriptConsequence::new`, and checks the serialized coding.

With the three planned moves, `make check-schema-majors` reported `biodata.framework-code/1 needs a new major ID: /$defs/SoCode/enum`. The check maps the baseline family `biodata.coding` to `biodata.framework-code`. Consumers need the four new IDs `biodata.framework-code/2`, `biodata.so-code/2`, `biodata.term/2` and `biodata.uniprot-feature/2`. The other 17 affected schemas keep their IDs.

All 71 tests in `annotation_values`, `schema_contract` and `schema_ids` passed, as did 30 script tests, formatting, Clippy, schema majors, public schemas and strict TypeScript checks. The 66 generated and registry files differ only by the two codes and four ID moves. Repeating both generators left their output byte-for-byte unchanged.
