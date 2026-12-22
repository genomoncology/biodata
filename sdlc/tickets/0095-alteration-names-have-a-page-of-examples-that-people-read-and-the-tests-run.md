# 0095 — Alteration names have a page of examples that people read and the tests run

Status: OPEN.

Status: OPEN.

**Files:** `specs/README.md`, `specs/alteration-names.md`, `crates/biodata/tests/specs.rs`, `crates/biodata/tests/support/cases.rs`, `crates/biodata/tests/cases/public/alteration-*.jsonl` and their provenance record, `README.md`, `AGENTS.md`.

**Outcome.** A person who doesn't write code can read what BioData does with an alteration name, and the tests run the same page.

## Why

BioData has hundreds of tests and no page that says what they decide. The alteration rows are inputs and codes, with no reason beside them. A consumer is about to read all its alteration names with this grammar and needs to know what it promises.

## The page

`specs/alteration-names.md` is Markdown that GitHub shows well. Each section is one decision: a plain question, the rule in one or two sentences, its source, then a table. Each table has the deciding example and the nearest one that changes the answer.

| Column | Holds |
|---|---|
| Name | the text given |
| Answer | read, not supported, or not valid |
| Written back as | the usual spelling, when read |
| Says | the exact parts that matter to this decision, each as a path and a value; or the refusal code and where it points |

**The decisions:**

1. **Do two spellings mean one thing?** `BRAF V600E`, `BRAF p.V600E` and `BRAF p.Val600Glu` give one value. `BRAF V600K` gives another.
2. **Is anything added that wasn't written?** `BRAF V600E` has no origin. `BRAF V600E (somatic)` does.
3. **Which exons does a range cover?** `Exons 2-4` holds both ends. `Exons 4-2` is refused.
4. **Are two kinds ever treated as one?** Loss and Deletion stay apart, and so do Fusion and Rearrangement.
5. **What does a stain score say?** `= 2+` is one level, `>= 2+` a lowest level, `Positive` no level. `= 2`, with no plus sign, is refused.
6. **What does a score range say?** Its ends and unit, exactly as written. `1-49.999%` isn't rounded.
7. **What does a chromosome change say?** What happened, the chromosome, arm and band, each only if written. One change with a band, the same without.
8. **What if it can't be read?** A known form that BioData has no value for is "not supported". A broken one is "not valid". Both say where. Neither is ever read as something close.

Write what you expect in each row before you run it. If the code answers otherwise, stop: say whether the page or the code is wrong, and don't bend the page to fit. A wrong answer in the code is a ticket of its own.

## The test

- `crates/biodata/tests/specs.rs` reads every table in `specs/` and checks every cell through the public API. Reuse `tests/support/cases.rs`. Keep the reader small, with no new dependency.
- A page with no table, an unknown heading, an unknown answer or an empty cell fails, naming the page and line. So a typing slip can't drop a row.
- Rows that the page now covers leave the JSONL files. Long lists of odd cases stay there.
- `specs/README.md`, half a page: how to read a page, add a row and run it.

## Done when

- `make gate` runs the page.
- Each of these trial breaks fails, and the message names the row: change an expected part; swap two answers; misspell a heading; let the grammar read `Exons 4-2`; let it read Loss as Deletion.
- A fresh reader who doesn't write code can say, from the page alone, what happens to `BRAF p.V600E (germline)`, and why.
- No schema, binding, public type or reading changes.

## Public text

Every example is made up, or a well-known public name such as `BRAF V600E`. None comes from a consumer's list or a licensed standard's text. Run the public scan before each push.

**Not here:** specs for other values, new spellings, and the hierarchy type. Those two come next, each with its page first.
