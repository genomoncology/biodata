# 0086 — Each fact has one public type and each name one meaning

Status: OPEN.

Held on 2026-12-19. `sdlc/plan.md` says what starts it.

## Outcome

Each fact has one public type and each public name has one meaning. Types that nobody uses are gone. Every value written today keeps the same JSON.

This replaces 0079 and 0081, and keeps every behavior they asked for. It is the change that breaks consumers' code, so it lands last of the current tickets.

Depends on: 0078
Depends on: 0080
Depends on: 0084
Depends on: 0085

## Starts from

`ProteinSite` in `crates/biodata/src/hgvs/protein.rs`; `CopyChange` in `alteration/cytogenetic.rs`; `DrugDiseaseReference` and `DrugNativeTarget` in `drug/native.rs`; `GwasTrait` in `gwas/records.rs`; `PublisherRecord` in `variant/statement/record.rs`; `ModeOfInheritance` in `inheritance.rs`; `HpoInheritanceCode`, `ClingenGeneValidity2017Code` and the OncoKB codes in `coding/vocab.rs`; `schemas/ids.json`.

## Behavior

**One meaning per name**

1. `hgvs::ProteinSite` becomes `hgvs::ProteinPosition`. The top-level `ProteinSite` keeps its name.
2. `alteration::CopyChange` becomes `alteration::GainOrLoss`. The top-level `CopyChange` keeps its name.

**One type per fact**

3. `GwasTrait` is replaced by `PublisherRecord`, which gains an optional `label`. `DrugDiseaseReference` and `DrugNativeTarget` stay, with their schema IDs, because BioMCP publishes both documents and keeps every ID it has published (its PM, 2026-12-19). Keep the GWAS rule that takes the namespace from a term's checked spelling. `ProteinStructureRef` and `OrcidExternalId` stay, because they carry facts the others don't.
4. `ModeOfInheritance` replaces `HpoInheritanceCode`. It keeps the root term, HP:0000005, and the JSON spelling `HpoInheritanceCode` writes. The root term stays out of every published schema that lists the five modes today, because adding it would widen a closed list that a consumer publishes.

**Named fields, not positions**

5. `fusion::Fusion` writes each candidate pair as a two-item array. Give the pair a small type with named fields for the first and second gene as written. No consumer uses this JSON yet. Look for other tuples in public types that reach the wire, and list them in the report rather than changing them.

**Publishers' words**

6. `ModeOfInheritance` reads the labels and abbreviations that ClinGen, GenCC and OMIM publish for its terms, ignoring ASCII case. `ClingenGeneValidity2017Code` reads the labels ClinGen publishes. One table lists each accepted spelling with its publisher. Only spellings found in a publisher's own data or documentation are accepted.
7. An unknown word or abbreviation is refused, and the nearest one is never picked. Text naming two modes is refused, and never cut down to the first.
8. A publisher's word for an undetermined mode, such as `Undetermined` or `UD`, is refused with its own code. It is not read as the root term, because the root term alone doesn't say that.
9. Rewrite the descriptions of the OncoKB codes as short factual statements in our own words. Check the other descriptions in `coding/vocab.rs` against their sources the same way. Codes and meanings don't change.

**Nothing unused**

10. Remove public types that no consumer compiles against and no consumer has asked to keep. Show it by compiling each consumer, at its current main, against this branch. A name search is not enough. Start with `CopyNumberCount`, `TranscriptAccession`, `GeneExtent` and `PmaIdentity`. Keep `TranscriptConsequence` and whatever it needs. A type that is part of a kept value stays. So does every type whose schema ID BioMCP publishes: 85 `biodata.*` documents in `crates/biomcp-types/schemas` on 2026-12-19. Check that list again before landing.

No alias stays for an old name (`sdlc/decisions/2026-10-31-biodata-makes-no-backwards-compatibility-promises.md`).

## Keeps

- JSON bytes of every value that can be written today, except the fusion pair. Field names, enum values and refusal codes in `hgvs` don't change, because one consumer serves them publicly.
- `crates/biodata/tests/hgvs_layout.rs` passes with only the renamed type.

## Proof

- Existing JSON tests for each affected record pass with the same expected bytes.
- Tests show that a value with and without a label round-trips, and that a GWAS term without a known spelling still states an unknown namespace.
- A table-driven test covers every accepted spelling, case, an unknown word, two modes in one text and an undetermined mode.
- `relay ticket check` passes.
- The handoff holds the source lines deleted and added, and the schema difference: each schema ID, title, definition name and optional field that changes.

## Lands

The PM sends the schema difference to the consumer whose published schemas change, and lands this only after that consumer agrees.
