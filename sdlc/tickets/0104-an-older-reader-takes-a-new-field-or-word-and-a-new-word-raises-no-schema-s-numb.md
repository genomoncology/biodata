# 0104 — An older reader takes a new field or word, and a new word raises no schema's number

Status: COMPLETE.
Landed: b8152f8b06355fe985e5aee575258f365d160607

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

## Where this stands

- **Done:** Implemented the misreading-only rule in `scripts/check-schema-majors.py` reading the pinned commits in `schemas/pins.json` (`537a0cf`, `c7688070`, `0ee56420da`) directly from Git, removed `schemas/baseline/` (confirmed nothing else in the repository reads it), put all schema-change rulings in one place (`schemas/reviews.md`, gated by `Type review: yes, by ...` while the named ticket file exists and rejecting dead rows that match no pin difference), added history-free and missing-commit handling with tests for every row of the rule table in `scripts/test_schema_majors.py`, replayed 0102 and 0103, and updated `sdlc/type-review.md`, `sdlc/decisions/2026-12-13-which-public-types-may-grow-after-1-0.md`, and `README.md`.
- **Decision applied:** Pinned commits are read from Git only, and `schemas/reviews.md` is the single place for rulings so deleting closed ticket files never breaks `main` and dead rows fail when pins move past them. A copy with no `.git` or an empty `HEAD` tree prints `"not checked here: this copy has no history; the landing check does it"` and exits 0; a checkout whose `HEAD` holds files fails with exit 1, naming any missing pinned commit and how to fetch it.
- **Assumptions and notes:** Rollback is restoring `scripts/check-schema-majors.py` and `schemas/baseline/` from the commit before this branch; one team should use the updated check for a day before tightening it across all teams.

## Report

### Replay of 0102 and 0103

- **0102 (`4fb8296` against `4fb8296~1`):** **0 of 23** schemas go up. The commit only added six words across `SoCode`, `ClinvarAlleleOriginCode` and `ClinvarReviewStatusCode`. Replaying `4fb8296` as-landed fails on all 23 needless major bumps (`exit 1`); keeping the 23 prior major IDs passes (`exit 0`).
- **0103 (`22d8d59` against `0ee56420da` alone):** **0 of 10** schemas go up. Relative to `0ee56420da`, 0103 only added the externally-tagged `repeat` branch to `NaEdit`. Replaying `22d8d59` as-landed against `0ee56420da` alone fails on all 10 needless bumps (`exit 1`); keeping prior IDs passes (`exit 0`).
- **0103 (`22d8d59` against all three pinned commits `537a0cf`, `c7688070`, `0ee56420da`):** **All 10** schemas go up (`biodata.alteration/5`, `biodata.alteration-change/4`, `biodata.alteration-gene-event/3`, `biodata.alteration-kind/5`, `biodata.hgvs/3`, `biodata.hgvs-change/3`, `biodata.hgvs-loose-hgvs/2`, `biodata.hgvs-na-body/3`, `biodata.hgvs-na-change/3`, `biodata.hgvs-na-edit/3`). Keeping prior IDs fails on all 10 (`exit 1`) because `c7688070` (and `537a0cf` for 7 of them) carries the prior major ID with a non-nullable `insertion` while `22d8d59` allows `null`. None of the ten numbers raised since `0ee56420da` went up needlessly.

### Same-ID changes already on `main` since pinned commits

Three reviewed non-misreading differences between `537a0cf` / `c7688070` and `HEAD` are recorded in `schemas/reviews.md`:

- `biodata.alteration-scope/1` `/oneOf/0/properties/coding_span/properties/tilde` (new optional field from `46e2ed4`): `no` — punctuation flag (`~` vs `-`); dropping it keeps the same inclusive coding interval.
- `biodata.copy-change/1` `/x-enum-descriptions/complete_genomic_loss` (word description from `0862076`): `no` — wording fix only, same wire meaning.
- `biodata.copy-number-change/1` `/$defs/CopyChange/x-enum-descriptions/complete_genomic_loss` (word description from `0862076`): `no` — same wording fix on embedded `CopyChange`.

### Checkout history proof, timing and JSON invariance

- `.github/workflows/backstop.yml` is the only workflow and checks out full history (`fetch-depth: 2147483647`), and the landing gate uses a full `git clone --no-checkout` without `--depth`, so both reach every pinned commit.
- Nothing else in the repository referenced `schemas/baseline/`, so the folder was removed.
- `python3 scripts/check-schema-majors.py` before: `0.42s` (696 documents from `3f40f24`).
- `python3 scripts/check-schema-majors.py` after: `0.86s` (3 pinned commits read from Git against 750 current schemas).
- No published schema under `schemas/*.schema.json`, `schemas/ids.json`, `crates/biodata/schemas/`, `bindings/typescript/` or Rust source file changed, so no JSON written today changes.



