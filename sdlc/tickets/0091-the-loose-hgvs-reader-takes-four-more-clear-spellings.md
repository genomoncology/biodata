# 0091 — The loose HGVS reader takes four more clear spellings

Status: COMPLETE.
Landed: 1c1dd1255033cd1c3135526ab1517b6fe6ca930b

## Outcome

`hgvs::parse_loose` reads four more kinds of loosely written name that have one clear meaning, and names each departure. A consumer reads them today with its own repairs, which it wants to delete. `hgvs::parse` still refuses them all.

Depends on: 0090

## Starts from

`crates/biodata/src/hgvs/loose.rs`; `location`, `distance` and `NaCode::RangeIdentityUnsupported` in `nucleotide.rs`; `crates/biodata/tests/hgvs_loose.rs`. On `419b1cc` both readers refuse every form below.

## Behavior

1. **Unchanged range with its bases.** `g.5986449_5986450CG=` reads as `g.5986449_5986450=`. The departure keeps the stated bases and says whether the range confirms their number. A wrong number is refused as a contradiction, as for inverted bases.
2. **A range with equal ends.** `c.270_270delT` reads as `c.270delT`, and the same for `dup`, `delins` and other edits that the strict reader takes at one position. An insertion still needs two positions and stays refused.
3. **A substitution that changes nothing.** `c.215C>C` reads as `c.215C=`, and `p.Gly12Gly` or `p.G12G` as `p.Gly12=` or `p.G12=`. HGVS writes an unchanged base or residue with `=`.
4. **Reversed ends inside one intron.** `c.7-2_6+2del` reads as `c.6+2_7-2del`. Read it only when the first end counts back from base N+1, the second counts forward from base N, and the swapped text passes the strict reader. Every other reversed range stays refused: `c.76_8del` may be short for `c.76_78del`, and on a circular sequence a reversed range crosses the origin.
5. **Inversions.** Lower-case DNA bases after `inv` are accepted, since the bases are removed anyway, and the departure keeps them as written. An inversion of one base, `c.10inv` or `c.10_10inv`, reads as an inversion at that position. HGVS defines an inversion as more than one nucleotide, so no strict spelling exists without the reference base. Say so in the descriptions of `spelling()` and `hgvs()`, as for `OutsideTranscript`.
6. An inversion whose stated length or bases contradict its range stays refused as `hgvs.claim_contradiction.invalid`. One of the two claims is wrong, and the text doesn't say which.
7. One departure at most, as today. Name each departure for what the writer did, with named fields.

## Keeps

- `hgvs::parse` gives the same outcome, value and JSON for every text. `c.(100_101)del` keeps its uncertain range.
- `parse_loose` gives the same outcome for every text outside items 1 to 5.
- `alteration::parse` and `crates/biodata/tests/hgvs_layout.rs` are unchanged.

## Proof

- Integration tests cover each form, its refused neighbors and each departure's JSON. They fail on current main.
- The published-names test from ticket 0090 still passes.
- The full `relay ticket check` gate passes on the pushed commit. The handoff names the job and lists each form with its departure.

## Lands

Add the changes since `419b1cc` to this ticket's Report. The PM sends the commit and the Report to the consumers.

## Report

Since `419b1cc`, only the opt-in HGVS reader changes behavior. The strict reader, alteration shorthand and value layouts are unchanged. The departure and loose-value JSON schemas and TypeScript declarations include the following choices. The original spelling remains in `Parsed.source`.

| Source | Loose spelling | Departure in JSON |
| --- | --- | --- |
| `g.5986449_5986450CG=` | `g.5986449_5986450=` | `range_identity_bases` with `bases` and `check` |
| `c.270_270delT` | `c.270delT` | `equal_endpoints` for edits valid at one position |
| `c.215C>C`, `p.Gly12Gly`, `p.G12G` | `c.215C=`, `p.Gly12=`, `p.G12=` | `unchanged_substitution` |
| `c.7-2_6+2del` | `c.6+2_7-2del` | `reversed_intron` only for opposing offsets from consecutive anchors |
| `g.23_25invcGt` | `g.23_25inv` | Existing `inversion_bases` keeps `cGt` and the length check |
| `c.10inv`, `c.10_10inv` | `c.10inv` | `single_base_inversion` |

`unchanged_substitution` requires a single known base or residue. Matching DNA or RNA ambiguity codes and matching `Xaa`, `Asx` or `Glx` keep their original refusals. The reader still accepts matching `Ter`, `Sec` and `Pyl`.

A length check is `checked` when the position establishes the count and `unchecked` when the distance is unknown. Conflicting counts or sequence lengths give `hgvs.claim_contradiction.invalid`. No reference sequence is consulted. A one-base inversion needs a reference base to write a strict substitution. Like `outside_transcript`, it has a loose spelling that the strict reader refuses. Removing an additional matching claim such as the length in `g.41inv1` would require a second departure and stays refused.
