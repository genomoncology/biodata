# 0030 — move-disease-and-article

Status: COMPLETE.
Landed: 1a30be82fe0f50ae752e549ab8a6935b888b2ef8

Milestone: 3

## Outcome

BioData has a disease record and an article record (header and card, MeSH headings, publication relations including corrections), moved from BioMCP's types with BioData's own names, no display words, and schemas. The move list (`sdlc/designs/2026-11-01-neutral-types-left-in-biomcp.md`) is updated.

## Why

Review finding 1 (lab-business-strategy `analysis/biodata-review-2026-12/review.md` and `weighing.md`): BioData has no disease or article record, and its README claimed both. Ruling: `sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`.

## Proof

- Proof: BioMCP core ticket 1396 builds on them.
- Proof: the repo's handoff check through `pm job` on the handed-off revision.

## Changes

- Changes: as the outcome names.
