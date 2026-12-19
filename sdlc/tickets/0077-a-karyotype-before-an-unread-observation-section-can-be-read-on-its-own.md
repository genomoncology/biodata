# 0077 — A karyotype before an unread observation section can be read on its own

Status: WITHDRAWN.

Reason: Merged into biodata-public/0085

## Outcome

A caller can read the conventional karyotype in front of an observation section such as `.ish` or `.arr`, and is told exactly which text was not read.

## Starts from

- `karyotype` in `crates/biodata/src/iscn/grammar.rs`, which reads the clones and then refuses at `.` through `observation::unsupported`.
- `Parsed`, `Refusal` and `Span` in `crates/biodata/src/outcome.rs`.

## Behavior

- Add a separate entry point beside `iscn::parse`. Its value holds the typed `Karyotype` and, when an observation section follows, the refusal code and byte span of the whole unread remainder.
- It succeeds only when a complete karyotype comes before the section. An error inside the karyotype is refused as `iscn::parse` refuses it. Text that begins with the observation section stays refused.
- Unrecognized text after `.` is refused. It is never returned as an unread section.
- A bare event such as an inversion with no count, sex or breakpoints is not a karyotype. It stays refused by name, and no breakpoint is ever supplied.

PM decision (2026-12-19): `iscn::parse` still refuses the whole text. A caller has to ask for a partial reading by name, so no existing caller can mistake one for a complete reading.

## Keeps

`iscn::parse` gives the same outcome, code and span for every input.

## Proof

- New tests in `crates/biodata/tests/iscn_synthetic.rs` cover a karyotype with FISH, array and sequence sections, several clones before a section, a broken karyotype before a section, a section alone, and unrecognized text after `.`. Each asserts that the unread span covers the rest of the source exactly.
- Every test string is composed fresh from the rules. None may appear in an ISCN edition.
- `relay ticket check` passes.

## Defers

Reading the observation sections themselves waits until a consumer needs their values.
