# 0028 — trial-identity-any-registry

Status: COMPLETE.
Landed: d725fe9e69fac01cd838e6695339cf317032824f

Milestone: 3

## Outcome

A BioData trial is keyed by `Identifier` (namespace and value), with NCT as one namespace, plus a list of secondary IDs, so an NCI, EU CTR, ISRCTN or sponsor-numbered trial can be a BioData trial. Each registry keeps its own status and phase spellings; there is no shared status list (the weighing: mapping NCI statuses onto one list is interpretation). `TrialCard` is renamed for what it is (ClinicalTrials.gov's record, or a neutral trial record if both registries fit). Start from experiment item 4, minus its neutral status.

## Why

Review findings 3 and 9 (lab-business-strategy `analysis/biodata-review-2026-12/review.md` and `weighing.md`). Ruling: `sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`.

## Proof

- Proof: an NCI-only trial and an NCT trial both parse into the BioData trial record; schemas regenerate.
- Proof: the repo's handoff check through `pm job` on the handed-off revision.

## Changes

- Changes: as the outcome names.
