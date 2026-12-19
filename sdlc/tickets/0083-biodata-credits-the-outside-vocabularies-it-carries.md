# 0083 — BioData credits the outside vocabularies it carries

Status: COMPLETE.
Landed: ff4068321310cbad92173286caff1b7a73d0337d

## Outcome

The README and a notice file inside the crate credit every outside vocabulary whose codes or words BioData carries, with its license and version where it has one.

## Why

The crate carries Sequence Ontology, Human Phenotype Ontology and Experimental Factor Ontology codes. Neither its README nor its license file credits them. The repository is public.

## Behavior

- List every outside vocabulary whose codes, labels or definitions appear in `crates/biodata/src`, with what is used, its license, the link read and the credit it asks for.
- Say that those parts stay under their own licenses and not under this repository's MIT license.
- The notice file ships in the packaged crate.
- Where two official pages disagree, as they do for the Sequence Ontology (CC BY 4.0 and CC BY-SA 4.0), meet the stricter one and say so.
- If a license doesn't allow what the crate carries, change nothing and tell the PM at once.

## Proof

- The packaged crate's file list contains the notice.
- `relay ticket check` passes.

## Defers

LOINC's notice arrives with its first code (`sdlc/decisions/2026-12-19-loinc-codes-may-sit-on-biodata-values.md`).
