# 0070 — Derived schemas state the same integer bounds as the published ones

Status: COMPLETE.
Landed: 6441a781a62fc2347c26dc2e0178dad797b03a84

## Outcome

The JSON Schema that BioData's Rust types derive (the `schema` feature, which consumers use to embed BioData values in their own schemas) states the same safe-integer bounds as BioData's published schema files, so a consumer that generates its schemas from BioData's types serves documents byte-equal to the published ones.

## Why

Ticket 0065 added the bound (maximum 9007199254740991; signed minimum -9007199254740991) through `scripts/checked_in_schemas.py`, a post-processing step on the published files, and enforces it in serde, but the Rust `JsonSchema` derivation still omits it. A consumer comparing its generated copies with the published bytes found mismatches in biodata.disease-association/8 (evidence_count, has_count, has_total), biodata.disease-statistic/5 (StatisticEstimate.count) and biodata.population-frequency/9 (seven count fields); embedded BioData fields in the consumer's own schemas miss the bound too.

## Decisions

- PM decision 2026-12-13: put the bound in the Rust schema definitions themselves (on the shared safe-integer path), so the derived schema and the published file agree; keep the published JSON byte-for-byte as it is at de957c9. If the generator step becomes redundant, remove it.

## Proof

A test that derives every published root through `schemars` and requires it to equal the checked-in file for every 64-bit integer field; `make gate` through `relay ticket check`; published schema files unchanged.

## Defers

Nothing.
