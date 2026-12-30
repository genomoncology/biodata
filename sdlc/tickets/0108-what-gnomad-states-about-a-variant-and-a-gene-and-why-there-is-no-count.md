# 0108 — What gnomAD states about a variant and a gene, and why there is no count

Status: OPEN.

Wave A. Cut on 2026-12-30 to its first rule: **a frequency without a count says why.** Constraint, the fixed words for groups, filters and flags, and one place for the counts that `GnomadCounts` holds twice follow as tickets of their own once this has landed.

## Problem

`PopulationFrequency` (`variant/population.rs`) may come without any count, and nobody can tell why. "The whole data set was read and the allele isn't in it" is evidence that a variant is rare. "Nobody was read well at this place" is no evidence at all.

## Wanted

- **`no_count`, optional, a fixed list of three.** The first that fits is said, in this order:
  1. `kind_not_in_data_set`: the data set doesn't list changes of this kind, so nobody could have found it. For gnomAD 4.1: after trimming what the reference and the alternate allele share, bases remain on both sides, and not exactly one on each; or a mitochondrial change is asked of its exomes or genomes file. (Of 1,149,354 records on chromosome 21, all are changes of a single base or pure insertions or deletions. Release 2.1 has files of its own for neighboring changes.) The length of a deletion is no test: the genomes file of 4.1 lists deletions of up to 313 bases.
  2. `not_covered`: the source read nobody at this place. For gnomAD 4.1 its file of allele numbers for every callable site decides: no row there, or 0, at the position of the left-aligned record. A missing row in the coverage file proves nothing: `chr1:1668523` has none for exomes, and its allele number is 1,461,768.
  3. `not_in_data_set`: the whole data set was looked through, and it has no record of the allele. Only a reader that has the whole data set may say it.
  A reader that lacks the file which decides leaves `no_count` out.
- **`no_count` may stand beside an allele number**, the best evidence there is: not in the data set, and 1,461,768 copies were read. Beside every other count or frequency it is refused, the mitochondrial ones and `faf95` included. Refused as well: `kind_not_in_data_set` beside any allele number, because V600K would look searched for; `not_covered` beside one above 0; and `not_in_data_set` beside 0, because that is `not_covered`. A count speaks for itself: 0 of 152,312 is "looked at, none found". So there is no word for "seen" or "zero".
- **`median_depth`, optional, a number:** the median read depth that the source's coverage file gives for the place, with the release that measured it. In 4.x that column is `median_approx` for exomes and genomes; the depth of the genomes comes from release 3.0.1. The `median` of 2.1 was measured in another way. Refused beside `not_covered`.
- **It is a finding, not a verdict.** Whether 0 of 40 is enough to call a variant rare is a program's judgement with its own thresholds. It stays with the program.
- **The way in from code** that this needs: a constructor for a record without a count and its reason, and one that sets the frequency, the top group and its `faf95`, which only the JSON reader can set today (`:315` to `:377`). The same checks hold as for JSON.

Data that a consumer doesn't hold isn't said here; that belongs to the list beside an answer.

## Proof

- From gnomAD's public browser: an allele that is seen, one with a count of 0, one that has no record at a place read well, one at a place that isn't covered, and one of a kind that the file doesn't list (BRAF V600K as `NM_004333.6:c.1798_1799delinsAA`). Each written, read back and compared.
- `chr1:1668523` in exomes: no coverage row, an allele number of 1,461,768, so never `not_covered`.
- One base replaced by two, and two neighboring bases replaced by two: `kind_not_in_data_set`.
- Refused: `no_count` beside an allele count, a frequency, a mitochondrial count or `faf95`; `kind_not_in_data_set` beside an allele number; `not_covered` beside one above 0 or a depth; `not_in_data_set` beside 0; and a word that isn't in the list.
- What can be read today gives the same value and the same JSON.

## The case that matters most

BRAF V600K isn't in gnomAD's file, because the file lists single changes and not two neighboring bases together. Said as `not_in_data_set`, a reader takes a known cancer mutation for one that was looked for and never seen.

## Type review

1. **Does BioData have it already?** No. An absent count means "not stated" today. `GnomadPopulation` leaves out `exome` when gnomAD returns null (`counts.rs:68`), without a reason.
2. **How do FHIR and mCODE say it?** FHIR Genomics Reporting 3.0.0 has no population frequency in its variant: only `sample-allelic-frequency`, the share in the patient's own sample. FHIR's general `dataAbsentReason` gives a reason exactly where a value is missing, as here. GA4GH's VA-Spec 1.1.0 has `CohortAlleleFrequencyStudyResult`, which demands count, number and frequency, so it can't say this at all.
3. **Who needs it?** Three consumers answer with gnomAD's numbers, and each says a missing count in its own way.
4. **What is optional, what does empty mean?** `no_count` is optional. Neither a count nor `no_count` means what it means today: not stated.
5. **Who has to change?** The consumers that publish `population-frequency`. An older reader that drops the field reads "not stated", which is true and only says less: no misreading, so the number stays.

Type review: yes, by an outside reviewer, 2026-12-30. Each reason has a test that a program can run, once one base replaced by two counts as an unlisted kind.
