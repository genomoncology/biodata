# 0065 — Exact decimals and wide integers cross JSON without loss

Status: COMPLETE.
Landed: 80ad4b68e205e680c37ebd34e57e4a78b7a6cf7c

## Outcome

An exact decimal BioData publishes keeps every digit when read by JavaScript or Python: significant digits cross JSON as canonical decimal text with their scale, and every other wide integer in a published schema is either proven within JavaScript's safe range or published as text.

## Why

The BioData 1.0 cross-project review (2026-12-13, rank 5, High): `crates/biodata/src/alteration/marker.rs` stores significant digits as `u64`, and the schema and TypeScript declaration expose a JSON number. Node reads 9007199254740992 and 9007199254740993 as the same number and writes the maximum as 18446744073709552000; the public case `tests/cases/public/alteration-marker.jsonl` reaches the maximum. About 85 schemas carry wide integer formats (a count of fields, not of defects).

## Decisions

- PM decision 2026-12-13: keep compact Rust storage; encode digits as bounded decimal text on the wire; regenerate the affected schemas and declarations. For the other wide integers, prove a safe bound in the schema or switch to text; list each in the handoff.

- PM decision 2026-12-13 (after the developer counted 95 distinct 64-bit integer fields): one rule for all of them, not a per-field design. Every published integer is bounded to JavaScript's safe range (at most 9007199254740991): the schema states the bound and the Rust reader refuses a larger value with a typed refusal. Counts, totals and numeric publisher IDs all fit in practice. Only the marker's exact significant digits become decimal text. Enforce the bound in one shared place (a generator rule plus one checked integer type or a shared deserialiser), not field by field.

## Proof

Adjacent values, the maximum, over-limit, zero and fractional examples across Rust, Node and Python. `make gate` through `relay ticket check`.

## Defers

Nothing.
