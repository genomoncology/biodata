# 0087 — HGVS repeats and unmeasured intronic positions are typed values

Status: OPEN.

Held on 2026-12-19. `sdlc/plan.md` says what starts it.

## Outcome

The strict HGVS reader matches HGVS 21.1.5 where consumers found that it doesn't. It reads repeated sequences and unmeasured intronic positions as typed values, and refuses four forms that the standard calls invalid.

Depends on: 0078
Depends on: 0086

Waits for a consumer's list of HGVS 21.1.5 forms that are still unread. The PM adds the ones that belong in this design before work starts, so the value changes once.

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

**Forms accepted today that HGVS calls invalid**

9. A consumer's run of every name in HGVS 21.1.5 found these four. Read the standard's own page for each before changing it, and cite the page in the report. If the page doesn't settle one, leave it and tell the PM.
   - A negative genomic position, such as `g.-1A>G`.
   - A protein extension whose new start is written without its required form, such as `p.Met1Valext-4`.
   - A coding change on an LRG that doesn't name its transcript, such as `LRG_199:c.357+1G>A`.
   - `X` as a stop, such as `p.Trp24X`.
10. `hgvs::parse` refuses each one the page confirms, with a named code and a span. Look for the same fault in neighboring forms, such as the other molecules with no negative positions.
11. Real reports still write `X` for a stop, so `parse_loose` reads it as `Ter` and names the rewrite. `X` can also mean an unspecified amino acid. Where the text doesn't settle which one is meant, refuse it as ambiguous.
12. A stated base or sequence after `del` or `dup` stays readable in `hgvs::parse`. ClinVar writes it.
13. Check the alteration shorthand, which shares this parser. If it relies on `X` as a stop, keep what it reads today and tell the PM.

## Keeps

- Every text that parses today gives the same value and JSON, except the forms that item 9 confirms as invalid.
- The byte layout that `hgvs_layout.rs` protects. If no design keeps it, stop and tell the PM. The test changes only with the agreement of the consumer whose hot path it protects.

## Proof

- Integration tests cover each repeat form, several units, exact, range and unknown counts, unknown distance on either side of an exon, a range with one measured and one unmeasured end, each refusal and round trips.
- Every test string is composed fresh or comes from a source whose license allows it, with its origin recorded.
- A test for each refused form, its valid neighbor, and `X` through both readers.
- `relay ticket check` passes. The handoff lists every input form whose outcome changes, and every new type, code and JSON shape.

## Lands

Newly refused text can change a consumer's answers. The PM sends the list of forms to every consumer before this lands.
