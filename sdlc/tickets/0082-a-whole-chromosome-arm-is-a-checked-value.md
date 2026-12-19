# 0082 — A whole chromosome arm is a checked value

Status: WITHDRAWN.

Reason: Merged into biodata-public/0085

## Outcome

A whole chromosome arm, such as `5q`, is a checked value with its own type, beside `Cytoband`.

## Starts from

`Cytoband` in `crates/biodata/src/id`; `Chromosome` in `reference.rs`; `Arm` in `iscn/types.rs`.

## Behavior

- The value holds a chromosome and an arm. It reads and writes the plain form, such as `5q` or `Xp`, and gives the chromosome and arm back.
- A band, a `chr` prefix, an unknown chromosome or a missing arm is refused.
- A caller can ask whether a `Cytoband` lies on the arm.
- Reuse the existing arm type. Don't add a second.

PM decision (2026-12-19): `Cytoband` keeps refusing an arm, so a consumer that expects a band never receives something wider.

## Proof

- An integration test covers autosomes, X and Y, each refusal, the band check for the matching arm, the other arm and another chromosome, and JSON both ways.
- `relay ticket check` passes.
