# 0079 — Public type names mean one thing and one record states a publisher's entry

Status: WITHDRAWN.

Reason: Merged into biodata-public/0086

## Outcome

No two public types share the names `ProteinSite` or `CopyChange`, and one record states a publisher's entry where four did. Every value written today keeps the same JSON.

Depends on: 0076
Depends on: 0077
Depends on: 0078

## Starts from

`ProteinSite` in `crates/biodata/src/hgvs/protein.rs`; `CopyChange` in `alteration/cytogenetic.rs`; `DrugDiseaseReference` and `DrugNativeTarget` in `drug/native.rs`; `GwasTrait` in `gwas/records.rs`; `PublisherRecord` in `variant/statement/record.rs`; `schemas/ids.json`.

## Behavior

1. `hgvs::ProteinSite` becomes `hgvs::ProteinPosition`. The top-level `ProteinSite` keeps its name.
2. `alteration::CopyChange` becomes `alteration::GainOrLoss`. The top-level `CopyChange` keeps its name.
3. `DrugDiseaseReference`, `DrugNativeTarget` and `GwasTrait` are replaced by `PublisherRecord`, which gains an optional `label`. Keep the GWAS rule that takes the namespace from a term's checked spelling.
4. No alias stays for an old name (`sdlc/decisions/2026-10-31-biodata-makes-no-backwards-compatibility-promises.md`).

PM decision (2026-12-19): `ProteinStructureRef` and `OrcidExternalId` stay separate, because they carry facts the others don't.

## Keeps

- JSON bytes for every value that can be written today. Field names, enum values and refusal codes in `hgvs` don't change, because one consumer serves them publicly.
- `crates/biodata/tests/hgvs_layout.rs` passes with only the renamed type.

## Proof

- Existing JSON tests for each affected record pass with the same expected bytes.
- Tests show that a value with and without a label round-trips, and that a GWAS term without a known spelling still states an unknown namespace.
- `relay ticket check` passes.
- The handoff holds the schema difference: each schema ID, title, definition name and optional field that changes. Consumers publish schemas built from these types, so matching values alone are not enough.

## Lands

The PM sends the schema difference to the consumer whose published schemas change, and lands this only after that consumer agrees.

## Defers

Removing types that no consumer compiles against is a separate ticket.
