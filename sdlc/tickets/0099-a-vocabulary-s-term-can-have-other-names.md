# 0099 — A vocabulary's term can have other names

Status: OPEN.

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
