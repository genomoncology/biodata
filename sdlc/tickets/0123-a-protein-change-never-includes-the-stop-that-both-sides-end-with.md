# 0123 — A protein change never includes the stop that both sides end with

Status: OPEN.

## Problem

`peptide::replacement` and `peptide::difference` can write a deletion-insertion whose range ends at the stop and whose new amino acids end with a stop too, such as `Ala2_Ter4delinsGlyTer`. The HGVS reader refuses that name, and since `ProteinChange` checks its JSON it refuses the JSON as well, so a value that this crate made can't be read back by it.

**The reader is right.** A protein that ends with a stop before and after hasn't changed at the stop. HGVS names only the amino acids that differ, so this is `Ala2_Xaa3delinsGly`, as `difference` writes it already when the two peptides are compared to their ends.

Seen through a service that uses this function, for a coding change that replaces the last codons and brings its own stop: `NM_004985.5:c.547_565delinsGGTTAA` gives `NP_004976.2:p.(Thr183_Ter189delinsGlyTer)`. It should give `p.(Thr183_Met188delinsGly)`. 22 of 1,353 such made-up changes at the end of KRAS were named that way.

## Wanted

One rule: **a stop that both sides end with isn't part of the change.** `replacement` takes it off both sides before it decides what kind of change it is. So one amino acid that is left becomes a substitution, none new a deletion, none old an insertion, as for any other range.

A range that reaches the stop while the new amino acids don't end with one has lost its stop. `replacement` can't name that, and says so with the refusal it has for missing context, unless a case in the tests shows that somebody relies on another answer. Then stop and ask.

## Proof

- Fails first: `replacement` and `difference` for the case above, for one that leaves a substitution, one that leaves a deletion, and one that leaves an insertion before the stop.
- For all pairs of short peptides (3 to 5 amino acids of an alphabet of three, with and without a stop): what `replacement` and `difference` return can be written, read back from text and from JSON, and applied to the old peptide gives the new one up to its first stop.
- Unchanged: every existing test of `peptide.rs`, and the names of a new stop inside the protein, such as `Pro578_Lys579delinsLeuTer`.

## Not here

The consumers' pins. They get it with the next joint move.
