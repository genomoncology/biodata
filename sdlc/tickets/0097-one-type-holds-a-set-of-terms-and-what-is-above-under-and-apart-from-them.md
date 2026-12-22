# 0097 — One type holds a set of terms and what is above, under and apart from them

Status: COMPLETE.
Landed: 21c44805a59d6e5c7bc27b44812097fdda9f722f

Status: OPEN.

**Files:** new `specs/vocabularies.md`, new module `crates/biodata/src/vocabulary.rs`, `crates/biodata/src/lib.rs`, `crates/biodata/src/error.rs`, `crates/biodata/tests/specs.rs`, its own tests, and the schema and binding of the input record.

**Outcome.** One stateless type holds any set of terms and what is above, under and apart from them, checks it once, and answers four questions. It knows nothing about medicine.

## Why

Diseases, drugs, treatment settings and disease states are all terms with wider and narrower terms. Each consumer walks such a tree with code of its own, and nothing refuses a loop or a missing parent. A fresh reviewer challenged a first draft of this type, and this is the design after it.

## The type

**In:** a list of terms. Each has:

- `id`: one unique text, compared exactly. A consumer may use a name or a code.
- `parents`: the ids right above it. There may be several.
- `apart`: ids whose records don't meet a rule about this term. Empty means nobody has said.

**Checked once, when built.** Refused: an empty or repeated id; an unknown id in `parents` or `apart`; a loop; a term apart from itself. The refusal is a stable code and the position of the term in the list. It carries no source text.

| Question | Function | Answer |
|---|---|---|
| Is this term known? | `knows(id)` | yes or no |
| Is this a kind of that? | `is_a(id, wider)` | yes, no, or none when either is unknown. A term is a kind of itself |
| What is above, or under? | `above(ids)`, `under(ids)` | the terms given and all others that way, each once, in a stable order. Unknown ones are skipped |
| Can these two go together? | `apart(asked, has)` | yes, no, or none when `asked` has no list or either is unknown |

**`apart` is directed and never inherited.** (a, b) says that a record of b doesn't meet a rule about a. It says nothing about b's rules, or about the terms under a.

**Inside:** sorted ids, and flat lists of numbers in each direction. No number or handle leaves the type: one from another vocabulary would answer "no" and not fail. An empty vocabulary is allowed.

**Left out until a second consumer needs it:** synonyms, labels, versions, "these mean the same", merging, editing, and writing the built form.

## Build

1. **The page first.** `specs/vocabularies.md` shows one small made-up vocabulary as a table (Term, Above it, Apart from), then a table for each question (Question, Answer). Everyday words, not medical ones. Extend `specs.rs` to read this second kind of page, and keep its rules: an unknown heading, an unknown term or an empty cell fails.
2. A second set of tables shows a broken vocabulary for each refusal, with its code and the term at fault.
3. Then the type, in the house style: private fields, one checking constructor, codes in `errors!`, the input as an `object_record!` with its schema and binding.

**The page must show these,** each with its nearest opposite:

- A term with two parents is a kind of both.
- A grandchild is a kind of its grandparent, and not the other way round.
- One pair listed one way only: asked one way it is apart, the other way it isn't.
- A child of a term that is apart from something isn't apart from it.
- "Nobody has said" differs from "they can go together".
- An unknown term gives none, not no.

## Done when

- `make gate` passes, with the page.
- Random tests over sound vocabularies: `is_a`, `above` and `under` agree with a plain walk, and with each other.
- Every refusal has a row, and a random broken vocabulary is always refused.
- Built from 10,000 terms with 14 levels in well under a second, on the check machine. `is_a` looks up two ids and searches one short list.
- Trial breaks, each caught: swap the arguments of `apart`; inherit it; read "nobody has said" as yes; leave a term out of its own `above`; accept a loop.
- Nothing that exists changes, and no new dependency.

## Public text

Made-up, everyday terms only. Name no consumer. Run the public scan before each push.

**Not here:** any vocabulary's content, reading a file or a database, and moving a consumer onto it.

## Report

**Built.** `Vocabulary` answers the four questions. `VocabularyTerm` is one term on the way in, with its schema and binding. `VocabularyRefusal` is the code and the term's place in the list, counted from zero. No public type had these names. The page is `specs/vocabularies.md`, and `specs.rs` runs every row of it.

**Red, then green.** The page and its reader came first, and `cargo test -p biodata --test specs` failed because the type didn't exist. It passes now, with the random tests, the record tests and Clippy.

**Trial breaks.** The page caught each one, and so did a random test:

| Break | What the page's test said |
|---|---|
| Swap the arguments of `apart` | The rule asks for `Peak ticket`. Is `Off-peak ticket` apart? The page says yes, and the code says no |
| Inherit from above the term asked for | The rule asks for `Early peak ticket`. Is `Off-peak ticket` apart? The page says no, and the code says yes |
| Inherit from above the other term | The rule asks for `Peak ticket`. Is `Off-peak group ticket` apart? The page says no, and the code says yes |
| Read "nobody has said" as an answer | The rule asks for `Peak return`. Is `Off-peak ticket` apart? The page says nobody has said, and the code says no |
| Leave a term out of its own `above` | Is `Ticket` a kind of `Ticket`? The page says yes, and the code says no |
| Accept a loop | the page says `vocabulary.loop`, and the code takes it |

**Speed.** 10,000 terms on 14 levels, each under up to three others, were built in 0.04 s in a release build and 0.15 s in a debug build, on the check machine. The test in the suite allows 15 s, because shared machines vary. It is there to catch a build that takes every way up through the tree.

**A fresh reader** with only the page answered all three questions correctly. The page now also says that "nobody has said" never means "we checked, and nothing is apart", that an unknown term is skipped without a warning, that an unknown term comes before an empty list, and what a term asked about itself gives.

**Choices.**

- One refusal at a time: names first, then unknown terms and a term apart from itself, then loops. For a loop, the term at fault is the first one in the list that is on it.
- `None` from `apart` has two reasons. `knows` tells them apart.
- Each term holds all that is above and under it, which makes `is_a` one short search. Memory grows with depth, so a chain thousands of levels deep would be costly.

**Not possible by design:** to record "we checked, and nothing is apart". An empty list always means nobody has said.
