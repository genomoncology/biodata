# 0104 — An older reader takes a new field or word, and a new word raises no schema's number

Status: OPEN.

This ticket is the rule for numbers and its check. Words that an older reader doesn't know are 0105. It was cut in two after its first type review said no.

## Problem

Ticket 0102 added six words to three lists. Schemars writes a copy of each list into every schema that holds it, so 20 more schemas changed, and `scripts/check-schema-majors.py:27` forced 23 new major numbers in 76 files. Each consumer that publishes those schemas would have to publish new versions, although nothing that could be read before is read differently.

The check compares with a snapshot of 2026-12-13. Against `537a0cf`, the set that a released consumer carries, seven alteration and HGVS schemas changed without a new number: an insertion may now be null.

## Wanted

- **A number goes up only when an older reader would misread the record:** a field removed, renamed, made required or given another meaning; a value that may now be null or of another kind; a word whose meaning changes. A new word in a list that may grow, and a new optional field, raise none.
- **One number for each joint move.** The check compares with the version that consumers moved to last, kept in one place, and not with the commit before. However many tickets change a schema between two moves, its number goes up at most once.
- **A new field is ignored by an older reader,** as FHIR R4 advises for unexpected elements. 380 of 391 growable records do that today. That is the rule, and the decision of 2026-12-13 says it. Frozen types keep refusing.
- **The seven schemas** above get their number now.
- `sdlc/decisions/2026-12-13-which-public-types-may-grow-after-1-0.md` says "only on a common pin". Consumers still move together; the sentence says what happens when somebody reads a record from another version.

## Not in this ticket

What a reader does with an unknown word (0105). New words or fields.

## Look at first

`scripts/check-schema-majors.py`, `scripts/check-schema-compatibility.py:106`, `scripts/generate-typescript.py:83`, `crates/biodata/tests/schema_ids.rs`, and the 28 lists marked `x-enum-open` with `canonical_enum!` (`macros.rs:251`, `:372`).

## Proof

- 0102 replayed on the new rule raises no number.
- One planted change of each kind that misreads fails without a new number; a new number without one fails too.
- The open marker stays in every schema that has it: a consumer's own check reads it.
- No JSON that is written today changes.

## Type review

1. **Does BioData have it already?** The check exists and is stricter than its purpose. This changes its rule, not its place.
2. **How do FHIR and mCODE say it?** FHIR R4's page on versions tells readers to ignore unexpected elements and unrecognized codes, except on a modifier element. Its JSON page lets a reader ignore or refuse unknown properties.
3. **Who needs it?** Every consumer that publishes BioData's schemas.
4. **What is optional, what does empty mean?** No field changes.
5. **Who has to change?** Consumers take seven new numbers with their next move, and fewer later.
