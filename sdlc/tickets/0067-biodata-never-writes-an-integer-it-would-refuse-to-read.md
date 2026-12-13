# 0067 — BioData never writes an integer it would refuse to read

Status: COMPLETE.
Landed: 6d074ff18ded6cfd0410797d1096a762c0eab2b9

## Outcome

BioData refuses to write any integer outside JavaScript's safe range, with the same refusal its readers give (`integer.safe_range.exceeded`), so nothing BioData writes changes when JavaScript reads it or fails BioData's own reader.

## Why

The BioData 1.0 re-review (2026-12-13, rank 5, High): setting `GnomadCounts.ac` to `Some(9007199254740993)` on an otherwise valid record, or passing that integer to `Identifier::new`, wrote successfully; BioData's reader refused its own output, the schema refused it, and JavaScript read 9007199254740992. `safe_integer.rs`, `source_identifier.rs` and `variant/population/counts.rs` check the bound only on read. Keep 0065's decimal-text encoding for marker digits; it passed.

## Decisions

- PM decision 2026-12-13: reuse `SafeInteger::is_safe` and the existing refusal on serialization; no new wire shape or dependency.

## Proof

Extend `crates/biodata/tests/safe_integers.rs` so every covered field is checked in both directions: the signed and unsigned limits, one past each bound, options, lists and identifiers. `make gate` through `relay ticket check`.

## Defers

Nothing.
