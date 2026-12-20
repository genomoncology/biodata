# 0092 — The loose HGVS reader takes a plus sign before a coding position and a zero offset

Status: COMPLETE.
Landed: f124c0fb4eaf6171c64d957391c8481b9119b51c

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

## Where this stands

The loose reader now reads signs on exact transcript positions. It removes only those signs from the returned spelling and never reparses that spelling to get the value.
All six zero RNA anchors keep their strict refusals. A repeated departure counts once if both kind and sign match. Positions inside an uncertain bound retain their strict grammar.
All 27 HGVS tests passed at `c6ec757`, including the published examples. Focused lint found a missing assertion message, now added. Independent review remains.

## Report

### Review fixes

At `e0aeb24`, `loose.rs:311–346` guessed location boundaries and passed edited text back through the whole grammar. Tests covered substitutions and simple ranges but missed whole RNA outcomes, unknown edits and uncertain bounds. The same fault affected predictions and both offset signs. The new tests at `6a7a67f` gave `12 passed; 3 failed`, with `Whole(NoProduct)` for `r.+0` and `PositionInvalid` for both valid loose examples.

The shared HGVS entry point in `hgvs/mod.rs` passes the optional position reader through to `nucleotide.rs`. The internal `parse.rs` value helper accepts a closure so the loose reader can keep sign spans while using the same full-input and rendering limits.

The three failing tests at `6a7a67f` passed at `c6ec757` (`15 passed; 0 failed` in the loose suite). The tests compare each accepted value with the strict value for its spelling. They cover `leading_plus` and both `zero_offset` signs at points and right endpoints before `?` and at exact endpoints beside uncertain bounds in all three transcript forms.

Since `a741d37`, the loose reader, its JSON schemas and TypeScript declarations cover these spellings in `c.`, `n.` and `r.` names. The original text remains in `Parsed.source`.

| Source | Loose spelling | Departure in JSON |
| --- | --- | --- |
| `c.+1799T>A` | `c.1799T>A` | `{"leading_plus":{"sign":"+"}}` |
| `c.+1799_+1801del` | `c.1799_1801del` | `{"leading_plus":{"sign":"+"}}` |
| `c.1799+0T>A` | `c.1799T>A` | `{"zero_offset":{"sign":"+"}}` |
| `c.1799-0T>A` | `c.1799T>A` | `{"zero_offset":{"sign":"-"}}` |
| `n.7+0_9del` | `n.7_9del` | `{"zero_offset":{"sign":"+"}}` |
| `r.7_9-0del` | `r.7_9del` | `{"zero_offset":{"sign":"-"}}` |

Either endpoint can carry the departure. The resulting spelling must pass the strict reader. Upstream, downstream and intronic positions retain their meanings.

### Independent review of `1f2c6d14197ee4feec260f65bde19015082de595`

Rejected for three faults in `crates/biodata/src/hgvs/loose.rs`. The examples below are synthetic and licensed under MIT.

1. **Zero becomes a whole RNA outcome.** The loose reader turns `r.+0`, `r.0+0` and `r.0-0` into `r.0` (`no_product`). The parenthesized forms give the predicted outcome `r.(0)`. All six should keep `hgvs.position.invalid`, as on main. Position zero does not exist. Line 321 accepts any string of digits, including zero. Lines 343–346 reparse the result without checking that it describes a position. The strict grammar reads a lone RNA zero as a whole outcome before it tries a position (`nucleotide.rs:401–413`).
2. **A trailing `?` hides the signed position.** `c.+1799?` and `c.1799+0?` give `hgvs.position.invalid` instead of `c.1799?` with `leading_plus` and `zero_offset` respectively, each with sign `+`. Likewise `c.1799_1801-0?` should give `c.1799_1801?` with `zero_offset` and sign `-`. The strict reader accepts each resulting spelling. Line 329 consumes the unknown edit (`nucleotide.rs:731`) as part of the location. This prevents lines 312–321 from recognizing the last position. All three spellings fail at points and right endpoints in `c.`, `n.` and `r.`.
3. **An uncertain left bound hides the exact right endpoint.** `c.(1797_1799)_+1801del` gives `hgvs.position.invalid`. It should give `c.(1797_1799)_1801del` with `leading_plus` and sign `+`. Only the exact endpoint needs a repair. The opposite order, `c.+1799_(1801_1802)del`, already works. Lines 329–333 stop at the opening parenthesis, so the right endpoint never reaches `signed_position`. Both zero offset signs fail there too, in all three transcript forms.

The ticket's examples and refused neighbors passed, including refusal of `c.+1799+1T>A` and combined loose spellings. The two plus signs in `c.+1799_+1801del` describe one `{"leading_plus":{"sign":"+"}}` departure, consistent with 0091 and the explicit example here. Both readers correctly refuse `c.+1799_1801+0del`. Recording only one departure would omit either the leading plus or the zero offset. Opposite zero offset signs also require separate records.

The strict path and its serialized types are unchanged. Strict outcomes, values and JSON matched `a741d37` on 856 inputs. The 528 published names passed. Both new acceptance tests failed with `PositionInvalid` against the prior parser and passed in the gate. No existing test was weakened.
