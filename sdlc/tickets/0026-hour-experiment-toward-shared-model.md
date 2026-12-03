# 0026 — hour-experiment-toward-shared-model

Status: WITHDRAWN. Experiment done (2026-12-03); its branch feeds 0027-0030 and stays unmerged.

Milestone: 3

Experiment: measure, don't land. Branches stay unmerged until Ian decides from the result.

## Outcome

One agent, a hard one-hour limit, and a checklist sized at about two to three hours by the PM's guess. The result is how many items finished with their checks passing, with start and end times for each, so the PM can give Ian a measured estimate for the whole BioData remediation instead of a guess. Work happens on branch `experiment/0026-hour` in this repo and branch `experiment/1391-biodata-hour` in BioMCP core (ticket 1391), never on main.

Checklist, in order. Each item is done only when its check passes in a `pm job`, its commit is pushed, and its line in `EXPERIMENT.md` has an end time:

1. README: say BioData holds identifiers, values and the records that exist; drop the disease and article record claim. (PM guess: 5 min)
2. Schemas: every public BioData record gets a `biodata.*` schema ID; generated schema files are checked into `schemas/`; a test fails when they drift from the types. (30 min)
3. TypeScript: generate TypeScript types from those schemas into `bindings/typescript/` with a script and a check that they're current. (15 min)
4. Trial identity: `TrialCard` is keyed by `Identifier` (namespace and value) with NCT as one namespace, plus secondary IDs; add a neutral trial status with the registry's own spelling kept beside it. (30 min)
5. BioMCP follows item 4: point BioMCP core's `biodata` dependency at the pushed experiment commit, adapt ClinicalTrials.gov mapping, and map NCI trials into the same BioData trial record; `make handoff-check` passes in BioMCP. (45 min)
6. FAERS names: `FaersReport`, `FaersDrug`, `FaersPatient` use BioData's own field names (`report_id`, `received`, `product_name`, `authorization_number`, …) with `received` as `PartialDate`, native text kept where ambiguous; BioMCP follows. (30 min)
7. Dropped fields: for the ClinicalTrials.gov, NCI and FAERS adapters in BioMCP, a checked list of source fields not carried, tested against one recorded reply each. (20 min)

## Why

The BioData review of 2026-12-03 (lab-business-strategy `analysis/biodata-review-2026-12/review.md`, findings checked by the BioMCP PM) graded BioData's use in BioMCP C+. The PM guessed the remediation at weeks; Ian, 2026-12-03: "Nothing in this world takes weeks with agents ... if we were to make a work tree and do an experiment, how much could a sole agent get done? Let's just say in an hour ... give them enough work you think it would take 2 hours to do ... see how long it takes, and then give me a better estimate based on that."

## Proof

- Proof: `EXPERIMENT.md` on the BioData experiment branch, one line per item with start, end, pm job IDs and result; pushed commits for every finished item.
- Proof: the PM's estimate for the full remediation, scaled from the measured rate, reported to Ian.

## Changes

- Changes: experiment branches only.
