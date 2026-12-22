# 0096 — Five ordinary spellings of an alteration are read

Status: COMPLETE.
Landed: e4da55089dcfa7dd118709c64707137c540132b7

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

## Report

**What changed.** The five spellings are read, and `specs/alteration-names.md` says how: two more rows in section 3, and sections 9 to 13. The page went in first, in `c648fc8`, with eight rows failing: the exon range, the space (two rows), the hyphen (two rows), the one-band duplication, `CLDN18.2` and `t(v;11q23)`. The other new rows already held.

**How each is read**

- **Space.** One space after a semicolon is skipped, in either pair of brackets. A space before the semicolon, or two spaces, stays refused.
- **Hyphen.** Read as `~`, in translocations only, where each chromosome breaks once. `p21-22` is written back as `p21~p22`, as `p21~22` already was. `p22-21` is kept as written, as `p22~21` is. Elsewhere, as in `del(5)(q13-33)`, it could mean the whole stretch or one unsure break, so it stays refused.
- **One band on a duplication.** Only that band is recorded. An inversion, triplication or quadruplication still needs two.
- **Protein form.** The gene symbol type allows a dot, but the reader's own alphabet didn't. The alteration reader now takes a dot and a number after a name that ends in a digit. A position (`c.35`), a band (`Xp11.2`) and a versioned accession stay refused, because reading them as a gene would be wrong.
- **Exon range.** The list of kinds that allowed one is gone.

The strict karyotype reader and the HGVS reader keep every answer. A test checks that the karyotype reader refuses the three chromosome spellings.

**Refusals whose answer changed.** None of these names is read, before or after.

- `t(v;11q23)` was "not valid", not "not supported" as this ticket said. It is now "not supported" at `v`. A broken band beside `v`, as in `t(v;11q)`, is still "not valid".
- A hyphen outside a translocation was "not valid". It is now "not supported", with the existing code `alteration.range.unsupported`.
- A subject like `CLDN18.2` followed by something unreadable now gets the reason that `CLDN18` would get. For example, `CLDN18.2 Inversion` stops at `Inversion`. A bare `CLDN18.2` is "not valid", as a bare `CLDN18` is.

**Every name read before reads the same.** 33,781 names went through all three readers before and after the change: the public case files, the page, the HGVS corpora and every quoted text in the Rust files. 1,542 readings came out before, and none changed. The same held for about 26,800 made-up neighbours of those names.

**Names read now that were refused before, in the case files:** exon range 1 (`GENE Exons 1-3 Mutation`, whose row is updated); space 0; hyphen 0; one-band duplication 0; protein form 0. Among the made-up neighbours, every newly read name was one of the five kinds.

**Trial breaks.** Each failed, then was undone.

| Break | Message |
|---|---|
| Drop the second band of a range | `specs/alteration-names.md:170` with the name `t(6;9)(p21~22;q34)`, written back as `t(6;9)(p21;q34)` against `t(6;9)(p21~p22;q34)` |
| Read `dup(7)(q34)` as the whole arm | `specs/alteration-names.md:186` with the name, written back as `dup(7)(q?)` against `dup(7)(q34)` |
| Read `v` as unknown | `code at specs/alteration-names.md:199` with the name `t(v;11q23)`, `iscn.short_form.unsupported` against `iscn.chromosome.unsupported` |
| Let `Exons 4-2` through | `outcome at specs/alteration-names.md:60` with the name `GENE Exons 4-2 Loss`, parsed against invalid. The Deletion row follows it, and a run stops at its first failure |

**Choices**

- No schema changed. The panel value's published pattern has no dot in a gene, so it still refuses `CLDN18.2 V600E`. Allowing it would need a new schema version.
- The page can now say `at = a space`, because a lone space in backticks can't be seen.
- The conversion from an alteration to a variant reference takes one exon, never a range. `GENE Exons 2-4 Deletion` can reach it now, so `joint_values.rs` checks that it is refused and doesn't lose its last exon.

**For the planner.** `Xp11 Loss`, with no number after a dot, is read today as a gene named Xp11. This ticket doesn't change that.
