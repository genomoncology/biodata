# 0037 — Family E records: NCI trials, biomarkers and organizations

Status: COMPLETE.
Landed: 253bbef3c916d79f56cb62ffd910c78b1e40a248

## Outcome

BioData declares the record types for this family (nci trial sections, biomarkers and organizations), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family E of the move of BioMCP's remaining content types into BioData.

## Scope

Outcome: no reply field is named in NCI's words and no `Nci*` content struct remains; NCI arms, outcomes and eligibility are BioData's `TrialArm`, `TrialOutcome`, `TrialEligibility`. BioData half (S): extend `trial_detail.rs` with the NCI-only values (disease with lead flag and inclusion indicator, biomarker, structured eligibility numbers, intervention concept, criterion order, matched site), an NCIt concept record for biomarkers, an organization record using `TrialCoordinates`, the NCI phase vocabulary. Core half (M): `response/nci_trial.rs`, `nci_detail.rs`, `nci_phase.rs`, `biomarker.rs`, `organization.rs`; adapter `nci`. JSON changes (decision 1): `nci_thesaurus_concept_id` becomes `ncit_id`, `inclusion_indicator` becomes `inclusion`, `is_lead_disease` becomes `lead`, `org_*` loses its prefix, NCI outcome `name`/`timeframe`/`type_code` become `measure`/`time_frame`/`kind` with the native code kept. This completes 1393's written outcome. Collides with: K on BioData's trial files (E owns `trial_detail.rs`; K adds a new `trial_results.rs`).

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.

## Notes

- New records, each with a schema ID and a round-trip test in `crates/biodata/tests/values_nci_trial_contracts.rs`: `TrialDisease`, `TrialDiseaseRef`, `TrialBiomarker`, `TrialInterventionConcept`, `TrialCriterion`, `TrialStructuredEligibility`, `TrialCodedOutcome`, `TrialCodedArm`, `TrialSiteSummary` and the closed `NciTrialPhase` and `NciTrialStatus` vocabularies in `src/trial_nci.rs`; `TrialOrganization` in `src/trial_organization.rs`; `BiomarkerConcept` and `BiomarkerConceptDetail` in `src/biomarker.rs`. New files keep the parallel family branches apart; `trial_detail.rs` is unchanged.
- A new or missing publisher value never drops a record or loses NCI's text (review of 67ad1d0). `TrialCodedOutcome` has an optional `kind` and keeps NCI's `kind_code` whenever NCI publishes one, so an outcome with a missing or new code is kept. `TrialCodedArm` has an optional `kind` and an `unlisted_kind` for an arm type outside `TrialArmKind`. `TrialStructuredEligibility` flattens `TrialEligibility`, adds NCI's numeric ages, and has `unlisted_sex` for a sex value outside `TrialSex`. The closed shared lists stay closed; a listed value appears only in `kind` or `sex`.
- Outcome and arm descriptions are NCI's plain text (`Box<str>`), as NCI publishes them, not `Markdown`, so BioMCP's Markdown view keeps them in tables. No existing record or layout changed.
- Names follow the paragraph's renames: `ncit_id`, `inclusion`, `lead`, no `org_` prefix, outcome `measure`, `time_frame` and `kind`. Organization coordinates are `TrialCoordinates` (`latitude`, `longitude`). Field names the paragraph does not name, such as `eligibility_criterion`, `display_order`, `type` and the biomarker card's `header`, move as they are.
- The biomarker and organization `count` fields are the publisher's trial counts, so they are content here.