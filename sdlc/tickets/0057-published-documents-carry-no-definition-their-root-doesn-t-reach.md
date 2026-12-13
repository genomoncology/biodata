# 0057 — Published documents carry no definition their root doesn't reach

Status: COMPLETE.
Landed: 1027193f21ee7b311fcfa63c9cfc15e173ffa0e6

## Outcome

BioData's schema generator drops every definition that no `$ref` reaches from a document's root, transitively. No published document carries an unreached definition, and a test fails if one ever does. The workspace version is 1.1.1, and the commit core pins is tagged `v1.1.1` (decision 7: tags are routine; a crates.io release waits for Ian).

## Why

BioMCP's 1.0 adversarial review (2026-12-12, finding R3 (a), blocking): six published documents carry the unreached definitions `GeneLevel`, `GeneSubjectWire`, `RegionLevel`, `RegionSubjectWire` and `VariantRef`: `statement-7`, `subject-1`, `civic-statement-1`, `civic-common-statement-1`, `curated-implication-1` and `variant-assertion-1`. BioMCP serves `statement/7` byte for byte, so it carries a named exception that 1.0 must not ship with. BioMCP's core already prunes its own schemas the same way (its ticket 1502); its reach function is a reference.

## Starts from

BioData's schema generation and its published-document tests; the six documents above.

## Keeps

Every reachable definition and every `$id`. A document whose only change is dropped unreached definitions keeps its version.

## Proof

The new test fails before the change on the six documents and passes after; the gate.

## Report

- The generator (`scripts/checked_in_schemas.py`, `drop_unreached_definitions`) now drops every `$defs` entry that no `$ref` reaches from the document root, following references inside reached definitions and inside any keyword (`allOf`, `oneOf`, `anyOf`, `items`, properties). A document left with no definitions loses its empty `$defs`. `scripts/test_checked_in_schemas.py` covers it through `schema_files`.
- `crates/biodata/tests/published_schemas.rs` checks every document `schema::published()` returns with its own reach function, written independently of the generator's, and fails naming each document and its unreached definitions.
- Regenerated: the six named documents, in both `schemas/` and the crate's copy, lose exactly `GeneLevel`, `GeneSubjectWire`, `RegionLevel`, `RegionSubjectWire` and `VariantRef`; nothing else in them changes, and every `$id` and version stays. Their TypeScript declarations lose the five matching private `Def_` aliases. No other document changes.
- The workspace version is 1.1.1 in `Cargo.toml` and `Cargo.lock`. The lander tags `v1.1.1`.
