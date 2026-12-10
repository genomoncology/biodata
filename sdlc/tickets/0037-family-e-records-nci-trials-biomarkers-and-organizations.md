# 0037 — Family E records: NCI trials, biomarkers and organizations

Status: OPEN.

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
