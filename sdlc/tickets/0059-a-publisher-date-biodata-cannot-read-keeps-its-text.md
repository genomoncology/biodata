# 0059 — A publisher date BioData cannot read keeps its text

Status: COMPLETE.
Landed: 35c60e183293853020e0cb4437c0b3d60b2593bb

## Outcome

BioData has one publisher date value that holds a `PartialDate` when the publisher's text reads as one and keeps the text, marked unreadable, when it does not, and every BioData record field holding a publisher date can carry it, so a consumer never drops a date's text.

## Why

A consumer's rule (decided 2026-12-13): a publisher's vocabulary value the consumer cannot read, dates included, is kept as text. About 30 consumer sites drop a date's text today because the record field holds only `PartialDate`.

## Starts from

`PartialDate` and the adverse-event `ReportDate`, which already has this shape for one family.

## Decisions

- Generalise `ReportDate` or build the general value on it; do not add a second form beside it.
- A readable date serialises exactly as today wherever the field's JSON allows it; where it cannot, the handoff lists each changed field.
- Prefer forms that keep existing Rust APIs; if a change breaks one, say which in the handoff, because a second consumer reads these types.
- A minor version, tagged as the next minor release after 0058; publishing to the registry waits.

## Proof

Unit tests: a readable date round-trips as today; an unreadable one keeps its text with the unreadable status; regenerated schemas show the value. `make gate` through `relay ticket check`.

## Defers

Nothing.

## Depends on

Depends on: 0058
