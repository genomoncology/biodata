# 0089 — The loose HGVS reader reads ClinVar's positions before a transcript

Status: OPEN.

## Outcome

`hgvs::parse_loose` reads a negative position on a non-coding transcript, such as `NR_132272.1:n.-437A>G`, keeps the number as typed, and reports that it lies before the transcript's first base. `hgvs::parse` still refuses it.

HGVS 21.1.5 doesn't allow such a position, but ClinVar publishes them and other common HGVS software reads them. A consumer replacing that software needs one reader for both.

Depends on: 0088

## Starts from

`crates/biodata/src/hgvs/loose.rs` and `mod.rs`; `PositionAnchor::Upstream` in `nucleotide.rs`, which already holds the value; `hgvs_loose.rs` and `hgvs_strict.rs` in `crates/biodata/tests/`; the eight ClinVar rows with `hgvs.negative_position.invalid` in `crates/biodata/tests/corpora/reviewed-differences.tsv`.

## Behavior

1. `parse_loose` accepts a negative `n.` anchor wherever the shared grammar reads one, including ranges and stated deleted or duplicated bases. The value and its display keep the position as written. Nothing is renumbered or moved.
2. The result names this as `OutsideTranscript`.
3. Nothing is rewritten in this case, so `Rewrite` no longer fits. Rename it to `Departure`, meaning how the text departs from strict HGVS, with `LooseHgvs::departure()` and the matching JSON field, schema and TypeScript. Leave no alias. No consumer uses the loose reader yet.
4. `LooseHgvs::spelling()` and `hgvs()` say in their descriptions that, for `OutsideTranscript` alone, the strict reader refuses the spelling.
5. Negative `g.`, `m.` and `o.` positions stay refused by both readers. So does `n.*5`.
6. One departure at most, as today. A negative `n.` position together with another departure is refused.

## Keeps

- `hgvs::parse` gives the same outcome, value and JSON for every text.
- `parse_loose` gives the same outcome for every other text. Only the renamed type and field change its JSON.
- `crates/biodata/tests/hgvs_layout.rs` is unchanged.

## Proof

- An integration test fails on current main. It covers a substitution, a range, a stated duplication, an insertion, a range that crosses into positive positions, and each refusal in items 5 and 6.
- The eight ClinVar corpus rows read through `parse_loose` and display as written.
- A test shows that `HgvsText` keeps `NR_132272.1:n.-437A>G` exactly as published. A record that carries published text must never fail because the strict reader refuses the name.
- The full `relay ticket check` gate passes on the pushed commit, and the handoff names the job.

## Lands

Update the Report in ticket 0088, so that it still lists every change since `3d2e7d1` and has the new names. The PM then sends the commit to the consumers.
