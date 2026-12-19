# 0074 — Hold gnomAD hemizygote and loss-of-function counts

Status: COMPLETE.
Landed: d607de92c1e155c1683891bc6cc590bb579511fe

## Outcome

gnomAD counts can hold a hemizygote count, and gnomAD gene constraint can hold the observed and expected loss-of-function counts, as gnomAD states them.

## Why

BioMCP's new-question review on 2026-12-19 found two values gnomAD publishes that these types cannot hold.

- `GnomadCounts` has `homozygote_count` and no `hemizygote_count`. gnomAD returns a hemizygote count on every total and population. X-101398432-C-A has 1,531 across exomes and genomes combined.
- `Constraint` has the observed over expected ratio and its upper bound, and neither count behind them. H3-3B has 2 observed and 13.0958 expected loss-of-function variants.

## Decisions

- PM decision 2026-12-19: add `hemizygote_count` to `GnomadCounts` with the same type and rules as `homozygote_count`. Zero is a stated value and stays; absent stays absent.
- Add observed and expected loss-of-function counts to `Constraint`. The expected count is a finite decimal, not a whole number.
- Both changes are optional fields. Existing data keeps parsing and existing output does not change.

## Proof

- Cases for a value, zero and an absent field in each type, refusals for a negative count, and the updated JSON schemas.

## Defers

- Moving each consumer to the new commit.
