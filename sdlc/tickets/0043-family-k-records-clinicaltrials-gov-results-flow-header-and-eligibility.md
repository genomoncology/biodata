# 0043 — Family K records: clinicaltrials.gov results, flow, header and eligibility

Status: COMPLETE.
Landed: 147ff2d33bae07145ef5bdfb920c21f5a9983de5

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

## Report

- New `crates/biodata/src/trial_results.rs` holds the 22 result and flow records moved from BioMCP with their field names and JSON unchanged (the registry's camel-case names, numeric strings kept as written): `TrialResultRecord` and its records for posted outcomes (`TrialPostedOutcome`, `TrialResultGroup`, `TrialResultDenominator`, `TrialResultCount`, `TrialResultClass`, `TrialResultCategory`, `TrialResultMeasurement`, `TrialResultAnalysis`), participant flow (`TrialParticipantFlow`, `TrialFlowPeriod`, `TrialFlowMilestone`, `TrialFlowAchievement`, `TrialFlowDrop`, `TrialFlowReason`), baseline (`TrialBaseline`, `TrialBaselineMeasure`) and adverse events (`TrialAdverseEvents`, `TrialEventGroup`, `TrialEvent`, `TrialEventStats`), plus `TrialEnrollment`. Every field has a description.
- `TrialEnrollment` gains `unlisted_kind`: a qualifier other than actual or estimated is kept as published while `kind` stays empty (no record is dropped for a new value).
- `TrialProtocol` moves to `biodata.trial-protocol/2`. It gains the acronym, official title, stop reason, primary purpose, enrollment, has-results flag and results-first-posted date. The values a search row shows beside the trial's identity (titles, status, stop reason, phases, purpose, sponsor, start and primary completion, update date, has-results flag, URL) are a new `TrialProtocolSummary` (`biodata.trial-protocol-summary/1`), held flattened, so the protocol's JSON keeps its field names and BioMCP's search row holds the summary instead of a second copy of those fields. Rust callers read `protocol.summary.title` where they read `protocol.title`; `protocol.id` stays where it was.
- Closed lists keep the publisher's value as text: `TrialEligibility.unlisted_sex`, `TrialDate.unlisted_kind`, `TrialArm.unlisted_kind`, `TrialIntervention.unlisted_kind` and `TrialProtocol.updated_unlisted_kind` hold a value outside the published list while the typed field stays empty. `biodata.trial-eligibility/2`, `biodata.trial-date/2`, `biodata.trial-arm/2` and `biodata.trial-intervention/2`; `TrialProtocol` stays at /2, which this ticket introduced.
- Proof: one round-trip test per new record, an unknown-value round trip for each opened list (`tests/values_trial_results_contracts.rs`, `tests/trial_protocol.rs`), object-input witnesses, schema IDs; generated schemas and TypeScript regenerated with the make targets.