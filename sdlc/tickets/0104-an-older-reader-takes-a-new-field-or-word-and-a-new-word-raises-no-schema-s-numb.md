# 0104 — An older reader takes a new field or word, and a new word raises no schema's number

Status: OPEN.

Wave A, first. It makes every later ticket smaller for all consumers.

## Problem

1. **An older reader refuses what it doesn't know.** A consumer that was built last month and reads a record written today stops at a new field or a new word of a list, although it could read all the rest.
2. **One new word raises many numbers.** Ticket 0102 added five words to three lists. Because each schema holds its own copy of those lists, 20 schemas changed and got new major numbers, in 76 files. Each consumer that publishes them would have to publish new versions.

`sdlc/decisions/2026-12-13-which-public-types-may-grow-after-1-0.md` says which types may grow. Rust code follows it. JSON readers and schemas don't yet.

## Wanted

- **A new word in a list that may grow:** an older reader keeps it as it was sent and marks it as unread, the way `native_enum!` does today with `Unknown`. It never maps it to a known word and never drops it. This holds for every list marked `x-enum-open` and for the code systems that grow, such as the effect codes.
- **A new optional field in a growable record:** an older reader reads the rest. It doesn't stay silent: whoever reads can ask which fields weren't understood.
- **A frozen type stays strict.** A wrong strand, base or position is refused as today. So is a record whose required field is missing.
- **A schema's number** goes up only when an older reader would misread the record: a field removed, renamed, made required or given another meaning, or a word that changes its meaning. A new word or optional field doesn't raise it. The schema says which lists may grow, and lists the known words without forbidding others.
- **A check holds it:** the schemas on a branch are compared with those on main, and with the set that a released consumer carries (`537a0cf`). A misreading change without a new number fails, and so does a new number without one.

## Not in this ticket

New words or fields. Renaming. Readers for other formats. Moving consumers.

## Look at first

`native_enum!`, `wire_enum!`, `__biodata_enum_schema!` and `object_record!` in `crates/biodata/src/macros.rs`; the 31 places with `deny_unknown_fields`; `scripts/checked_in_schemas.py`, which inlines the shared definitions; `crates/biodata/tests/growable_records.rs` and `schema_ids.rs`.

## Proof

- Records written with 0102's five words are read by a reader that lacks them: each word is kept, marked, and written again byte for byte.
- The same for a record with one added optional field. For each frozen type, the refusals of today stay.
- 0102 replayed on the new rule raises no number.
- Every value that can be read today gives the same value and the same JSON.
- `hgvs_layout.rs` unchanged.

## Type review

1. **Does BioData have it already?** Half of it: `native_enum!` keeps unknown words, `wire_enum!` refuses them. This makes one way out of two for lists that may grow.
2. **How do FHIR and mCODE say it?** FHIR R4 binds each coded field as required, extensible, preferred or example. Only "required" forbids other codes, and the binding stands beside the field, so a new code in a list doesn't change the profile. For unknown elements FHIR leaves it to the reader and advises against ignoring silently what could change the meaning. To be checked against the text of R4 by whoever answers this review.
3. **Who needs it?** Every consumer that exchanges records with one built on another commit, and everybody outside later.
4. **What is optional, what does empty mean?** No new field. "Unread" is told apart from "not stated".
5. **Who has to change?** All schemas that hold a list that may grow change their text once, now, instead of again with each word. Consumers that publish them take them with their next move. No JSON that is written today changes.
