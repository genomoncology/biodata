# 0063 — A predicted coding change never reads as an unqualified one

Status: COMPLETE.
Landed: 5496ca0556d257660d0a77a2ef65520c54b8a68e

## Outcome

An alteration whose coding change the publisher marks as predicted, such as `TEST1 c.(42A>G)`, never reads as the same value as the unqualified `TEST1 c.42A>G`: the alteration reader either keeps the predicted flag or refuses the predicted form with a typed refusal.

## Why

The BioData 1.0 cross-project review (2026-12-13, rank 2, High): HGVS keeps `predicted: true` for `c.(42A>G)`, but the gene-prefixed, promoter and protein-plus-coding alteration paths discard it (`crates/biodata/src/alteration/coding.rs` drops the flag the nucleotide parser returns), so the two spellings produce identical values and render identically.

## Decisions

- PM decision 2026-12-13: refuse the predicted forms with a specific typed refusal unless keeping the flag fits the change and alteration sizes guarded by `crates/biodata/tests/hgvs_layout.rs`; do not grow those layouts for this.

## Proof

All three pairs, an uncertain range and an unqualified control through the typed value and its rendering. `make gate` through `relay ticket check`.

## Defers

A consumer that routes alterations to matching proves it respects the refusal in its own ticket.
