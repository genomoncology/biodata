# 0072 — Rename colliding public types and keep BioData unpublicized for now

Status: COMPLETE.
Landed: 25349cfdd9044d0d6e09908679a9d88e65ad5d51

## Outcome

`Coding`, `Identifier`, `IdentifierNamespace`, `Concept`, `Code`, and `InputCode` are renamed to `FrameworkCode`, `SourceIdentifier`, `SourceIdentifierNamespace`, `SourceConcept`, `RefusalCode`, and `InputRefusalCode` across the crate, public schemas, TypeScript bindings, reconciliation record, and tests; `sdlc/decisions/` and `sdlc/plan.md` record the 2026-12-14 decision to keep BioData unpublicized behind a pinned commit for now and document the architecture items to settle before BioData 1.0.

## Why

Review of BioData against future clinical-record domains identified four generic top-level type names (`Coding`, `Identifier`, `Concept`, `Code`) that would collide with clinical terminology and identifier types. Because BioData has not been released publicly yet, renaming them before the first consumer release avoids breaking external users later.

## Decisions

- Ian (2026-12-14): Keep BioData hidden/unpublicized for now as an internal pinned dependency (no public tag or registry release yet), superseding the 2026-12-13 requirement to tag BioData 1.0 before the first consumer release. Keep workspace version `1.0.0-dev.1`.
- Ian (2026-12-14): Rename the four colliding names now:
  - `Coding` -> `FrameworkCode` (schema ID `biodata.coding/1` -> `biodata.framework-code/1`; keep the JSON field name `codings` on `Term`).
  - `Identifier<T>` -> `SourceIdentifier<T>` and `IdentifierNamespace` -> `SourceIdentifierNamespace` (schema IDs `biodata.identifier-int64/*`, `biodata.identifier-nonzero-uint64/*`, `biodata.identifier-text/*`, `biodata.identifier-namespace/*` -> `biodata.source-identifier-int64/1`, `biodata.source-identifier-nonzero-uint64/1`, `biodata.source-identifier-text/1`, `biodata.source-identifier-namespace/1`; keep JSON field names `namespace` and `id`).
  - `Concept` -> `SourceConcept` (schema ID `biodata.concept/1` -> `biodata.source-concept/1`).
  - `Code` -> `RefusalCode` and `InputCode` -> `InputRefusalCode` (Rust-only; no schema ID).
- PM decision (2026-12-14): Keep all serialized JSON property names unchanged. Do not rename `Term`, `Subject`, `Method`, `Category`, `Summary`, or change the `biodata.` schema ID format.
- PM decision (2026-12-14): In `scripts/check-schema-majors.py`, add an explicit pre-release `RENAMED_FAMILIES` mapping for these six schema families so the script verifies each renamed family exists in current schemas (and compares its wire shape against the old baseline entry, requiring a major bump only if wire shape changes) while keeping `schemas/baseline/` untouched and guarding all other baseline schemas strictly. Add a unit test under `scripts/` covering `RENAMED_FAMILIES`.
- PM decision (2026-12-14): Record the 2026-12-14 decision in `sdlc/decisions/2026-12-14-biodata-stays-unpublicized-for-now.md` and update `sdlc/plan.md` to list the architecture items to settle before BioData's own 1.0 release: (1) reader compatibility across builds and wire-open extensible enums rather than requiring a common pin for public APIs, (2) stopping cascading schema major bumps from inlined shared definitions and additive open-enum values before cutting the 1.0 baseline, and (3) deciding clinical record shape ownership across consumers and placing clinical values in their own crate. Keep all text strictly public-safe (no private project names, machine names, or local paths).

## Starts from

- `crates/biodata/src/lib.rs`
- `crates/biodata/src/variant/statement/coding.rs` (`Coding`)
- `crates/biodata/src/variant/statement/mod.rs` (`Concept`)
- `crates/biodata/src/source_identifier.rs` (`Identifier`, `IdentifierNamespace`)
- `crates/biodata/src/outcome.rs` (`Code`, `InputCode`)
- `scripts/check-schema-majors.py`
- `sdlc/designs/2026-10-28-reconciliation.md`
- `sdlc/plan.md`
- `sdlc/decisions/2026-12-13-biodata-is-1-0-0-dev-until-its-first-release.md`

## Keeps

All serialized JSON payloads and field names stay byte-identical (only schema `$id`, `$defs` type keys, and Rust/TypeScript type names change); all non-renamed public APIs and parser behaviors stay unchanged; baseline major-version checking stays strict for every non-renamed family; public-text hygiene stays clean.

## Proof

Run `make update-schemas` and `make update-typescript`, verify the six renamed schemas and updated TypeScript bindings, verify `scripts/check-schema-majors.py` unit tests cover the rename map and still fail on unbumped structural changes, and pass `make gate` through `relay ticket check` on the pushed branch.

## Defers

Updating consumers to the renamed commit (separate consumer tickets); renaming `Term` or `Subject` (deferred to clinical work).
