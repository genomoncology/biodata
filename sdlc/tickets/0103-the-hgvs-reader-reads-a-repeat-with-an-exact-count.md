# 0103 — The HGVS reader reads a repeat with an exact count

Status: COMPLETE.
Landed: 18287acad5ab4a00a30d6ad23e456816b6f5143a

## Problem

The strict HGVS reader refuses every repeat with `hgvs.repeat.unsupported`. ClinVar writes about 6 in 1,000 of its titles as a repeat with an exact count, such as `NM_003491.4:c.586GAG[1]`. The second consumer asked for these. Ticket 0087 covers repeats as a whole and stays held; this one takes its simplest part.

## Change

Read a DNA repeat of one unit with an exact count, for genomic, coding, noncoding and mitochondrial references:

| Text | Location | Unit | Count |
|---|---|---|---|
| `NM_003491.4:c.586GAG[1]` | 586 | GAG | 1 |
| `NM_002111.8:c.52CAG[20]` | 52 | CAG | 20 |
| `NC_000004.12:g.3074877CAG[20]` | 3074877 | CAG | 20 |
| `NM_003491.4:c.586_588[1]` | 586 to 588 | not stated | 1 |

- A new value of `NaEdit`, so that code which matches on all values stops compiling until it decides. The location stays where every other edit has it.
- The value holds what the text says: the unit, if stated, and the count. It says nothing about the reference: not how many units are there, nor whether the change is a gain or a loss.
- A text with one position and no unit is refused, since nothing says what is repeated.
- A range together with a unit: read it only if HGVS 21.1.5 allows that form. Then refuse it when the length of the range is known and isn't a multiple of the unit's length.
- A count of zero stays refused, unless HGVS 21.1.5 gives it a meaning.

Still refused with today's code: a range of counts or an unknown count, several units in a row, repeats of RNA and protein, and `N[15]` in insertions.

## Keeps

- Every text that parses today gives the same value and the same JSON.
- `crates/biodata/tests/hgvs_layout.rs` stays as it is: no value grows.
- A refusal carries no source text.

## Proof

- The page in `specs/` that covers nucleotide changes first, then the code. Cases for each row above, each refusal, and text to value to text without a difference.
- The licensed corpus: a list of how many names change from refused to read, and none in the other direction.
- `alteration` either carries the new value or refuses it by name. It never reads it as another change.
- Schemas regenerated, with the list of those that take a new major version.
- `public-scan` says 0 before each push. The PM reviews, and lands it.

## Where this stands

The strict reader and alteration shorthand now carry one exact DNA repeat.
Only that subset lost the blanket refusal. Reference checks, mixed units, uncertain counts and the rest of 0087 stay open.
The executable page, published examples, layout checks and regenerated contracts pass.

Files include the new nucleotide page, its index and test runner, the public nucleotide cases, alteration examples, panel exactness and its tests, the nucleotide reader, loose-reader tests, the schema registry and generated schemas and TypeScript.

## Report

**Doubt the range first.** A range without letters is a ticket requirement. The DNA syntax does not explicitly give that spelling. The reader keeps the unit absent. When both are written, a known span must contain a whole number of units. The count is independent of that span.

### HGVS 21.1.5

- **Range with a unit** — Yes. [Repeated sequences, Notes and Examples](https://hgvs-nomenclature.org/stable/recommendations/DNA/repeated/#notes) show the whole reference interval beside one unit. The [DNA syntax](https://github.com/HGVSnomenclature/hgvs-nomenclature/blob/21.1.5/docs/syntax.yaml) lists only a position for a unique repeat. The examples explicitly use both forms. The notes restrict stated units in coding sequence to multiples of three, excluding introns and UTRs.
- **Zero** — Neither the [syntax file](https://github.com/HGVSnomenclature/hgvs-nomenclature/blob/21.1.5/docs/syntax.yaml) nor [Repeated sequences, Syntax](https://hgvs-nomenclature.org/stable/recommendations/DNA/repeated/#syntax) assigns zero a meaning. They define a total copy count. Keep zero refused.
- **First copy** — [Examples and Discussion](https://hgvs-nomenclature.org/stable/recommendations/DNA/repeated/#examples) describe the start of the reported run, with the unit chosen under the 3′ rule. The DNA syntax says only ordinal position. It does not explicitly require the first possible copy in a maximal run. Placement and checking the reference belong to the caller.

### What changed

- `NaEdit::Repeat { unit: Option<Nucleotides>, count: NonZeroU32 }` serializes as `{"repeat":{"unit":"AC","count":3}}` or `{"repeat":{"count":3}}`. The location stays in `NaBody::Edit`. No new refusal codes or changes to old JSON shapes.
- Read definite points with a unit and definite ranges with or without one for `g.`, `c.`, `n.` and `m.`, including predictions, offsets, UTRs and uppercase ambiguity codes. Counts and coordinates must be unpadded. Loose DNA case correction records its departure.
- The shared alteration reader keeps the edit. Panel targets need a stated unambiguous unit. The loose identity and inversion rules, inserted reference check and bare insertion check still match only their own edits.
- Unknown and ranged counts, multiple units, alleles, counted insertions, RNA, protein and `o.` repeats stay outside this change. Tests cover those boundaries, reversed ranges, unknown distances, overflow and round trips.

### Schema majors

The ten families below include the new edit. Both schema copies and TypeScript were regenerated. Names omit `biodata.`.

| Major | Families |
|---|---|
| 1 → 2 | `hgvs-loose-hgvs` |
| 2 → 3 | `hgvs-na-edit`, `hgvs-na-body`, `hgvs-na-change`, `hgvs-change`, `hgvs`, `alteration-gene-event` |
| 3 → 4 | `alteration-change` |
| 4 → 5 | `alteration-kind`, `alteration` |

### Checks

The new page failed on the original reader at its first exact repeat. The padded-coordinate case failed before the spelling check. Focused tests and `make gate` passed, including 714 Rust tests, all 528 published examples, unchanged layout, fixture provenance, formatting, lint, schema checks, packaging, TypeScript and dependency checks. The last run reused the gate's local dependency checker. The first gate installed it in its temporary target directory despite the attempted skip. The cumulative ticket diff had zero findings before each push. A whole-tree scan also flagged 180 pre-existing uses of a biological term.

### ClinVar, May 2026

| Input | Total | Newly read | Newly refused | Same value and JSON | Changed value | Refused both times |
|---|---:|---:|---:|---:|---:|---:|
| Titles as published | 4,524,432 | 8,423 | 0 | 913,139 | 0 | 3,602,870 |
| Extracted names | 4,524,432 | 20,262 | 0 | 4,443,913 | 0 | 60,257 |
