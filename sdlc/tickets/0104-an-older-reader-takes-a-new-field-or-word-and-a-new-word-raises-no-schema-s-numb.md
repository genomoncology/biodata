# 0104 — An older reader takes a new field or word, and a new word raises no schema's number

Status: OPEN.

This ticket is the rule for schema numbers and its check, nothing else. What a reader does with a word it doesn't know is 0105.

## Problem

Ticket 0102 added six words to three lists. Schemars writes a copy of each list into every schema that holds it, so `scripts/check-schema-majors.py:27` forced 23 new major numbers in 76 files. Each consumer that publishes those schemas would have to publish new versions, although an older reader misreads nothing: it refuses the new word.

## The rule

A schema's number goes up only when an older reader could **misread** a record. To refuse it isn't to misread it.

| Change | Number |
|---|---|
| A field removed, renamed or given another meaning; a word given another meaning | up |
| A required field becomes optional, an optional one required, or a value may now be null or of another type | up: generated types in other languages rely on it |
| A word or a kind taken out of a list or choice | up |
| Another default: a field left out then means something else (`curated.rs:111`) | up |
| A new kind in an untagged choice, which an older reader may take for an old kind (`source_shapes.rs:128`) | up |
| A new optional field that turns the record around for whoever drops it, such as `negated` (`disease.rs:128`) | up |
| Any other new optional field | stays: an older reader ignores it, as FHIR R4 advises, or refuses it |
| A new word in a list, or a new kind in a tagged choice, where the tag names it | stays: an older reader refuses it |

**One number for each joint move.** The check compares with what each consumer carries now, not with the commit before: one list, kept in one place, of the commits that consumers pin (`537a0cf`, `c7688070` and `0ee56420da` today). A changed schema needs a number that none of them has for another shape. However many tickets change it between two moves, it goes up at most once.

## Wanted

- `check-schema-majors.py` knows the rule. A program can't judge a meaning. So the check names each new optional field, each changed description, word description and default, which it skips today (`:14` to `:18`), and it passes when the ticket's type review has said for each whether an older reader misreads.
- The ten numbers raised since `0ee56420da` stay up: `c7688070` carries `alteration/4`, `alteration-kind/4` and `hgvs-loose-hgvs/1` with the old shape, in which an insertion couldn't be null. If the new check finds one that needn't have gone up, the ticket names it, and it stays all the same: numbers don't go back.
- `sdlc/type-review.md`, question 5, asks: could an older reader that drops this field misread the record?
- `sdlc/decisions/2026-12-13-which-public-types-may-grow-after-1-0.md`, "Document identity and mixed versions", says the rule in two sentences. Consumers still move together.

## Not in this ticket

New words or fields. Markers in schemas: none is added or removed. What a reader does with an unknown word.

## Look at first

`scripts/check-schema-majors.py`, `scripts/check-schema-compatibility.py`, `schemas/ids.json`, `schemas/baseline/`, `crates/biodata/tests/schema_ids.rs`, `published_schemas.rs`.

## Proof

- The changes of 0102 and 0103 replayed on the new rule: which numbers go up, and why.
- One planted change for each row of the table: right with the number it should have, refused with the other.
- No JSON that is written today changes.

## Type review

1. **Does BioData have it already?** The check exists and is stricter than its purpose. This changes its rule, not its place.
2. **How do FHIR and mCODE say it?** FHIR R4's page on versions tells readers to ignore unexpected elements, except modifier elements, which can turn the meaning around. That is the row on `negated`.
3. **Who needs it?** Every consumer that publishes BioData's schemas.
4. **What is optional, what does empty mean?** No field changes.
5. **Who has to change?** Nobody now. Later, each consumer takes at most one new number for a schema with each move.

Type review: yes, by an outside reviewer, 2026-12-30. Numbers rise only for misreadings or broken generated types, checked against every pinned commit.
