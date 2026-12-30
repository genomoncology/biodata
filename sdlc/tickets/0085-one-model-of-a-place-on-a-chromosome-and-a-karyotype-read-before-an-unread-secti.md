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

## Keeps

- `iscn::parse` and `alteration::parse` give the same outcome, code and span for every input.
- JSON bytes of every value that can be written today, and `crates/biodata/tests/hgvs_layout.rs`.

## Proof

- Integration tests cover autosomes, X and Y, each refusal, and containment for the same arm, the other arm, another chromosome, a sub-band, and a range in both written orders.
- A test shows that every band `Cytoband` accepts gives typed parts that write the same text.
- Every test string is composed fresh. None may appear in an ISCN edition.
- `relay ticket check` passes. The handoff lists the source lines deleted and added, and every changed type, path and schema.

## Defers

Reading the observation sections waits until a consumer needs their values. Consumers delete their own band readers when they move their pin.

## Settled on 2026-12-30, after the first type review said no

- **The shared band keeps every digit.** `Band` stops at 99 (`iscn/types.rs:326`), but `Cytoband` accepts `Yq11.221` and leading zeros (`id/gene.rs:12`). The shared one holds all that `Cytoband` accepts and writes it back unchanged. `iscn::parse` keeps refusing what it refuses today.
- **The chromosome:** the shared place uses the reference `Chromosome`. The shorthand variants, where it can be unknown, keep their own value and turn into the shared place when it is known. That is one conversion, not a second type of place.
- **`PanelBands`** (`panel/subject.rs:179`) is already a range of bands with its own comparison (`same.rs:105`). The range of behavior 4 replaces it. There is one range.
- **ClinGen's `cytoband`** (`clingen.rs:115`) stays text here; the ticket for ClinGen's records decides on it.
- **Cut off:** reading a karyotype before an unread section. It becomes a ticket of its own when a consumer needs it.

## Type review

1. **Does BioData have it already?** Yes, several times: `iscn` has an arm and a band, `Cytoband` checks its own pattern, `PanelBands` has a range, and two shorthand variants repeat a chromosome and arm. This leaves one of each.
2. **How do FHIR and mCODE say it?** FHIR Genomics Reporting 3.0.0 has a cytogenetic location, LOINC 48001-2, as a coded value without a list, such as `1q21.1`, and ISCN text in a component of its own, 81291-7. It has no separate arm. ISCN decides how a place is written, outside the order of standards.
3. **Who needs it?** A consumer's laboratory reports name whole arms, such as `7q` and `5q`, beside bands such as `17p13.1`.
4. **What is optional, what does empty mean?** Nothing is optional in an arm or a band. A chromosome that isn't known in the shorthand is said, not left empty.
5. **Who has to change?** Rust callers that match `ArmDeletion` or `ArmCopy`, or import the copies. A band's JSON may hold more digits than before. `schemas/ids.json` keeps the arm and band IDs.
