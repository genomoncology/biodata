# Alteration names

An alteration is a change in a gene, in a chromosome or across a whole sample. People write the same change in many ways. This page shows what BioData understands from a name, and what it refuses to guess.

Every row below is checked against the code whenever the code changes. If they disagree, the check fails. Where a name starts with `GENE`, put any gene there.

## How to read a table

- **Name** is the text BioData was given.
- **Answer** is one of three:
  - *read*: BioData understood the whole name.
  - *not supported*: BioData recognizes this kind of name but has no way to record it.
  - *not valid*: the name is broken or contradicts itself.
- **Written back as** is the usual spelling of what was read. A dash means nothing was read.
- **Says** lists the recorded parts that matter to the question, not every part. The part names are the ones in BioData's data, so some are technical. The text above each table explains them.

`not given` means the name didn't say, so nothing is recorded: not a yes, a no or a guess.

For a refused name, **Says** has two things:

- `code` is the reason, as a fixed label that programs use.
- `at` is the text where reading stopped, copied from the name. It is never a position or a count. `at = the end` means something is missing at the end, and `at = a space` means reading stopped at a space.

## 1. Do two spellings mean one thing?

Yes, when only the spelling differs. The `p.` in front is optional, and an amino acid can have its one-letter or three-letter code: `V` is `Val`, `E` is `Glu`. A different amino acid is a different change.

`subject` is the gene, `residue` is the original amino acid, `position` is where it sits, and `to` is what it becomes.

