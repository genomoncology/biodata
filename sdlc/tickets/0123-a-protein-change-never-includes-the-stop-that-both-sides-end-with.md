# 0123 — A protein change never includes the stop that both sides end with

Status: COMPLETE.
Landed: 4fefa6e4c8f6e1c80fe3688445f8d6f57517fff4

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

## Where this stands

Built, waiting for review.

- **Doubt 1: a range that ends just before the old stop keeps the new stop,** as this ticket asks for a new stop inside the protein. So one new peptide can have two names: `MAG*` to `MK*` is `Ala2_Gly3delinsLysTer` for a range up to Gly3 and `Ala2_Gly3delinsLys` for one up to the stop.
- **Doubt 2: `replacement` given only a stop for the whole tail returns a deletion** (`Ala2_Gly3del`), as this ticket says. HGVS's [substitution page](https://hgvs-nomenclature.org/stable/recommendations/protein/substitution/) calls that `Ala2Ter`. `difference` already does, and never asks `replacement` there.
- **Changed:** where the range ends with the old stop, `replacement` takes off the stop and the residues right before it that both sides share. Without those residues, `MAG*` to `MKG*` would be `Ala2_Gly3delinsLysGly`, not `Ala2Lys`. A lost stop is `peptide.context.unsupported`; a stop for a stop, or an insertion before residue 1, is `peptide.input`. `difference` needed no change of its own.
- **HGVS:** a [deletion-insertion](https://hgvs-nomenclature.org/stable/recommendations/protein/delins/) lies "between the translation initiation (start) and termination (stop) codon", and one residue for one other is a substitution. A changed stop is an [extension](https://hgvs-nomenclature.org/stable/recommendations/protein/extension/), which comes first: `difference` names residues added right before the stop that way, as before. `replacement` names them `Gly3_Ter4insLys`.
- **Pairs:** 702 peptides, 492,804 pairs. `difference` changed its name for 39,582 pairs, only where the range reaches the stop, and there it now equals the comparison to the ends. `replacement` over the whole tail changed for 246,051: 122,850 had an unreadable name though both end with a stop, 123,201 lost the stop and are refused.
- **Nobody relies on the old names:** no test or caller found expects a range that ends with the stop, and the reader's tests refuse one.
- **Not run:** the landing gate, the other test files, and the KRAS example through the service.
