# 0087 — HGVS repeats and unmeasured intronic positions are typed values

Status: OPEN.

Held on 2026-12-19. `sdlc/plan.md` says what starts it.

## Outcome

The strict HGVS reader reads repeated sequences and unmeasured intronic positions as typed values, as HGVS 21.1.5 allows.

Depends on: 0078
Depends on: 0086


## Starts from

`NaBody`, `NaEdit`, `Position`, `Location`, `distance` and `NaCode::RepeatUnsupported` in `crates/biodata/src/hgvs/nucleotide.rs`; `parse_loose` in `hgvs/loose.rs`; `crates/biodata/tests/hgvs_layout.rs`.

## Behavior

**Repeats**

1. A repeat holds its position or range, its repeated unit and its count. Read the forms on the HGVS page for repeated DNA sequences, for genomic, coding and noncoding references. A sequence of several units in a row keeps each unit with its count, in order.
2. A count can be exact, a range or unknown. The position and unit are available in every case. An unknown count is never zero.
3. Units given without bases, if HGVS allows them, stay readable as such.
4. When the range, the unit and a reference-free check can contradict each other, refuse. Don't compare a count with the range where HGVS says that the count describes the variant and the range describes the reference.

**Unmeasured intronic distance**

5. A position can say that it lies in the intron before or after a known exon edge, at an unknown distance. It isn't a number and isn't the exon edge itself.
6. Any length, order or adjacency that depends on that distance is unknown, not assumed.
7. The value is not converted to the form HGVS now recommends for uncertain ranges, because HGVS doesn't say that the two are equal.
8. Check in HGVS 21.1.5 whether this spelling is still allowed. If it is, `hgvs::parse` reads it. If it isn't, only `parse_loose` does, and says that it read an older form. `hgvs::parse` then keeps refusing it.

**Valid names that are called invalid**

A consumer ran all 477 names in HGVS 21.1.5 on 2026-12-19. The parser refuses 179 valid ones. Many have a code ending in `.unsupported`, which is honest. Others are called invalid:

| Form | Names | Code today |
| --- | --- | --- |
| An insertion or replacement copied from a range | 23 | `hgvs.base.invalid` |
| `pter`, `qter` and ranges that wrap around a circular sequence | 16 | `hgvs.position.invalid` |
| A stated unknown length, such as `N[15]`, and some other forms | 10 | `input.trailing.invalid` |
| RNA and other forms with a length | 5 | `hgvs.molecule.invalid` |
| A protein repeat, such as `p.(Gln18)[25]` | 1 | `hgvs.protein_edit.invalid` |

9. Every valid HGVS 21.1.5 form that this crate doesn't read is refused as unsupported, with a code naming the form. `invalid` means that the standard doesn't allow the text.
10. A test runs every name in the standard, with its version and license recorded, and checks that no valid name is refused as invalid and no invalid name parses. The standard's text is published under CC0; confirm that before adding the names.

**Scope of the typed values**

11. Read repeats of DNA, RNA and protein, and insertions and deletions with a stated unknown length, such as `N[15]`, since they share the count.

PM decision (2026-12-19): alleles and phase (52 names), sequence copied from another place (44), mosaic and chimeric states, `pter` and `qter`, fusions and the `^` alternative stay refused by name. Each needs its own value, and no consumer has asked for one.

## Keeps

- Every text that parses today gives the same value and JSON.
- The byte layout that `hgvs_layout.rs` protects. If no design keeps it, stop and tell the PM. The test changes only with the agreement of the consumer whose hot path it protects.

## Proof

- Integration tests cover each repeat form, several units, exact, range and unknown counts, unknown distance on either side of an exon, a range with one measured and one unmeasured end, each refusal and round trips.
- Every test string is composed fresh or comes from a source whose license allows it, with its origin recorded.
- `relay ticket check` passes. The handoff lists every input form whose outcome changes, and every new type, code and JSON shape.
