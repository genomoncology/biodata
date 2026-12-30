# 0108 — What gnomAD states about a variant and a gene, and why there is no count

Status: OPEN.

Wave A. Cut on 2026-12-30 to its first rule: **a frequency without a count says why.** Constraint, the fixed words for groups, filters and flags, and one place for the counts that `GnomadCounts` holds twice follow as tickets of their own once this has landed.

## Problem

`PopulationFrequency` (`variant/population.rs`) may come without any count, and nobody can tell why. "The whole data set was read and the allele isn't in it" is evidence that a variant is rare. "Nobody was read well at this place" is no evidence at all.

## Wanted

- **`no_count`, optional, a fixed list of two:** `not_in_data_set` (the whole data set was read, and it has no record of the allele) and `not_covered` (the data set has no usable reading at this place). Only a reader that has the whole data set may say the first; that stands beside the word.
- **It stands only where no count stands.** With an allele count or an allele number it is refused. A count speaks for itself: 0 of 152,312 is "looked at, none found", and 0 of 0 is what the source writes where it read nobody. So there is no word for "seen" or "zero".
- **It is a source's or a reader's finding, not a verdict.** Whether 0 of 40 is enough to call a variant rare is a program's judgement with its own thresholds. It stays with the program.
- **The way in from code** that this needs: a constructor for a record without a count and its reason, and one that sets the frequency, the top group and its `faf95`, which only the JSON reader can set today (`:315` to `:377`). The same checks hold as for JSON.

Data that a consumer doesn't hold isn't said here; that belongs to the list beside an answer.

## Proof

- From gnomAD's public browser: an allele that is seen, one with a count of 0, one that has no record at a place read well, one at a place that isn't covered. Each written, read back and compared.
- Refused: `no_count` beside a count, beside a number, and a word that isn't in the list.
- What can be read today gives the same value and the same JSON.

## Type review

1. **Does BioData have it already?** No. An absent count means "not stated" today.
2. **How do FHIR and mCODE say it?** FHIR Genomics Reporting 3.0.0 has no population frequency in its variant: only `sample-allelic-frequency`, the share in the patient's own sample. FHIR's general `dataAbsentReason` gives a reason exactly where a value is missing, as here. GA4GH's VA-Spec 1.0 has `CohortAlleleFrequencyStudyResult`, which demands count, number and frequency, so it can't say this at all.
3. **Who needs it?** Three consumers answer with gnomAD's numbers, and each says a missing count in its own way.
4. **What is optional, what does empty mean?** `no_count` is optional. Neither a count nor `no_count` means what it means today: not stated.
5. **Who has to change?** The consumers that publish `population-frequency`. An older reader that drops the field reads "not stated", which is true and only says less: no misreading, so the number stays.