Source: the [HGVS naming rules](https://hgvs-nomenclature.org/stable/recommendations/general/) allow both codes. Leaving out `p.` is everyday shorthand that BioData also reads.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `BRAF V600E` | read | `BRAF V600E` | `subject = BRAF`<br>`residue = Val`<br>`position = 600`<br>`to = Glu` |
| `BRAF p.V600E` | read | `BRAF V600E` | `subject = BRAF`<br>`residue = Val`<br>`position = 600`<br>`to = Glu` |
| `BRAF p.Val600Glu` | read | `BRAF V600E` | `subject = BRAF`<br>`residue = Val`<br>`position = 600`<br>`to = Glu` |
| `BRAF V600K` | read | `BRAF V600K` | `subject = BRAF`<br>`residue = Val`<br>`position = 600`<br>`to = Lys` |

## 2. Is anything added that wasn't written?

No. A name can end with its origin in brackets: `(somatic)`, a change that arose during life, or `(germline)`, one a person was born with. It can follow any spelling. BioData keeps the origin when it is written, and never works one out from the gene or the change.

Source: BioData's own rule: [keep what is written and add nothing](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `BRAF V600E` | read | `BRAF V600E` | `origin = not given` |
| `BRAF V600E (somatic)` | read | `BRAF V600E (somatic)` | `origin = somatic` |
| `BRAF p.V600E (germline)` | read | `BRAF V600E (germline)` | `origin = germline` |

## 3. Which exons does a range cover?

An exon is a numbered section of a gene. A range covers the first exon, the last exon and every exon between them. The smaller number comes first. Every kind of change that can name one exon can name a range. A range written backwards is refused, because BioData won't guess which number is the slip. It stops at the second number, which should be the larger one.

Source: BioData's own rule: [never guess between two meanings](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `GENE Exons 2-4 Loss` | read | `GENE Exons 2-4 Loss` | `exons.first = 2`<br>`exons.last = 4` |
| `GENE Exons 4-2 Loss` | not valid | — | `code = alteration.event.invalid`<br>`at = 2` |
| `GENE Exons 2-4 Deletion` | read | `GENE Exons 2-4 Deletion` | `category = deletion`<br>`exons.first = 2`<br>`exons.last = 4` |
| `GENE Exons 4-2 Deletion` | not valid | — | `code = alteration.event.invalid`<br>`at = 2` |

## 4. Are two kinds ever treated as one?

No. Loss and Deletion stay apart, and so do Fusion and Rearrangement. BioData keeps the word that was written, as the `category`, even where some people use both words for one thing.

Source: BioData's own rule: [keep what is written and add nothing](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `GENE Loss` | read | `GENE Loss` | `category = loss` |
| `GENE Deletion` | read | `GENE Deletion` | `category = deletion` |
| `GENE Fusion` | read | `GENE Fusion` | `category = fusion` |
| `GENE Rearrangement` | read | `GENE Rearrangement` | `category = rearrangement` |

## 5. What does a stain score say?

A stain score (IHC) grades how strongly a sample took up a stain, from 0 to 3+.

- `= 2+` is that one level.
- `>= 2+` is a lowest level: 2+ or anything higher.
- `Positive` is a result with no level, and BioData doesn't supply one.
- `= 2` is refused. A level above 0 needs its plus sign, and BioData won't add it. It stops at the closing bracket, where the plus sign should be.

`ihc_grade` holds two things in order: `first` is the comparison, and `second` is the level. `HER2` is the protein being stained.

Source: BioData's own rule: [never guess between two meanings](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `HER2 Expression (IHC = 2+)` | read | `HER2 Expression (IHC = 2+)` | `system = ihc`<br>`ihc_grade.first = equal`<br>`ihc_grade.second.digits = 2` |
| `HER2 Expression (IHC >= 2+)` | read | `HER2 Expression (IHC >= 2+)` | `system = ihc`<br>`ihc_grade.first = greater_or_equal`<br>`ihc_grade.second.digits = 2` |
| `HER2 Positive` | read | `HER2 Positive` | `state = positive`<br>`score = not given` |
| `HER2 Expression (IHC = 2)` | not valid | — | `code = alteration.score.invalid`<br>`at = )` |

## 6. What does a score range say?

Its two ends, and whether they were written with a percent sign. BioData never rounds an end or adds a percent sign. The examples use TPS, the share of tumor cells that stain for the protein PD-L1.

`between.first` is the lower end and `between.second` is the upper end.

Each end is kept as `digits`, without the point, and `scale`, the number of digits after the point. So 49.999 is `49999` with a scale of `3`.

Source: BioData's own rule: [keep what is written and add nothing](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `PD-L1 Expression (TPS = 1-49.999%)` | read | `PD-L1 Expression (TPS = 1-49.999%)` | `between.first.digits = 1`<br>`between.first.scale = 0`<br>`between.second.digits = 49999`<br>`between.second.scale = 3`<br>`percent = true` |
| `PD-L1 Expression (TPS = 1-50%)` | read | `PD-L1 Expression (TPS = 1-50%)` | `between.first.digits = 1`<br>`between.first.scale = 0`<br>`between.second.digits = 50`<br>`between.second.scale = 0`<br>`percent = true` |
| `PD-L1 Expression (TPS = 1-49.999)` | read | `PD-L1 Expression (TPS = 1-49.999)` | `between.first.digits = 1`<br>`between.first.scale = 0`<br>`between.second.digits = 49999`<br>`between.second.scale = 3`<br>`percent = not given` |

## 7. What does a chromosome change say?

What happened and to which chromosome. It gives the arm and the band only when they are written. A chromosome has a short arm, `p`, and a long arm, `q`. A band is a numbered place on an arm.

- `del(7)(q31)` is a deletion at band 31 of the long arm. `band.first` is the arm. `band.second` is the band number, kept as its two digits, `3` and `1`.
- `del(7q)` is a deletion on the long arm, with no band. This short form has its own record, `arm_deletion`.
- `Monosomy 7` means one copy of chromosome 7 instead of two, with no arm and no band. `somy` is the word for how many copies there are.

`autosome` is the chromosome's number.

Source: ISCN 2016, the international rules for naming chromosome changes, for the first name. The other two are everyday short forms that BioData also reads.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `del(7)(q31)` | read | `del(7)(q31)` | `kind = deletion`<br>`chromosome.autosome = 7`<br>`band.first = q`<br>`band.second.region = 3`<br>`band.second.band = 1` |
| `del(7q)` | read | `del(7q)` | `arm_deletion.chromosome.autosome = 7`<br>`arm_deletion.arm = q`<br>`band = not given` |
| `Monosomy 7` | read | `Monosomy 7` | `somy = monosomy`<br>`chromosome.autosome = 7`<br>`arm = not given`<br>`band = not given` |

## 8. What if it can't be read?

BioData refuses it and says where. A kind of name it recognizes but can't record is *not supported*. A broken name is *not valid*. Neither is ever read as something close: Inversion isn't taken for Insertion, and a missing bracket isn't filled in.

Source: BioData's own rule: [refuse with a stated reason](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `GENE Insertion` | read | `GENE Insertion` | `category = insertion` |
| `GENE Inversion` | not supported | — | `code = alteration.inversion.unsupported`<br>`at = Inversion` |
| `BRAF V600E (somatic` | not valid | — | `code = alteration.origin.invalid`<br>`at = the end` |

## 9. Does a space change a chromosome name?

One space after a semicolon doesn't. It is an everyday habit, so the name is read as if the space weren't there, and written back without it. A space anywhere else is refused.

`t` is a translocation: two chromosomes swap pieces. The first brackets hold the chromosomes and the second hold the band where each one breaks, in the same order. `first.breakpoints` and `second.breakpoints` are the bands of the first and the second chromosome. `sub` is the number after the point in a band.

Source: BioData also reads this everyday spelling. ISCN 2016 writes no space there.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `t(11;19)(q23;p13.1)` | read | `t(11;19)(q23;p13.1)` | `first.breakpoints.first.site.location.band.second.region = 2`<br>`second.breakpoints.first.site.location.band.first = p`<br>`second.breakpoints.first.site.location.band.second.sub = 1` |
| `t(11;19)(q23; p13.1)` | read | `t(11;19)(q23;p13.1)` | `first.breakpoints.first.site.location.band.second.region = 2`<br>`second.breakpoints.first.site.location.band.first = p`<br>`second.breakpoints.first.site.location.band.second.sub = 1` |
| `t(11; 19)(q23;p13.1)` | read | `t(11;19)(q23;p13.1)` | `first.breakpoints.first.site.location.band.second.region = 2`<br>`second.breakpoints.first.site.location.band.first = p`<br>`second.breakpoints.first.site.location.band.second.sub = 1` |
| `t(11;19)(q23 ;p13.1)` | not valid | — | `code = iscn.event.invalid`<br>`at = a space` |

## 10. What does a hyphen between two bands say?

In a translocation, it says the break is somewhere from the first band to the second. Each chromosome breaks once there, so the hyphen can mean nothing else. The usual sign is `~`, and the name is written back with it. The order is kept as written.

Anywhere else BioData refuses it, because it is unclear. In a deletion it could mean that everything between the two bands is gone, or that one break is somewhere between them.

`site` is the first band and `range` is the second.

Source: ISCN 2016 for `~`. The hyphen is an everyday spelling. The refusal is BioData's own rule: [never guess between two meanings](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `t(6;9)(p21~22;q34)` | read | `t(6;9)(p21~p22;q34)` | `parts.first.breakpoints.first.site.location.band.second.band = 1`<br>`range.location.band.first = p`<br>`range.location.band.second.region = 2`<br>`range.location.band.second.band = 2` |
| `t(6;9)(p21-22;q34)` | read | `t(6;9)(p21~p22;q34)` | `parts.first.breakpoints.first.site.location.band.second.band = 1`<br>`range.location.band.first = p`<br>`range.location.band.second.region = 2`<br>`range.location.band.second.band = 2` |
| `t(6;9)(p22~21;q34)` | read | `t(6;9)(p22~p21;q34)` | `parts.first.breakpoints.first.site.location.band.second.band = 2`<br>`range.location.band.first = p`<br>`range.location.band.second.region = 2`<br>`range.location.band.second.band = 1` |
| `t(6;9)(p22-21;q34)` | read | `t(6;9)(p22~p21;q34)` | `parts.first.breakpoints.first.site.location.band.second.band = 2`<br>`range.location.band.first = p`<br>`range.location.band.second.region = 2`<br>`range.location.band.second.band = 1` |
| `del(5)(q13-33)` | not supported | — | `code = alteration.range.unsupported`<br>`at = -` |

## 11. Where does a duplication with one band end?

The name doesn't say, so BioData doesn't either. It keeps the one band that was written. It never takes that band for the whole arm.

A full name gives two bands, the start and the end. `breakpoints` lists the bands in the order written. An inversion still needs both of its bands.

Source: ISCN 2016 for two bands. One band is an everyday short form that BioData also reads. What it leaves out is BioData's own rule: [keep what is written and add nothing](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `dup(7)(q34)` | read | `dup(7)(q34)` | `kind = duplication`<br>`breakpoints.first.site.location.band.first = q`<br>`breakpoints.first.site.location.band.second.region = 3`<br>`breakpoints.first.site.location.band.second.band = 4`<br>`breakpoints.second = not given` |
| `dup(7)(q32q34)` | read | `dup(7)(q32q34)` | `kind = duplication`<br>`breakpoints.first.site.location.band.second.band = 2`<br>`breakpoints.second.site.location.band.second.band = 4` |
| `inv(7)(q34)` | not valid | — | `code = iscn.event.invalid`<br>`at = the end` |

## 12. Is "any partner" the same as "partner not known"?

No. A question mark says nobody knows which chromosome the partner is, and BioData records it as unknown. A `v` says the partner varies: any chromosome counts. BioData has no way to record that, so it refuses the name and never reads `v` as unknown.

Source: ISCN 2016 for `?`. The refusal is BioData's own rule: [never guess between two meanings](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `t(?;11)(?;q23)` | read | `t(?;11)(?;q23)` | `parts.first.chromosome = unknown`<br>`parts.second.chromosome.autosome = 11` |
| `t(v;11q23)` | not supported | — | `code = iscn.chromosome.unsupported`<br>`at = v` |

## 13. Can a subject have a number after a dot?

Yes. `CLDN18.2` is one form of the protein that the gene CLDN18 makes. BioData keeps the subject exactly as written, so the form and the gene stay apart.

A place on a chromosome can look the same. `Xp11.2` is a band on the X chromosome, not a gene, so it is refused.

Source: BioData's own rule: [keep what is written and add nothing](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `CLDN18.2 Expression` | read | `CLDN18.2 Expression` | `subject = CLDN18.2`<br>`state = expression` |
| `CLDN18 Expression` | read | `CLDN18 Expression` | `subject = CLDN18`<br>`state = expression` |
| `Xp11.2 Loss` | not supported | — | `code = alteration.subject.unsupported`<br>`at = Xp11.2` |

## 14. Do parentheses around a protein change mean something?

Yes. In HGVS, parentheses around a protein change say it is predicted rather than directly observed. BioData records that mark in `predicted`, leaves it absent when no parentheses were written, and writes the parentheses back. The `p.` prefix is optional, and the predicted protein change can pair with a coding change. Putting `p.` inside the parentheses or omitting the closing parenthesis is refused, an invalid origin suffix after a coding change stays an origin refusal, double parentheses and parenthesized protein details stay `alteration.multiplicity.unsupported`, and a predicted coding change stays `alteration.predicted.unsupported`.

Source: [HGVS protein general rules](https://hgvs-nomenclature.org/stable/recommendations/protein/general/) for `p.(...)`. Omitting `p.` is everyday shorthand that BioData also reads.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `BRAF V600E` | read | `BRAF V600E` | `site.residue = Val`<br>`site.position = 600`<br>`protein.substitution.to = Glu`<br>`predicted = not given` |
| `BRAF (V600E)` | read | `BRAF (V600E)` | `site.residue = Val`<br>`site.position = 600`<br>`protein.substitution.to = Glu`<br>`predicted = true` |
| `BRAF p.(V600E)` | read | `BRAF (V600E)` | `site.residue = Val`<br>`site.position = 600`<br>`protein.substitution.to = Glu`<br>`predicted = true` |
| `BRAF c.1799T>A (V600E)` | read | `BRAF (V600E) c.1799T>A` | `predicted = true`<br>`protein.substitution.to = Glu`<br>`anchor.position = 1799`<br>`edit.substitution.from = T`<br>`edit.substitution.to = A` |
| `BRAF c.1799T>A (acquired)` | not valid | — | `code = alteration.origin.invalid`<br>`at = a` |
| `BRAF (V600E` | not valid | — | `code = alteration.protein.invalid`<br>`at = the end` |
| `BRAF (p.V600E)` | not valid | — | `code = hgvs.protein_residue.invalid`<br>`at = p` |
| `BRAF c.(1799T>A)` | not supported | — | `code = alteration.predicted.unsupported`<br>`at = c.(1799T>A)` |

## 15. What does an unknown coding change before a protein change say?

It says a coding change is present without stating its position or bases. BioData records `whole = unknown` beside the protein change and never invents a position. Whole-sequence coding outcomes such as `c.=` also accept an origin suffix. Two question marks together are refused.

Source: [HGVS DNA general rules](https://hgvs-nomenclature.org/stable/recommendations/DNA/general/) for `c.?` and `c.=`. Pairing `c.?` before a protein change is everyday shorthand that BioData also reads.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `BRAF c.? (V600E)` | read | `BRAF (V600E) c.?` | `predicted = true`<br>`protein.substitution.to = Glu`<br>`coding.molecule = coding`<br>`coding.body.whole = unknown`<br>`origin = not given` |
| `BRAF c.? V600E` | read | `BRAF V600E c.?` | `predicted = not given`<br>`protein.substitution.to = Glu`<br>`coding.body.whole = unknown`<br>`origin = not given` |
| `BRAF c.= (somatic)` | read | `BRAF c.= (somatic)` | `predicted = not given`<br>`coding.molecule = coding`<br>`coding.body.whole = same`<br>`origin = somatic` |
| `BRAF c.??` | not valid | — | `code = hgvs.edit.invalid`<br>`at = the end` |

## 16. Can an insertion omit its bases beside a protein change?

Yes, when paired with a protein change. BioData keeps the two adjacent coding positions and leaves the inserted bases absent (`edit.insertion = not given`), never inventing bases from the protein change. An insertion without bases on its own is still refused.

Source: [HGVS DNA insertion](https://hgvs-nomenclature.org/stable/recommendations/DNA/insertion/) requires inserted bases. Omitting them beside a paired protein change is everyday shorthand that BioData also reads.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `EGFR c.2300_2301ins (D770_N771insSVD)` | read | `EGFR (D770_N771insSVD) c.2300_2301ins` | `predicted = true`<br>`range.first.anchor.position = 2300`<br>`range.second.anchor.position = 2301`<br>`edit.insertion = not given` |
| `EGFR c.2300_2301insAC (D770_N771insSVD)` | read | `EGFR (D770_N771insSVD) c.2300_2301insAC` | `predicted = true`<br>`range.first.anchor.position = 2300`<br>`range.second.anchor.position = 2301`<br>`edit.insertion = AC` |
| `EGFR c.2300_2301ins` | not valid | — | `code = hgvs.base.invalid`<br>`at = the end` |

## 17. Can a frameshift start at the stop codon?

Yes, in everyday alteration shorthand. BioData keeps the termination site (`residue = Ter`) without inventing a new residue or termination distance. A frameshift to an immediate stop codon, or stopping at distance 1, is still refused.

Source: [HGVS protein frameshift](https://hgvs-nomenclature.org/stable/recommendations/protein/frameshift/) restricts frameshifts to codons before the stop. Starting at `*` is everyday shorthand that BioData's alteration reader also reads.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `TP53 *394fs` | read | `TP53 *394fs` | `frameshift.site.residue = Ter`<br>`frameshift.site.position = 394`<br>`frameshift.to = not given`<br>`frameshift.stop = not given` |
| `TP53 *394Qfs*12` | read | `TP53 *394Qfs*12` | `frameshift.site.residue = Ter`<br>`frameshift.site.position = 394`<br>`frameshift.to = Gln`<br>`frameshift.stop.known = 12` |
| `TP53 *394*fs` | not valid | — | `code = hgvs.protein_edit.invalid`<br>`at = the end` |
| `TP53 *394Qfs*1` | not valid | — | `code = hgvs.protein_edit.invalid`<br>`at = the end` |

## 18. What does a stop codon followed by one amino acid mean?

A star, a number and one letter (`*2A`, `*3C`, `*394Q`)—alone, in parentheses, or paired with a coding change such as `DPYD c.1905+1G>A (*2A)`—can mean either a drug-metabolism star allele or a stop-codon change, so BioData refuses to guess between them and asks for an explicit spelling such as `*2A allele` or `*394Qext*?`. Where only one meaning is left (`Ter394Q`, `p.*394Q`, `p.(*394Q)`), BioData reads it as a stop-loss extension of unknown length, giving the same value as `ext*?` and writing back that way. A stop codon written as changing to another stop codon is refused.

Source: [HGVS protein extension](https://hgvs-nomenclature.org/stable/recommendations/protein/extension/) writes `ext*?`. The refusal of `*2A` is BioData's own rule: [never guess between two meanings](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `DPYD *2A` | not valid | — | `code = alteration.star_or_stop.invalid`<br>`at = *2A` |
| `CYP3A5 *3C` | not valid | — | `code = alteration.star_or_stop.invalid`<br>`at = *3C` |
| `TP53 *394Q` | not valid | — | `code = alteration.star_or_stop.invalid`<br>`at = *394Q` |
| `TP53 (*394Q)` | not valid | — | `code = alteration.star_or_stop.invalid`<br>`at = (*394Q)` |
| `DPYD c.1905+1G>A (*2A)` | not valid | — | `code = alteration.star_or_stop.invalid`<br>`at = (*2A)` |
| `DPYD *2A allele` | read | `DPYD *2A allele` | `first.number = 2`<br>`first.suffix.letter = 65` |
| `TP53 *394Qext*?` | read | `TP53 *394Qext*?` | `predicted = not given`<br>`extension.stop.site.residue = Ter`<br>`extension.stop.site.position = 394`<br>`extension.stop.to = Gln`<br>`extension.stop.stop = unknown` |
| `TP53 Ter394Q` | read | `TP53 *394Qext*?` | `predicted = not given`<br>`extension.stop.site.residue = Ter`<br>`extension.stop.site.position = 394`<br>`extension.stop.to = Gln`<br>`extension.stop.stop = unknown` |
| `TP53 p.*394Q` | read | `TP53 *394Qext*?` | `predicted = not given`<br>`extension.stop.site.residue = Ter`<br>`extension.stop.site.position = 394`<br>`extension.stop.to = Gln`<br>`extension.stop.stop = unknown` |
| `TP53 p.(*394Q)` | read | `TP53 (*394Qext*?)` | `predicted = true`<br>`extension.stop.site.residue = Ter`<br>`extension.stop.site.position = 394`<br>`extension.stop.to = Gln`<br>`extension.stop.stop = unknown` |
| `TP53 *394*` | not valid | — | `code = hgvs.protein_edit.invalid`<br>`at = the end` |

## 19. Can a chromosome rearrangement omit its bands or an arm's band number?

Yes, in everyday alteration shorthand for translocations (`t`) and inversions (`inv`), including inside a derivative such as `der(9)t(9;22)`. Without a band group, BioData records the rearrangement and its chromosomes with no breakpoints, and writes it back without bands. When a band group of `t` or `inv` names an arm (`p` or `q`) with no band number, BioData records that arm without inventing a band and writes it back as `p?` or `q?`. `t(9;22)(q34;q)` and `t(9;22)(q34;q?)` give the same value. Other chromosome events and segments still require bands and band numbers, and a wrong chromosome count or a malformed band is still refused.

Source: ISCN 2016 requires breakpoints and writes `q?` for an unnamed band on the long arm. Omitting the bands or `?` on `t` and `inv` is everyday shorthand that BioData's alteration reader also reads.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `t(9;22)` | read | `t(9;22)` | `kind = translocation`<br>`parts.first.chromosome.autosome = 9`<br>`parts.second.chromosome.autosome = 22`<br>`parts.first.breakpoints.first = not given` |
| `inv(16)` | read | `inv(16)` | `kind = inversion`<br>`parts.first.chromosome.autosome = 16`<br>`parts.first.breakpoints.first = not given` |
| `der(9)t(9;22)` | read | `der(9)t(9;22)` | `derivative.parts.first.chromosome.autosome = 9`<br>`changes.first.kind = translocation`<br>`changes.first.parts.second.chromosome.autosome = 22` |
| `t(9;22)(q34;q)` | read | `t(9;22)(q34;q?)` | `kind = translocation`<br>`parts.first.breakpoints.first.site.location.band.second.region = 3`<br>`parts.first.breakpoints.first.site.location.band.second.band = 4`<br>`parts.second.breakpoints.first.site.location.arm = q` |
| `t(9;22)(q34;q?)` | read | `t(9;22)(q34;q?)` | `kind = translocation`<br>`parts.first.breakpoints.first.site.location.band.second.region = 3`<br>`parts.first.breakpoints.first.site.location.band.second.band = 4`<br>`parts.second.breakpoints.first.site.location.arm = q` |
| `inv(16)(p13q)` | read | `inv(16)(p13q?)` | `kind = inversion`<br>`parts.first.breakpoints.first.site.location.band.first = p`<br>`parts.first.breakpoints.second.site.location.arm = q` |
| `t(9)` | not valid | — | `code = iscn.event.invalid`<br>`at = the end` |
| `inv(16)(p13q0)` | not valid | — | `code = iscn.event.invalid`<br>`at = q` |
| `StrucLoss(13)(q)` | not valid | — | `code = iscn.breakpoint.invalid`<br>`at = q` |
| `del(5)(q)` | not valid | — | `code = iscn.breakpoint.invalid`<br>`at = q` |
| `del(5)` | not supported | — | `code = iscn.short_form.unsupported`<br>`at = )` |
| `fra(16)` | not supported | — | `code = iscn.short_form.unsupported`<br>`at = )` |

## 20. Can a count range have spaces around its hyphen?

Yes, when there is space on both sides of the hyphen. BioData reads the same lower and upper bounds and writes the range back without spaces around the hyphen. A backwards range is still refused.

Source: BioData's own rule: everyday spacing keeps the stated bounds and writes back canonically.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `StrucVarCount 3-5` | read | `StrucVarCount 3-5` | `kind = structural`<br>`low = 3`<br>`high = 5` |
| `StrucVarCount 3 - 5` | read | `StrucVarCount 3-5` | `kind = structural`<br>`low = 3`<br>`high = 5` |
| `StrucVarCount 5 - 3` | not valid | — | `code = alteration.cytogenetic.invalid`<br>`at = 3` |

## 21. Are `~` and `-` the same in a coding interval?

No. BioData records `tilde = true` when the coding interval used `~`, omits it for `-`, and writes each separator back as given. A backwards interval is refused.

Source: BioData's own rule: [keep what is written and add nothing](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `BRAF c.1700-c.1900 Mutation` | read | `BRAF c.1700-c.1900 Mutation` | `coding_span.first = 1700`<br>`coding_span.last = 1900`<br>`coding_span.tilde = not given`<br>`category = mutation` |
| `BRAF c.1700~c.1900 Mutation` | read | `BRAF c.1700~c.1900 Mutation` | `coding_span.first = 1700`<br>`coding_span.last = 1900`<br>`coding_span.tilde = true`<br>`category = mutation` |
| `BRAF c.900~c.700 Mutation` | not valid | — | `code = alteration.event.invalid`<br>`at = 7` |

## 22. Does the word `Synonymous` mean the same as `(=)`?

Yes. Both state the `synonymous` category of a gene event and write back as `(=)`. Extra words after `Synonymous` are refused.

Source: BioData's own rule: `(=)` and `Synonymous` are two spellings of the same event category.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `TP53 Synonymous` | read | `TP53 (=)` | `subject = TP53`<br>`category = synonymous` |
| `TP53 (=)` | read | `TP53 (=)` | `subject = TP53`<br>`category = synonymous` |
| `TP53 Synonymous Mutation` | not valid | — | `code = input.trailing.invalid`<br>`at = Mutation` |

## 23. Can a gene event name an immunoglobulin segment?

Yes, for the four antigen-receptor gene segments `V`, `D`, `J` and `C` written in parentheses before the event. BioData reads the segment on any gene as written, without checking whether the gene is an immunoglobulin locus, and writes it back. Any other parenthesized segment label stays not supported.

Source: IMGT nomenclature for V, D, J and C gene segments.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `IGH (V) Somatic Hypermutation` | read | `IGH (V) Somatic Hypermutation` | `subject = IGH`<br>`segment = V`<br>`category = somatic_hypermutation` |
| `BRAF (V) Mutation` | read | `BRAF (V) Mutation` | `subject = BRAF`<br>`segment = V`<br>`category = mutation` |
| `IGH Somatic Hypermutation` | read | `IGH Somatic Hypermutation` | `subject = IGH`<br>`segment = not given`<br>`category = somatic_hypermutation` |
| `IGH (X) Somatic Hypermutation` | not supported | — | `code = alteration.segment.unsupported`<br>`at = (X)` |

## 24. Can the first gene of a fusion have a number after a dot?

Yes, when `Fusion` or `Rearrangement` follows. A dotted gene or clone name with digits after the dot can be joined by a hyphen to a partner gene for a fusion or rearrangement. Before any other change, such as `Expression`, a dotted name before a hyphen is refused, as is a chromosome band or a missing partner.

Source: BioData's own rule: [keep what is written and add nothing](../AGENTS.md#value-contracts).

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `RP11.2-ALK Fusion` | read | `RP11.2-ALK Fusion` | `subject = RP11.2-ALK`<br>`category = fusion` |
| `RP11.2-ALK Rearrangement` | read | `RP11.2-ALK Rearrangement` | `subject = RP11.2-ALK`<br>`category = rearrangement` |
| `CLDN18.2-High Expression` | not valid | — | `code = alteration.shape.invalid`<br>`at = -` |
| `RP11.2- Fusion` | not valid | — | `code = alteration.shape.invalid`<br>`at = -` |
| `Xp11.2-ALK Fusion` | not valid | — | `code = alteration.shape.invalid`<br>`at = .` |

## 25. Does more than one space between parts change the meaning?

No. Extra ASCII spaces between parts of an alteration are read as one space and written back as one, across molecular, expression, event and cytogenetic phrases alike. A space inside one part is still refused.

Source: BioData's own rule: everyday spacing between parts keeps the same value and writes back canonically.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `BRAF V600E  c.1799T>A` | read | `BRAF V600E c.1799T>A` | `subject = BRAF`<br>`protein.substitution.to = Glu`<br>`anchor.position = 1799` |
| `BRAF  V600E` | read | `BRAF V600E` | `subject = BRAF`<br>`protein.substitution.to = Glu`<br>`anchor.position = not given` |
| `ERBB2 High  Expression` | read | `ERBB2 High Expression` | `subject = ERBB2`<br>`state = high`<br>`anchor.position = not given` |
| `ERBB2 Expression  Positive` | read | `ERBB2 Positive` | `subject = ERBB2`<br>`state = positive`<br>`anchor.position = not given` |
| `BRAF V600 E` | not supported | — | `code = alteration.codon.unsupported`<br>`at = V600` |

## What happens to a repeat in a coding change?

Keep the repeat as written, including when the unit is omitted. These synthetic names are under MIT.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `SYNA1 c.52CAG[20]` | read | `SYNA1 c.52CAG[20]` | `repeat.unit = CAG`<br>`repeat.count = 20` |
| `SYNA1 c.52_54[1]` | read | `SYNA1 c.52_54[1]` | `repeat.unit = not given`<br>`repeat.count = 1` |
