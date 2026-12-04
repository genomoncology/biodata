# 0027 — schemas-typescript-readme

Status: COMPLETE.
Landed: d489f5730ed0afa976fa395e472fe9a01a11f356

Milestone: 3

## Outcome

Every public BioData record has a `biodata.*` schema ID; the generated schema files are checked into `schemas/` with a drift test; TypeScript declarations are generated from them into `bindings/typescript/` with a currency check and a compile check; the README says BioData holds identifiers, values and the records that exist. Start from experiment branch `experiment/0026-hour` items 1–3, which passed in the hour experiment.

## Why

Review findings 5 and 10 (lab-business-strategy `analysis/biodata-review-2026-12/review.md` and `weighing.md`). Ruling: `sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`.

## Proof

- Proof: the drift test fails when a type changes without regenerating; the TypeScript compile check passes.
- Proof: the repo's handoff check through `pm job` on the handed-off revision.

## Changes

- Changes: as the outcome names.
