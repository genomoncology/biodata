# 0053 — BioData holds the last publisher values core's closing tickets need

Status: OPEN.

## Outcome

BioData holds the records and values that core's closing tickets C2 to C5 need, as listed under each ticket's "BioData half" in core's `sdlc/records/2026-12-12-closing-classification.md`:
- **C2:** `DrugFdaApplication`, a letter reference, FDA's safety-signal report caveat, and `DrugLabelTableContext`.
- **C3:** a release-date and a release-version value that keep the publisher's text as written, and the two checked timestamp values, moved in with their checks.
- **C4:** `DeviceProductCodeCount`, a `PgxPhenotype` text value, and an optional cover version on `TrialDocument`.
- **C5:** an author-list record and `variant::HgvsNormalization` (normalized and corrected HGVS, the resolved description, the mapping and version rows, transcript fits).

## Why

The 1.0 release has no one-off data models outside BioData, and core's content-type guard must reach zero pending entries. Doing every half in one ticket means BioData lands once and core re-pins once.

## Starts from

The core record named above, which gives each field's source and reasoning. Use existing BioData records where it names them: `Identifier`, `SupplementSheet`, `SupplementSheetRow`, `TrialLocation`, `TrialDocument`, `DrugLabelOutline`.

## Keeps

Existing records unchanged, except the additive optional fields named. Field names match core's reply keys, so core can flatten them without changing JSON. An unknown publisher value is kept as text.

## Proof

One round trip per new record or value, including an unknown-value case where a vocabulary exists. Schemas and TypeScript come from the make targets. The gate.
