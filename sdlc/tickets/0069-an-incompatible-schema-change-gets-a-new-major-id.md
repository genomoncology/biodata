# 0069 — An incompatible schema change gets a new major ID

Status: OPEN.

## Outcome

Every BioData schema whose shape changed incompatibly since the last published set (commit 3f40f24) has a new major ID, and a check fails whenever a published schema changes incompatibly under an existing ID.

## Why

A consumer compared the schemas it serves with the candidate 49f5a74 and found structural changes under unchanged IDs: `PartialDate` became a date-or-source-text value in authorization-date/3, authorization-event/4, disease-association/7, disease-relation/4, disease-statistic/4, disease-synonym/3, drug-identity-relation/6, drug-identity/5, drug-indication-claim/8, drug-interaction-claim/8, drug-label-reference/4, drug-label-section/4, drug-product/6, drug-recall-header/3, drug-target-relation/8, drug-who-row/3, gene-summary/3, gene/8, population-frequency/8 and statement/7; new safe-integer maxima in disease-association/7, disease-statistic/4 and population-frequency/8; narrower transcript families and closed nested records in population-frequency/8 and statement/7; ISCN removed from expression-syntax/1, expression/3, representation/5 and variant/7. That list covers only the schemas that consumer serves. A reader that cached a document by ID gets a different shape under the same name.

## Decisions

- PM decision 2026-12-13: compare every published BioData document, not only that list, against the 3f40f24 set, and give each incompatible change (a type change, a narrower value set, a new maximum or required field, a removed option, a closed record) the next major ID. Purely additive optional fields keep their ID.
- Check in the 3f40f24 schema set as the comparison baseline, and add a test that fails when a document differs incompatibly from the baseline under the same ID. When BioData 1.0 is released, its set becomes the new baseline.
- Update `schemas/ids.json`, the TypeScript bindings and every `$ref` to a bumped ID.

## Proof

The new test fails on main and passes after the bumps; a planted incompatible change under an unchanged ID fails it; `make gate` through `relay ticket check`. The handoff lists every bumped ID with its reason.

## Defers

Nothing.
