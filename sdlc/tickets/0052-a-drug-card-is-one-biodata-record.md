# 0052 — A drug card is one BioData record

Status: COMPLETE.
Landed: 92acb7051d685480998e79b6873ea8dc2d8c2a49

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

## Report

- `DrugRecord` (`biodata.drug-record/1`, in `src/drug/identity.rs`): `identity` (`DrugIdentity`), the record's `DrugRecordDetails` flattened under their own field names (names by kind, `version`, `updated`), and `cross_references`, `parents`, `products` and `formulations` (`DrugIdentityRelation` lists, each left out of the JSON when empty). The identity stays nested because `DrugIdentity` and `DrugRecordDetails` both have a `version` field. A plain record with public fields, like `DrugProduct`; the existing drug records are unchanged.
- `DrugRecordDetails::partitioned` lists each name once, as official, else brand, else code, else among the other names, keeping the publisher's order and leaving out only repeats, so a consumer that holds every name among `alternate_names` (as BioMCP's card does in memory) can write the partition the record describes.
- Tests: `values_drug_identity_records.rs` round-trips a record with every list filled and one with only its identity, and checks the partition; `object_inputs.rs` adds its flattened witness; `schema_ids.rs` lists it. Schemas and TypeScript come from `make update-schemas` and the TypeScript generator.
