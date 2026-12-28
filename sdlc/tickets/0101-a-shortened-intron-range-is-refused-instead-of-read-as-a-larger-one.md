# 0101 — A shortened intron range is refused instead of read as a larger one

Status: COMPLETE.
Landed: c31d54af08dda1d778cc5da2cfe2518cf4de6832

Worth: A, because a small splice-site deletion is read as a deletion through the start codon.

Files: `crates/biodata/src/hgvs/nucleotide.rs`, `crates/biodata/src/hgvs/loose.rs`, `crates/biodata/tests/hgvs_loose.rs`

Small fix

Kind: bug

Reported by: a second read of landed ticket 0092, seen on main at e40ef57

## Outcome

`hgvs::parse_loose` refuses a range whose start has an intron offset and whose end begins with a plus sign. Today it drops the plus and gives the name another meaning.

| Input | Read today as | What the writer may have meant |
| --- | --- | --- |
| `c.-28+1_+4del` | `c.-28+1_4del`, through the start codon | `c.-28+1_-28+4del`, four bases |
| `c.88+1_+100del` | `c.88+1_100del` | `c.88+1_88+100del` |
| `c.4+2_+15del` | `c.4+2_15del` | `c.4+2_4+15del` |
| `n.4+2_+15del` | `n.4+2_15del` | `n.4+2_4+15del` |

## Starts from

`exact_position` and `location_with_positions` in `crates/biodata/src/hgvs/nucleotide.rs`: the end of a range is read without looking at its start, so its plus always counts as a plus before a transcript position. `signed_reading` and `repair` in `loose.rs` turn the result into a value or go on to the next repair.

## Decisions

PM decision, 2026-12-27:

- The text has two readings, so it is refused as `HgvsCode::AmbiguousRewriteInvalid`, the code the reader already uses for that. No new code, field or schema. BioData doesn't complete the name for the writer: a reader never guesses between two meanings.
- The rule holds for `c.`, `n.` and `r.`, for every edit, with or without a reference or prediction parentheses, for a positive or negative offset at the start, and for a start in parentheses that has an offset, such as `c.(4+1_5-1)_+15del`.
- `c.88+1_+4del` is refused today only because 4 comes before 88. It gets the same code, so the form has one answer.
- A minus is different and does not change. `-3` is itself a standard position before the start codon, so `c.-28-5_-3del` is a valid name with one meaning.
- Mutalyzer refuses every one of these names as a syntax error at the plus sign.

## Keeps

- A plus where the start has no intron offset reads as today: `c.+1799T>A`, `c.+1799_+1801del`, `r.7_+9del`, `n.+7_9del`, `c.+7_9+2del`, `c.(1797_1799)_+1801del`.
- `hgvs::parse` gives the same answer for every text, and so do names with a written base at both ends, such as `c.88+1_100del` and `c.88+1_88+4del`.
- Schemas, bindings and JSON are unchanged.

## Proof

Write the cases first and see them fail on main: the four rows of the table and the forms under Decisions, through `hgvs::parse_loose`, each refused with the ambiguous code. The cases under Keeps, `c.-28-5_-3del` among them, pass before and after. `relay ticket check` passes.

## Lands

The PM tells the consumers which names are now refused.

## Where this stands

Loose transcript ranges now refuse an end beginning with a plus when the start carries an intron offset. The reader no longer drops that plus or tries another repair after detecting the ambiguity. Strict parsing is unchanged.

On 5782be2 with only the test changes, all 15 inputs in `refuses_ambiguous_intron_range_ends` missed the expected code. The other 15 loose tests passed, including the expanded checks under Keeps. After the fix all 16 loose tests passed, along with 4 strict, 5 standard and 7 public corpus tests. Formatting and crate Clippy passed.

## Report

At `nucleotide.rs:685` on 5782be2, `location_with_positions` read the second bound independently, letting `exact_position` at line 616 treat its plus as removable even when the start had an offset. The leading-plus tests covered ranges without such a start. This is the only reader that removes a leading plus. In `loose.rs`, `signed_reading` treated every parse failure as a reason to try later repairs. It now passes this refusal to `repair` before those repairs run.

The check runs before range ordering and edit parsing. The cases cover c., n. and r., both offset signs, either or both positions of an uncertain start, reversed order, a reference with prediction parentheses, deletion, duplication, inversion, deletion-insertion, insertion, substitution, identity and unknown edits. A minus or an explicit end base retains its strict meaning.

No open implementation questions. Review and the full gate remain pending.
