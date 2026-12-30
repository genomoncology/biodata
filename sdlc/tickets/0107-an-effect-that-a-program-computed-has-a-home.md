# 0107 — An effect that a program computed has a home

Status: OPEN.

Wave A. What two consumers need before they can send an effect that they computed themselves.

## Problem

`TranscriptConsequence` is a publisher's statement: it demands an attribution (`annotation.rs:156`) and at least one consequence term (`:173`). A program that computes the effect of a change on a transcript has no publisher to name, and no term fits a change across several exons or in a promoter. The type is frozen by the decision of 2026-12-13.

## Wanted

- **A computed effect has a home,** beside `TranscriptConsequence` or in one record that serves both. Decide it in the type review; there may be only one way to say one thing. It holds:
  - the transcript and its strand (`Strand` exists);
  - the consequence terms, possibly none;
  - the protein's state: `known`, `unknown`, `absent`, `refused`. `absent` means only that there is none, as in an intron. `refused` comes with the program's own code. An unknown one may still have a name, such as `NP_000050.3:p.(Met1?)`;
  - who computed it, with version, instead of a publisher.
- **Where in the transcript:** `Region` gets the bases to each end, each optional by itself. The rule stands beside the field: in an exon the first and the last base are 0, in an intron they are 1, as in `c.100+1`.
- `TranscriptRegion` (`transcript_region.rs:19`) and `Region` (`:104`) say the same thing. One stays, with the JSON that `Region` has today.
- **A word to add:** `SO:0001567`, stop retained (4,391 rows on GRCh38, 4,497 on GRCh37).

## Proof

- Real effects from two consumers, as made-up copies: a missense change, a start loss, an intron, a change across two exons, a promoter, a refused protein.
- For each: written, read back, and compared field by field.
- Every `TranscriptConsequence` that can be read today gives the same value and the same JSON.

## Type review

To be answered by the builder's team before the build, and decided by BioData's PM: [the five questions](../type-review.md).
