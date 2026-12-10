# 0043 — Family K records: clinicaltrials.gov results, flow, header and eligibility

Status: OPEN.

## Outcome

BioData declares the record types for this family (clinicaltrials.gov results, flow, header and eligibility), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family K of the move of BioMCP's remaining content types into BioData.

## Scope

BioData half (M): a new `trial_results.rs` with the 23 result and flow types moved as they are, and `TrialProtocol` gains `results_first_posted`, `enrollment`, `why_stopped`, `acronym`, `official_title`. Core half (L): `response/trial_results.rs`, `trial_flow.rs`, `trial_get.rs` (`TrialEligibilityPage` holds `TrialEligibility`), `trial_header.rs` (`TrialHeader` holds `TrialProtocol`); adapter `ctgov`. JSON: unchanged if the header flattens the protocol and keeps `nct_id` (decision 3); otherwise `nct_id` becomes `id`. L for volume and because `TrialHeader` is in ten files.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.
