# 0085 — One model of a place on a chromosome, and a karyotype read before an unread section

Status: OPEN.

Started again on 2026-12-30 as part of [one set of types](../decisions/2026-12-30-one-set-of-types.md).

## Outcome

BioData has one model of a place on a chromosome, used by gene locations, karyotypes and alteration shorthand, so no consumer splits band text by hand. A caller can also read the karyotype in front of an unread observation section.

This replaces 0077 and 0082, and keeps every behavior they asked for.

Depends on: 0080

## The design fault

The same facts are modeled apart. `Cytoband` is checked text with no chromosome, arm or band to ask for. `iscn` has its own `Arm`, `Band` and `Site`. Two `alteration::Cytogenetic` variants each repeat a chromosome and an arm. So consumers rebuild the missing part: one splits a band at `p` or `q` to get its chromosome, has a second reader that compares bands as digits, and another consumer searches text for an arm.

## Starts from

`Cytoband` in `crates/biodata/src/id/gene.rs`; `gene/location.rs`; `Chromosome` in `reference.rs`; `Arm`, `Band`, `Site` and `Chromosome` in `iscn/types.rs`; `karyotype` in `iscn/grammar.rs` with `iscn/observation.rs`; `alteration/cytogenetic.rs`.

## Behavior

**Places**

1. One arm type and one band type serve every module. Move them to a shared home and delete the copies, along with the pattern that `Cytoband` checks by itself.
2. `Cytoband` gives its chromosome, arm and band as typed values. Its accepted text, spelling and JSON don't change.
3. A whole arm, such as `5q` or `Xp`, is its own checked value. It refuses a band, a `chr` prefix, an unknown chromosome and a missing arm. `Cytoband` keeps refusing an arm, so a caller that expects a band never gets something wider.
4. A place can say whether it contains another: an arm contains its bands, and a band contains its sub-bands. A range of bands on one arm can say whether it contains a band, in either written order. Bands compare digit by digit, so a sub-band such as `.31` lies inside `.3`.
5. The two shorthand variants that repeat a chromosome and arm share one value for it, with the same JSON. The chromosome there can be unknown, so decide whether that needs a separate type from the reference `Chromosome`, and say why in the report.

**Partial karyotypes**

6. A separate entry point beside `iscn::parse` returns the typed `Karyotype` and, when an observation section such as `.ish`, `.arr` or `.seq` follows, its code and the byte span of the whole unread remainder.
7. It succeeds only when a complete karyotype comes first. An error inside the karyotype is refused as `iscn::parse` refuses it. A section alone, and unrecognized text after `.`, are refused.
8. A bare event with no count, sex or breakpoints isn't a karyotype. It stays refused by name, and no breakpoint is ever supplied.

PM decision (2026-12-19): `iscn::parse` still refuses the whole text, so no caller can mistake a partial reading for a complete one.

## Keeps

- `iscn::parse` and `alteration::parse` give the same outcome, code and span for every input.
- JSON bytes of every value that can be written today, and `crates/biodata/tests/hgvs_layout.rs`.

## Proof

- Integration tests cover autosomes, X and Y, each refusal, and containment for the same arm, the other arm, another chromosome, a sub-band, and a range in both written orders.
- A test shows that every band `Cytoband` accepts gives typed parts that write the same text.
- Partial reading is tested with FISH, array and sequence sections, several clones before a section, a broken karyotype, a section alone and unrecognized text. Each success asserts that the unread span covers the rest of the source exactly.
- Every test string is composed fresh. None may appear in an ISCN edition.
- `relay ticket check` passes. The handoff lists the source lines deleted and added, and every changed type, path and schema.

## Defers

Reading the observation sections waits until a consumer needs their values. Consumers delete their own band readers when they move their pin.

## Type review

1. **Does BioData have it already?** Yes, several times: `B/iscn` has an arm, `Cytoband` checks its own pattern, and two shorthand variants repeat a chromosome and arm. This makes one of them and adds the whole arm as a value of its own.
2. **How do FHIR and mCODE say it?** FHIR Genomics Reporting has a cytogenomic location as a coded value with free text beside it, and no separate arm. ISCN decides how a place is written, outside the order of standards. To be checked by whoever answers this review.
3. **Who needs it?** A consumer's laboratory reports name whole arms, such as `7q` and `5q`, beside bands such as `17p13.1`.
4. **What is optional, what does empty mean?** Nothing is optional in an arm or a band. A chromosome that isn't known in the shorthand is said, not left empty.
5. **Who has to change?** No JSON written today changes. Rust callers that use the copies change an import.
