# 0052 — A drug card is one BioData record

Status: OPEN.

## Outcome

BioData has a `DrugRecord` aggregate: one drug card as BioData records. It holds a `DrugIdentity`, its `DrugRecordDetails` and the four `DrugIdentityRelation` lists (cross-references, parents, products, formulations). A source's card conversion can then return one record.

## Why

Core ticket 1477 gives each drug source a public conversion. Its design choice recommends this aggregate because a card's parts only make sense together: the relations name the identity they hang from. One call per source also keeps the example program and the tests to one arm each.

## Starts from

`DrugIdentity`, `DrugRecordDetails` and `DrugIdentityRelation` as they are on main, and the repo's pattern for a record that holds other records. Give it its own schema ID, a round trip, and TypeScript from the make targets.

## Keeps

The existing records unchanged. The name-partition rule: each drug name appears once, in brand_names, code_names, official_names or alternate_names.

## Proof

A round-trip test with every list filled and with every list empty, and the gate.
