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
| A required field becomes optional, or a value may now be null | up: generated types in other languages rely on it |
| A new optional field that turns the record around for whoever drops it, such as `negated` (`disease.rs:128`) | up |
| Any other new optional field | stays: an older reader ignores it, as FHIR R4 advises, or refuses it |
| A new word in a list, or a new kind in a tagged choice | stays: an older reader refuses it |

**One number for each joint move.** The check compares with the set of schemas that consumers moved to last, which is kept in one place with its commit (`0ee56420da` now), not with the commit before. However many tickets change a schema between two moves, its number goes up at most once.

## Wanted

- `check-schema-majors.py` knows the rule. A new optional field can't be judged by a program, so the check names each one, and it passes when the ticket's type review has said whether dropping it misreads.
- Numbers on main that went up since `0ee56420da` without a reason in the table go back. Nobody has moved to them. The ticket lists each number that stays up, with its reason.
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
2. **How do FHIR and mCODE say it?** FHIR R4's page on versions tells readers to ignore unexpected elements, except modifier elements, which can turn the meaning around. That is the third row.
3. **Who needs it?** Every consumer that publishes BioData's schemas.
4. **What is optional, what does empty mean?** No field changes.
5. **Who has to change?** Nobody moved to the numbers that go back.
