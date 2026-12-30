# A client's own data gets its own crate

Date: 2026-12-24. Recorded here on 2026-12-30.

## Ruling

Ian: the types that a laboratory or clinic needs to work with its own data, such as patient, sample, order, test, result and report, belong to BioData. They get a crate of their own in this repository, `biodata-clinical`.

This replaces [the ruling of 2026-10-30](2026-10-30-clinical-milestone-builds-small-values-only.md) that BioData ships no clinical records.

## What it means

- The first types come from a record that a product already uses with real files. They are moved, not designed anew.
- The crate holds the data. Reasoning about it, matching, signing and storage stay with the consumer.
- No readers for FHIR or OMOP come with it. The experiments of October still say why.
- No patient, client or licensed content enters this repository. Every example is made up.
- Nothing is built yet. A ticket follows when that record stands still.
