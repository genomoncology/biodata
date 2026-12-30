# 0103 — The HGVS reader reads a repeat with an exact count

Status: OPEN.

## Problem

The strict HGVS reader refuses every repeat with `hgvs.repeat.unsupported`. ClinVar writes about 6 in 1,000 of its titles as a repeat with an exact count, such as `NM_003491.4:c.586GAG[1]`. The second consumer asked for these. Ticket 0087 covers repeats as a whole and stays held; this one takes its simplest part.

## Change

Read a DNA repeat of one unit with an exact count, for genomic, coding, noncoding and mitochondrial references:

| Text | Location | Unit | Count |
|---|---|---|---|
| `NM_003491.4:c.586GAG[1]` | 586 | GAG | 1 |
| `NM_002111.8:c.52CAG[20]` | 52 | CAG | 20 |
| `NC_000004.12:g.3074877CAG[20]` | 3074877 | CAG | 20 |
| `NM_003491.4:c.586_588[1]` | 586 to 588 | not stated | 1 |

- A new value of `NaEdit`, so that code which matches on all values stops compiling until it decides. The location stays where every other edit has it.
- The value holds what the text says: the unit, if stated, and the count. It says nothing about the reference: not how many units are there, nor whether the change is a gain or a loss.
- A text with one position and no unit is refused, since nothing says what is repeated.
- A range together with a unit: read it only if HGVS 21.1.5 allows that form. Then refuse it when the length of the range is known and isn't a multiple of the unit's length.
- A count of zero stays refused, unless HGVS 21.1.5 gives it a meaning.

Still refused with today's code: a range of counts or an unknown count, several units in a row, repeats of RNA and protein, and `N[15]` in insertions.

## Keeps

- Every text that parses today gives the same value and the same JSON.
- `crates/biodata/tests/hgvs_layout.rs` stays as it is: no value grows.
- A refusal carries no source text.

## Proof

- The page in `specs/` that covers nucleotide changes first, then the code. Cases for each row above, each refusal, and text to value to text without a difference.
- The licensed corpus: a list of how many names change from refused to read, and none in the other direction.
- `alteration` either carries the new value or refuses it by name. It never reads it as another change.
- Schemas regenerated, with the list of those that take a new major version.
- `public-scan` says 0 before each push. The PM reviews, and lands it.
