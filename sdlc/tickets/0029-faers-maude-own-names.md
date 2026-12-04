# 0029 — faers-maude-own-names

Status: COMPLETE.
Landed: 529cdd21a7640b92dd7c5f02e5e2646364d55a28

Milestone: 3

## Outcome

FAERS and MAUDE records keep every native value but use BioData's own field names (`report_id`, `received`, `product_name`, `authorization_number`, …) and types (`PartialDate` for dates, with the native text kept where the source format is ambiguous; seriousness as typed flags with the native code kept). Start from experiment item 6.

## Why

Review finding 2 (lab-business-strategy `analysis/biodata-review-2026-12/review.md` and `weighing.md`), and the weighing's rule: a publisher's record keeps its native values but uses BioData's own field names and types. Ruling: `sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`.

## Proof

- Proof: round-trip tests over recorded openFDA replies keep every native value.
- Proof: the repo's handoff check through `pm job` on the handed-off revision.

## Changes

- Changes: as the outcome names.
