# 0109 — Where in an exon or intron a change lies

Status: OPEN.

Wave A. Cut out of 0107, so that each has one rule.

## Problem

Two consumers know how far a change lies from the ends of its exon or intron, and `Region` (`crates/biodata/src/transcript_region.rs`) has no place for it. `TranscriptRegion` beside it says nearly the same thing a second time, without JSON.

## Wanted

- **`Region` gets `bases_to_start` and `bases_to_end`,** each optional by itself. Counted along the transcript from the changed base nearest to that end. An exon's own first and last base are 0, an intron's are 1, as in `c.100+1`. The rule stands beside the fields. An insertion counts from its neighbor farther from that end.
- **`TranscriptRegion` goes.** The one consumer that uses it keeps "before" and "after the transcript" for itself. A record says them as terms, `SO:0001631` and `SO:0001632`.
- What `Region` can read today gives the same value and the same JSON.

## Proof

- The first and the last base of an exon, the first and the last base of an intron, a deletion of several bases, and an insertion, on both strands. Each is written, read back and compared.
- The case that fails first: the last base of an exon has `bases_to_end` 0, the next base, in the intron, has `bases_to_start` 1.
- The numbers of three real changes are compared with what a second program says.

## Type review

Answered with 0107, questions 1, 4 and 5.

Type review: yes, by BioData's PM, December 30, 2026. The two fields say something that no type holds today, their rule is written beside them, and one of two types for the same thing goes. The type is frozen only from 1.0 on.
