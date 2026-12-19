# 0081 — Mode of inheritance has one type and reads publishers' words

Status: WITHDRAWN.

Reason: Merged into biodata-public/0086

## Outcome

One type states a mode of inheritance, and publishers' words for inheritance and for gene-disease validity are read into BioData's codes in one place.

Depends on: 0079

## Starts from

`ModeOfInheritance` in `crates/biodata/src/inheritance.rs` and `HpoInheritanceCode` in `coding/vocab.rs`, which hold the same five Human Phenotype Ontology terms; `ClingenGeneValidity2017Code` in `coding/vocab.rs`. The first also holds the root term, HP:0000005.

## Behavior

1. `ModeOfInheritance` becomes the only type. It keeps the root term and the JSON spelling `HpoInheritanceCode` writes.
2. It reads the labels and abbreviations that ClinGen, GenCC and OMIM publish for these terms, ignoring ASCII case. `ClingenGeneValidity2017Code` reads the labels ClinGen publishes. List each accepted spelling in one table with its publisher.
3. Any other text is refused. Text naming two modes is refused too, and is never cut down to the first.
4. A publisher's word for an undetermined mode, such as `Undetermined` or `UD`, is refused with its own code, so a caller can tell it from an unknown word. It is not read as the root term, because the root term alone doesn't say that. A consumer that maps it to the root term keeps that one choice.
5. An unknown abbreviation is refused. The nearest one is never picked.

6. While in `coding/vocab.rs`, rewrite the descriptions of `OncokbLevelCode` and `OncokbOncogenicityCode` as short factual statements in our own words. Today several follow the publisher's sentences closely, and its protocol is under AGPL v3. Codes and meanings don't change. Check the other descriptions in the file against their sources the same way, and correct the file's opening comment if it no longer describes them.

PM decision (2026-12-19): only spellings found in a publisher's own data or documentation are accepted. Similar wording is not guessed at.

## Keeps

JSON bytes of every value that can be written today. If including the root term changes a published schema, the handoff lists the difference.

## Proof

- A table-driven test covers every accepted spelling, case, an unknown word, two modes in one text and an undetermined mode.
- `relay ticket check` passes.
