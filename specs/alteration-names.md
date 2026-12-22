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
