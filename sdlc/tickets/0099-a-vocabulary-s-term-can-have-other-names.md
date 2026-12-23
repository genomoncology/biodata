# 0099 — A vocabulary's term can have other names

Status: COMPLETE.
Landed: 03d1fd64bf29022c081a7ef619dd64e524e8467a

Status: OPEN.

## Outcome

A vocabulary's term may have other names, and `Vocabulary` says which terms some words mean. Today a consumer that reads "Sea Grape" from a document, where the list says "Coccoloba", must keep its own table of names.

```rust
pub struct VocabularyTerm {
    pub id: Box<str>,
    /// Other names. Two terms may share one.
    pub other_names: Box<[Box<str>]>,
    ..
}

/// The terms these words mean, sorted by id: those whose id they are, or else those with that
/// other name. Empty when nobody knows the words.
pub fn named(&self, words: &str) -> Vec<&str>;

/// Every id and other name in small letters, sorted, with what `named` answers for it.
pub fn names(&self) -> impl Iterator<Item = (&str, Vec<&str>)>;
```

1. **Capitals and outer spaces don't count** in `named`. Nothing else in the words is changed: no word is dropped, and no hyphen, inner space or word order. The documentation says exactly which small letters are meant, so that a consumer's database can do the same.
2. **An id wins.** Words that are one term's id and another's other name mean the first alone.
3. **Words of several terms give each of them.** The type never chooses.
4. **Two ids that differ only in capitals** are still two terms, and `named` gives both.
5. **A blank other name is refused,** with the term's place, as an empty id is. The same other name twice on one term, or a term's own id among them, is one name and no fault.
6. `names` gives each spelling once, and for each the same answer as `named`.

## Keeps

- `knows`, `is_a`, `above`, `under` and `apart` compare ids exactly, and give the same answers.
- A list with no `other_names` reads as before, and writes the same JSON.
- No term of any real vocabulary in this repo. Examples are made up.

## Proof

- `specs/vocabularies.md` shows each of the six rules and the new refusal, each seen failing first.
- A test over made-up vocabularies checks `named` and `names` against a plain loop over the list.
- 6,000 terms with 20,000 other names: load and `named` measured, and in the Report.
- `public-scan --diff origin/main` is clean, and the full gate passes on the pushed commit.

## Size

About 45 lines of Rust outside tests. Say why before going over 70.

## Lands

Add the changes to this ticket's Report. A consumer moves its pin.

## Where this stands

- **What changes:** `VocabularyTerm` gets `other_names`. `Vocabulary` gets `named` and `names`, and refuses a blank other name.
- **What gets deleted:** nothing.
- **What proves it:** `specs/vocabularies.md`, whose tables the tests read, with a row for each rule and the refusal; a test against a plain loop over made-up lists; and every Unicode character put through Postgres and through `named`.

Files: `crates/biodata/src/vocabulary.rs` and `error.rs`, the tests, `specs/`, the schema and binding made from the code, and the reconciliation record.

## Report

**Done.** `VocabularyTerm::other_names`, `Vocabulary::named` and `Vocabulary::names`, and the refusal `vocabulary.other_name.blank`. A repeated id is named before a blank other name, and a blank other name before an unknown parent.

**Small letters.** Outer white space goes, and each character becomes its own small letter, whatever stands beside it. In Postgres 17 and later:

`regexp_replace(lower(words COLLATE pg_c_utf8), '^\s+|\s+$', '', 'g')`

| Written | BioData, and `pg_c_utf8` in 17 and 18 | `pg_unicode_fast` in 18 |
|---|---|---|
| `Ö` | `ö` | the same |
| `ß` | `ß` | the same |
| `ẞ` | `ß` | the same |
| `İ` | `i` | `i` and a dot above it, two characters |
| `ΟΔΟΣ` | `οδοσ` | `οδος` |
| Kelvin sign | `k` | the same |

Every Unicode character was put through Rust's `char::to_lowercase` (its first character, as `named` takes it) and `char::is_whitespace`, and through both Postgres versions. White space agrees on all. Small letters agree on all but capitals that are newer than the server's Unicode: Postgres 17 (Unicode 15.1) leaves some that Rust (17.0) changes, and Postgres 18 (16.0) fewer. They are Garay, Beria Erfe and a few rare Latin letters. A consumer that must agree there too can store what `names` gives.

**Seen failing first.** With empty answers and no refusal in place of the code, the page's test and both changed tests in `tests/vocabulary.rs` failed. Then each rule was broken alone, 17 ways, and each was caught:

- outer spaces count; capitals count; small letters by the whole word; hyphens dropped; inner spaces joined
- an id and another's other name both answer; the other name wins
- a shared name gives one term; ids alike but for capitals give one term; the same name twice counts twice
- a blank other name is taken; only an empty one is refused; the refusal gives the wrong place
- `names` leaves out other names; `knows` ignores capitals; the lookup behind `is_a`, `above`, `under` and `apart` ignores capitals; an empty `other_names` is written

**Speed.** 6,000 terms with 20,000 other names, release build on an M5: load 9 ms (median of 21, slowest 19 ms), `named` 235 ns a call over 520,000 calls, and `names` 0.3 ms for all 25,700 entries.

**Size.** 53 lines of Rust outside tests.

**Unchanged.** An id made only of spaces is still taken, as before; only an empty one is refused. The schema keeps its number, because the new property is optional.

**Lands:** a consumer moves its pin to this commit to get `named` and `names`.
