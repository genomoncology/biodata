# 0108 — What gnomAD states about a variant and a gene, and why there is no count

Status: OPEN.

Wave A. Cut on 2026-12-30 to its first rule: **a frequency without a count says why.** Constraint, the fixed words for groups, filters and flags, and one place for the counts that `GnomadCounts` holds twice follow as tickets of their own once this has landed.

## Problem

`PopulationFrequency` (`variant/population.rs`) may come without any count, and nobody can tell why. "The whole data set was read and the allele isn't in it" is evidence that a variant is rare. "Nobody was read well at this place" is no evidence at all.

## Wanted

- **`no_count`, optional, a fixed list of three:**
  - `not_in_data_set`: the whole data set was looked through, and it has no record of the allele. Only a reader that has the whole data set may say it. It says nothing about how well the place was read.
  - `kind_not_in_data_set`: the data set doesn't list changes of this kind, so nobody could have found it. For example two neighboring bases changed together, a deletion of 50 bases or more, or a mitochondrial change asked of the exomes.
  - `not_covered`: the source gives no reads at this place: its coverage file has no row there.
- **`median_depth`, optional, a number:** the median read depth that the source's coverage file gives for the place. "Not in the data set, with a median depth of 2" says what is so, and each program judges for itself.
- **`no_count` stands only where no count stands.** With an allele count or an allele number it is refused. A count speaks for itself: 0 of 152,312 is "looked at, none found", and 0 of 0 is what the source writes where it read nobody. So there is no word for "seen" or "zero".
- **It is a finding, not a verdict.** Whether 0 of 40 is enough to call a variant rare is a program's judgement with its own thresholds. It stays with the program.
- **The way in from code** that this needs: a constructor for a record without a count and its reason, and one that sets the frequency, the top group and its `faf95`, which only the JSON reader can set today (`:315` to `:377`). The same checks hold as for JSON.

Data that a consumer doesn't hold isn't said here; that belongs to the list beside an answer.

## Proof

- From gnomAD's public browser: an allele that is seen, one with a count of 0, one that has no record at a place read well, one at a place that isn't covered, and one of a kind that the file doesn't list (BRAF V600K as `NM_004333.6:c.1798_1799delinsAA`). Each written, read back and compared.
- The names and the meaning of the depth columns are read from the coverage files of exomes and of genomes, and quoted with their address. If the two mean different things, stop and say so.
- Refused: `no_count` beside a count, beside a number, and a word that isn't in the list.
- What can be read today gives the same value and the same JSON.

## The case that matters most

BRAF V600K isn't in gnomAD's file, because the file lists single changes and not two neighboring bases together. Said as `not_in_data_set`, a reader takes a known cancer mutation for one that was looked for and never seen.

## Type review

1. **Does BioData have it already?** No. An absent count means "not stated" today.
2. **How do FHIR and mCODE say it?** FHIR Genomics Reporting 3.0.0 has no population frequency in its variant: only `sample-allelic-frequency`, the share in the patient's own sample. FHIR's general `dataAbsentReason` gives a reason exactly where a value is missing, as here. GA4GH's VA-Spec 1.0 has `CohortAlleleFrequencyStudyResult`, which demands count, number and frequency, so it can't say this at all.
3. **Who needs it?** Three consumers answer with gnomAD's numbers, and each says a missing count in its own way.
4. **What is optional, what does empty mean?** `no_count` is optional. Neither a count nor `no_count` means what it means today: not stated.
5. **Who has to change?** The consumers that publish `population-frequency`. An older reader that drops the field reads "not stated", which is true and only says less: no misreading, so the number stays.
