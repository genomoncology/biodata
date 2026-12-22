# 0096 — Five ordinary spellings of an alteration are read

Status: OPEN.

Status: OPEN.

**Files:** `specs/alteration-names.md`, `crates/biodata/src/alteration/` and `crates/biodata/src/iscn/` where the reading happens, their tests and cases.

**Outcome.** Five ordinary ways of writing an alteration are read, and the page says how.

## Why

A consumer reads thousands of published names with this grammar. A few common spellings are refused although nothing about them is unclear. One of them is called "not valid", which section 8 of the page says is only for a broken name.

| Written | Today | Should be |
|---|---|---|
| `t(11;19)(q23; p13.1)`, a space after the semicolon | refused | the same as without the space, and written back without it |
| `t(6;9)(p21-22;q34)`, a hyphen between two bands | refused | the same range as `p21~22`, and written back that way |
| `dup(7)(q34)`, one band on a duplication | refused | a duplication with the one band that was written. Nothing is added about where it ends |
| `CLDN18.2 Expression`, a protein form with a number | refused | the subject exactly as written, `CLDN18.2` |
| `GENE Exons 2-4 Deletion`, a range of exons with a kind other than Skipping, Amplification or Loss | not valid | read, for every kind that a single exon is read with |

`t(v;11q23)`, where `v` stands for any partner, stays "not supported". Add it to the page, beside `t(?;11)(?;q23)`, which means the partner isn't known.

## Build

1. **The page first.** Add a row for each line above, with the nearest name that must not change: for the space, a space in another place that stays refused; for the hyphen, a backwards range such as `p22-21`, refused if it is backwards on the arm or kept as written, whichever `p22~21` does today; for the exons, `Exons 4-2 Deletion`. Commit the page with its rows failing.
2. **Then the grammar.** Each is a small change to an existing reader. Prefer removing a rule to adding one: the list of kinds that allow an exon range can go.
3. Find out why `CLDN18.2 Expression` is refused, since a symbol may hold a dot. Fix the cause, not the name.

**Where the strict karyotype reader and the alteration reader share code,** the strict one keeps its answers. If a spelling is everyday and not standard, only the alteration reader takes it.

## Done when

- `make gate` passes, with the new rows.
- Every name that was read before reads the same, over all the public case files and published sets in the tests.
- The names that were refused before and are read now are only of these five kinds. The Report gives the count of each in the case files.
- Trial breaks, each caught: drop the second band of a range; read `dup(7)(q34)` as the whole arm; read `v` as unknown; let `Exons 4-2 Deletion` through.
- No schema change, or only an optional addition with its reason.

## Public text

Every example is made up, a public name, or a chromosome change known from the open literature. Copy none from a licensed standard's text. Run the public scan before each push.

**Not here:** the hierarchy type, and any new kind of value.
