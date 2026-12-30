# 0107 — An effect that a program computed has a home

Status: OPEN.

Wave A. What two consumers need before they can send an effect that they computed themselves.

## Problem

`TranscriptConsequence` is a publisher's statement: it demands an attribution (`annotation.rs:156`) and at least one consequence term (`:173`). A program that computes the effect of a change on a transcript has no publisher to name, and it may name no term. The type is frozen by the decision of 2026-12-13.

## Wanted

Where in the transcript the change lies, with the bases to each end, is ticket 0109.

- **A computed effect has a home in `TranscriptConsequence`,** which then has exactly one origin: a publisher, or a program with its version. With a publisher all stays as strict as today. The JSON schema refuses both and neither, as the type does. The record holds:
  - the transcript and its strand (`Strand` exists);
  - the consequence terms, possibly none;
  - the protein's state: `known`, `unknown`, `absent`, `refused`. `absent` means only that there is none, as in an intron. `refused` comes with the program's own code. An unknown one may still have a name, such as `NP_000050.3:p.(Met1?)`;
  - who computed it, with version, instead of a publisher.
- **Four words to add:** `SO:0001567` stop retained (4,391 rows on GRCh38, 4,497 on GRCh37), `SO:0001631` before the transcript, `SO:0001632` after it, and `SO:0001577` for a deletion or insertion over the border of an exon.

## Proof

- Real effects from two consumers, as made-up copies: a missense change, a start loss, an intron, a change across two exons, a promoter, a refused protein.
- For each: written, read back, and compared field by field.
- Every `TranscriptConsequence` that can be read today gives the same value and the same JSON.

## Type review

To be answered by the builder's team before the build, and decided by BioData's PM: [the five questions](../type-review.md).
