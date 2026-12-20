# 0092 — The loose HGVS reader takes a plus sign before a coding position and a zero offset

Status: OPEN.

## Outcome

`hgvs::parse_loose` reads two loosely written coding positions that have one clear meaning, and names the departure. A consumer gets `c.+1799T>A` and `c.1799+0T>A` from hand-typed records; another annotation service reads both as `c.1799T>A`, and the consumer wants the same answer without a repair of its own. `hgvs::parse` still refuses both, since neither is valid HGVS.

## Starts from

`position` and `step` in `crates/biodata/src/hgvs/nucleotide.rs`; `crates/biodata/src/hgvs/loose.rs`; `crates/biodata/tests/hgvs_loose.rs`. On current main both readers refuse both forms.

## Behavior

1. **A plus sign before a coding position.** `c.+1799T>A` reads as `c.1799T>A`. Also in `n.` and `r.` names, and at either end of a range: `c.+1799_+1801del` reads as `c.1799_1801del`.
2. **A zero offset.** `c.1799+0T>A` and `c.1799-0T>A` read as `c.1799T>A`: an offset of zero from base N is base N, whichever sign is written. Also at either end of a range, and in `n.` and `r.` names.
3. One departure at most, as today: a name with two such departures, or one of these and another loose spelling, stays refused. Name the departure for what the writer did, with named fields that keep the written sign.

## Must stay refused, in both readers

`c.-1799T>A` and `c.*1799T>A` keep their meaning (upstream and downstream positions), and so do `c.1799+1T>A` and `c.1799-1T>A` (intronic). `g.+1799T>A` and `g.1799+0T>A` stay refused: a genomic position has no offset. `c.+0T>A`, `c.0+0T>A`, `c.-1799+0T>A`, `c.*1799+0T>A` and `c.+-1799T>A` stay refused.

## Keeps

- `hgvs::parse` gives the same outcome, value and JSON for every text.
- `parse_loose` gives the same outcome for every text outside items 1 and 2.
- `alteration::parse` and `crates/biodata/tests/hgvs_layout.rs` are unchanged.

## Proof

- Integration tests cover each form, each refused neighbor above, and each departure's JSON. They fail on current main.
- The published-names test from ticket 0090 still passes.
- The full `relay ticket check` gate passes on the pushed commit. The handoff names the job and lists each form with its departure.

## Lands

Add the changes to this ticket's Report. The consumer moves its pin.
