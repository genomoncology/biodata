# 0088 — The strict HGVS reader refuses four invalid forms

Status: OPEN.

## Outcome

`hgvs::parse` refuses four forms that HGVS 21.1.5 calls invalid and that it accepts today. `parse_loose` reads `X` written for a stop, and says that it did.

A public service needs this before it launches. `p.Trp24X` from a writer who meant a stop comes back as `p.Trp24Xaa`, an unspecified amino acid, with no warning.

Depends on: 0078

## Starts from

`crates/biodata/src/hgvs/mod.rs`, `nucleotide.rs`, `protein.rs` and `loose.rs`; `crates/biodata/src/residue.rs`; the alteration shorthand in `crates/biodata/src/alteration/coding.rs`, which shares this parser.

## Behavior

1. Read the standard's own page for each form before changing it, and cite the page in the report. If the page doesn't settle one, leave it and tell the PM.
   - A negative genomic position, such as `g.-1A>G`.
   - A protein extension whose new start is written without its required form, such as `p.Met1Valext-4`.
   - A coding change on an LRG that doesn't name its transcript, such as `LRG_199:c.357+1G>A`.
   - A one-letter `X` in a protein change, such as `p.Trp24X` and `p.(Trp24X)`.
2. `hgvs::parse` refuses each one the page confirms, with a named code and a span. Look for the same fault in neighboring forms, such as other molecules with no negative positions.
3. Three-letter `Xaa` keeps reading as an unspecified amino acid wherever HGVS allows it.
4. `parse_loose` reads a final `X` in a single-residue change as `Ter` and names the rewrite, so a caller can show both spellings. It takes the three-letter and one-letter spellings, `p.Trp24X` and `p.W24X`, with or without the prediction parentheses. Old reports write stops both ways. Where the text doesn't settle whether a stop or an unspecified amino acid is meant, it refuses as ambiguous.
5. A stated base or sequence after `del` or `dup` stays readable in `hgvs::parse`. ClinVar writes it.
6. If the alteration shorthand relies on `X`, keep what it reads today and tell the PM.

## Keeps

- Every other text gives the same outcome, value and JSON, and `crates/biodata/tests/hgvs_layout.rs` is unchanged.
- No other breaking change joins this ticket.

## Proof

- Integration tests cover each refused form, its valid neighbor, `Xaa`, and `X` through both readers. They fail on current main.
- `relay ticket check` passes. The handoff lists every input form whose outcome changes, and every new code. It also lists every public type, field and function that changed since `3d2e7d1`, because two consumers move from that commit to this one.

## Lands

The PM sends the commit and the list of newly refused forms to every consumer.
