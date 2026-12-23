# 0098 — Say which kinds of change include or can touch each other

Status: OPEN.

Status: OPEN.
Worth: B, because each program that reads a test's results needs this answer, and a slip in it gives a false "not detected".
Initiative: Small fix
Files: crates/biodata/src/panel, crates/biodata/src/alteration, specs

# Say which kinds of change include or can touch each other

`PanelChange` says what a test looked for. Its doc comments already say how the kinds relate: `small_change` means all small changes, `small_insertion` includes a short duplication, and `copy_gain` says nothing about losses. No function says it, so each program that uses the type writes its own table.

## Outcome

Two questions on `PanelChange`, each a pure function:

1. **Does looking for this kind look for all of that one?** For proof that something is absent. `small_change` includes `small_insertion` and `small_deletion`. Copy number with no direction includes nothing, not even itself. `other` includes nothing.
2. **Can this kind and that one touch?** For a failure or a finding of one kind that puts the other in doubt. Copy number with no direction touches gains and losses. A gain never touches a loss. The small kinds touch each other. `other` touches everything.

Decide these from the doc comments and a source, and write each decision on the page: whether an internal tandem duplication touches a small insertion, whether a skipped exon touches a small change or a rearrangement, and whether a chromosome change touches a rearrangement or a copy number. When a source doesn't settle it: the first question says no, and the second says yes.

**An amplification gets its own kind.** `copy_gain` means more copies than normal. A laboratory that writes "not amplified" may still have seen a small gain, so a consumer that stores it as "no copy gain" says too much. Looking for a copy gain looks for amplifications too. Looking for amplifications doesn't look for every gain. The two touch. Check first that the type may grow, in `sdlc/decisions/`.

Also: `Comparison`, in the alteration scores, can be written as JSON and not read back. Let it be read, and refuse an unknown word.

## Proof

- A page in `specs/` with the whole table for both questions, every kind against every kind, each decision with its source or "ours".
- Tests that hold for every pair: if one kind includes another, they touch. Touching goes both ways. Including passes on: if A includes B and B includes C, A includes C.
- A new kind added to the list doesn't compile until both questions answer for it.
- `Comparison` reads what it writes, for each value.

Public examples only.
