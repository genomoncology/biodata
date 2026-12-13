# 0066 — BioData records which public types may grow after 1.0

Status: COMPLETE.
Landed: 1c535eacc2a79e768f3646dc95b0f238b9dc286b

## Outcome

A decision record says which public BioData records may grow in place after 1.0 and which are frozen, and the code matches it: growable records are `#[non_exhaustive]` with constructors or defaults, frozen ones are extended only through new sibling types, and enums that will gain systems (such as `Coding`) have an extension point.

## Why

The BioData 1.0 cross-project review (2026-12-13, rank 7, Medium): adding an optional field to a record already broke a consumer's Rust code in 29 places across 20 files, though the JSON stayed compatible. Freezing 1.0 without these rules makes every later addition a breaking change.

## Decisions

- PM decision 2026-12-13: propose the list (growable, frozen, extension points) to the PM before changing code; mixed-version exchange keeps requiring a common pin (the 2026-11-11 consumers decision); a document is identified by schema ID plus producing revision plus content digest, recorded in the decision.
- Land this last among the 1.0 BioData tickets, so consumers migrate their struct literals once.

## Proof

A consumer-style test that constructs and matches each growable record through its public API without struct literals; `make gate` through `relay ticket check`.

## Defers

Distinct TypeScript export names per schema version, which matters only once two versions ship together, go to the post-1.0 plan.
