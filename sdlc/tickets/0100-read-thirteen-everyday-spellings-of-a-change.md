# 0100 — Read thirteen everyday spellings of a change

Status: COMPLETE.
Landed: 8cf7b788531b7a014131444ba89e915a01104ea8

## Outcome

`alteration::parse` reads thirteen everyday spellings of a change that it refuses today. Each comes out as a typed value that says everything the text said, and writes back.

The consumer that is still moving reads these from laboratory reports and can't, because only BioData may read a notation. Today it lists them as unread.

## Starts from

`specs/alteration-names.md`; `crates/biodata/src/alteration/coding.rs`, `event.rs`, `cytogenetic.rs` and `mod.rs`; `crates/biodata/src/hgvs/protein.rs`; `crates/biodata/src/iscn/`; `crates/biodata/tests/predicted_alterations.rs`.

## Behavior

Write the page `specs/alteration-names.md` first, one row for each form and for its nearest refused neighbor. Every example uses a well-known public change or a made-up one.

| Form | Made-up or public example | Refused today with |
| --- | --- | --- |
| 1. A protein change in parentheses, alone or after a coding change, with or without `p.` | `BRAF c.1799T>A (V600E)`, `BRAF (V600E)`, `BRAF p.(V600E)` | `alteration.multiplicity.unsupported`, `alteration.origin.invalid` |
| 2. An unknown coding change before a protein change | `BRAF c.? (V600E)` | `hgvs.base.invalid` |
| 3. An insertion that doesn't state its bases, before a protein change | `EGFR c.2300_2301ins (D770_N771insSVD)` | `hgvs.base.invalid` |
| 4. A frameshift that starts at the stop codon | `TP53 *394fs` | `alteration.protein.invalid` |
| 5. A stop codon that becomes an amino acid, with no word of the new end | `TP53 *394Q` | `alteration.protein.invalid` |
| 6. A rearrangement without its bands, or with one long arm unnamed | `t(9;22)`, `inv(16)` | `iscn.short_form.unsupported`, `iscn.event.invalid` |
| 7. Spaces around the hyphen in a range of counts | the count of structural variants written `3 - 5` | `alteration.cytogenetic.invalid` |
| 8. A coding interval written with `~` | `BRAF c.1700~c.1900 Mutation` | read, but `~` comes back as `-` |
| 9. The word `Synonymous` for a gene | `TP53 Synonymous` | `alteration.protein.invalid` |
| 10. An immunoglobulin gene's segment | `IGH (V) Somatic Hypermutation` | `alteration.segment.unsupported` |
| 11. A dot inside the first gene of a fusion | `RP11.2-ALK Fusion` (made up) | `alteration.shape.invalid` |
| 12. A stain's grade with or without its plus | `ERBB2 Expression (IHC = 2)`, `ERBB2 Expression (IHC = 0+)` | not looked up: state it in the Report |
| 13. More than one space between two parts | `BRAF V600E  c.1799T>A` | not looked up: state it in the Report |

1. **Parentheses keep their meaning.** HGVS writes a predicted protein change so. The value says that the text had them (a field that is absent when it had none), and is written back with them. `BRAF V600E` and `BRAF (V600E)` are never silently the same value.
2. An unknown coding change and an insertion without bases are typed as what they are. Nothing invents a base or a position.
3. `~` and `-` in a coding interval stay two things in the value.
4. In form 6 a value says which chromosomes and that no band was written. A band that is written wrongly is still refused.
5. Form 5 gives the same value as the stop extension of unknown length, `TP53 *394Qext*?`. Forms 12 and 13 give the value of the canonical spelling, and are written back canonically.
6. If the notation's own page speaks against one form, leave it out and tell the PM.

## Keeps

- Every text that is read today gives the same value, JSON and spelling, except `~` in form 8. `crates/biodata/tests/hgvs_layout.rs` is unchanged, and `hgvs::parse` stays strict: these are everyday spellings and belong to the alteration reader.
- Nothing is added to the kinds of change, their relations, or vocabularies: a wild type, an unknown status and an intermediate copy number stay refused.
- The schema changes only by optional additions.

## Proof

- The rows of the page run as tests. Each form has a test that fails first, a neighbor that stays refused, and a round trip through text and JSON.
- The property tests cover the new values.
- The time to read the public corpora is within a twentieth of before.
- `public-scan --diff origin/main` is clean before every push. `relay ticket check` passes.
- The Report lists every input form whose outcome changes, and every public type, field and function that changed.

## Where this stands

- What changes: `specs/alteration-names.md` adds rows for forms 1–11 and 13 (form 12 conflicts with section 5 of `specs/alteration-names.md` and is left out); `alteration::parse` reads all twelve forms through existing HGVS and ISCN parsers without changing `hgvs::parse`, `iscn::parse`, or `hgvs_layout.rs`; schemas gain only optional additions plus `biodata.alteration-segment/1`. Extra files beyond `Starts from`: `crates/biodata/src/hgvs/nucleotide.rs`, `crates/biodata/src/alteration/marker.rs`, `crates/biodata/src/alteration/pharmacogenomic.rs`, `crates/biodata/src/alteration_reference.rs`, `crates/biodata/src/panel/exact.rs`, `crates/biodata/tests/cases/public/{alteration-coding,alteration-protein,alteration-review-regressions}.jsonl`, `crates/biodata/tests/cases/public/provenance.toml`, `crates/biodata/tests/hgvs_properties.rs`, `crates/biodata/tests/notation_schema.rs`, `sdlc/designs/2026-10-28-reconciliation.md`, `schemas/`, `crates/biodata/schemas/`, and `bindings/typescript/`.
- What gets deleted: nothing is removed from the public API; four superseded fixture expectations in `crates/biodata/tests/cases/public/` are updated (`GENE c.0003~c.0009 Missense`, `BRAF V600E  (somatic)`, `BRAF  V600E`, `BRAF Ter600Q`).
- What will prove it: red-then-green spec and unit runs, property and schema tests, byte-identical before/after outcomes and timing on `public_corpora`, clean `public-scan --diff origin/main`, and `relay ticket check`.

## Report

### Forms whose outcome changes (12 of 13; form 12 left out, form 5 narrowed)

1. **Predicted protein in parentheses** (`BRAF (V600E)`, `BRAF p.(V600E)`, `BRAF c.1799T>A (V600E)`, `BRAF p.(=)`): `Change::PredictedProtein` (JSON `"predicted": true` inside `"protein"`, omitted on `Change::Protein`); writes parentheses back (`p.(=)` stays apart from `BRAF (=)`). `BRAF c.1799T>A (acquired)` stays `alteration.origin.invalid`; `FLT3 ITD ((Y599_E604dup))`, `BRAF ((V600E))`, `BRAF (somatic)`, `BRAF (acquired)` stay `alteration.multiplicity.unsupported`; `BRAF c.(1799T>A)` stays `alteration.predicted.unsupported`.
2. **Unknown coding before protein & whole-sequence origins** (`BRAF c.? (V600E)`, `BRAF c.? V600E`, `BRAF c.= (somatic)`, `BRAF c.? (somatic)`): `Whole` outcomes accept trailing space for a paired protein or origin suffix.
3. **Insertion without bases beside protein** (`EGFR c.2300_2301ins (D770_N771insSVD)`): `NaEdit::Insertion(None)`; standalone `EGFR c.2300_2301ins` and `EGFR c.2300_2301ins (acquired)` stay `hgvs.base.invalid`.
4. **Frameshift at stop codon** (`TP53 *394fs`, `TP53 *394Qfs*12`): `ProteinChange::Frameshift` at `Ter`; `*394*fs` and `*394Qfs*1` stay `hgvs.protein_edit.invalid`.
5. **Unambiguous stop-loss without `ext*?`** (`TP53 Ter394Q`, `BRAF Ter600Q`, `TP53 p.*394Q`, `TP53 p.(*394Q)`): `Extension::Stop { stop: Distance::Unknown }`, renders `*394Qext*?` / `(*394Qext*?)`. Without exception, `*<n><letter>` or `(*<n><letter>)`—alone or before/behind a coding change (`DPYD *2A`, `CYP3A5 *3C`, `TP53 *394Q`, `TP53 (*394Q)`, `DPYD c.1905+1G>A (*2A)`)—is refused with `alteration.star_or_stop.invalid` naming `*2A allele` and `*394Qext*?`; `TP53 *394*` stays `hgvs.protein_edit.invalid`.
6. **Rearrangements without bands or unnamed arm (`t`/`inv` only)** (`t(9;22)`, `inv(16)`, `der(9)t(9;22)`, `t(9;22)(q34;q)`, `inv(16)(p13q)`): empty breakpoints or `SiteKind::Arm` (`q` equals `q?`). `StrucLoss(13)(q)` and `del(5)(q)` stay `iscn.breakpoint.invalid`; `del(5)` and `fra(16)` stay `iscn.short_form.unsupported`.
7. **Spaces around count-range hyphen** (`StrucVarCount 3 - 5`): canonical `StrucVarCount 3-5`.
8. **Tilde coding interval** (`BRAF c.1700~c.1900 Mutation`, `GENE c.0003~c.0009 Missense`): `Scope::CodingSpan { tilde: true }`, writes `~` back.
9. **`Synonymous` word** (`TP53 Synonymous`): alias on `Category::Synonymous`, renders `TP53 (=)`.
10. **Immunoglobulin segment** (`IGH (V) Somatic Hypermutation`, `BRAF (V) Mutation`): `GeneEvent.segment = Some(Segment::V)` for `V`/`D`/`J`/`C` on any gene; `IGH (X) ...` stays `alteration.segment.unsupported`; `VariantRef::from_alteration` refuses segmented events.
11. **Dot inside first gene before `Fusion`/`Rearrangement` only** (`RP11.2-ALK Fusion`, `RP11.2-ALK Rearrangement`): `CLDN18.2-High Expression`, `RP11.2- Fusion`, and `Xp11.2-ALK Fusion` stay `alteration.shape.invalid`.
12. **IHC grade with/without `+` — left out**: `ERBB2 Expression (IHC = 2)` and `ERBB2 Expression (IHC = 0+)` stay `alteration.score.invalid` at `)` and `+` (respects section 5 and `0`/`0+` distinction).
13. **Multiple ASCII spaces between parts everywhere** (`BRAF V600E  c.1799T>A`, `BRAF  V600E`, `BRAF V600E  (somatic)`, `ERBB2 High  Expression`, `ERBB2 Expression  Positive`, `GENE-ITD  (somatic)`, multi-word ploidy/karyotype/signature phrases): collapsed canonically; tabs stay invalid.

Updated four rows in `crates/biodata/tests/cases/public/`: `GENE c.0003~c.0009 Missense`, `BRAF V600E  (somatic)`, `BRAF  V600E`, `BRAF Ter600Q`. Sections 16 and 17 of `specs/alteration-names.md` state HGVS lacks bare insertions and stop-codon frameshifts; only `alteration::parse` accepts them, while `hgvs::parse` and `iscn::parse` stay strict.

### Changed error codes (vs `main`)

- `DPYD *2A`, `CYP3A5 *3C`, `TP53 *394Q`, `*2A` beside coding: `hgvs.protein_edit.invalid` -> `alteration.star_or_stop.invalid`.
- `TP53 (*394Q)` (alone or before coding): `alteration.multiplicity.unsupported` -> `alteration.star_or_stop.invalid`.
- `DPYD c.1905+1G>A (*2A)`: `alteration.origin.invalid` -> `alteration.star_or_stop.invalid`.
- `BRAF (V600)`: `alteration.multiplicity.unsupported` -> `alteration.codon.unsupported`.
- `BRAF (p.V600E)`: `alteration.multiplicity.unsupported` -> `hgvs.protein_residue.invalid`; `BRAF (V600E`: `hgvs.protein_residue.invalid` -> `alteration.protein.invalid`; other single-parenthesized non-protein tokens (e.g. `GENE (Mutation)`, `GENE (c.9del14)`) now report the inner protein refusal instead of `alteration.multiplicity.unsupported`.
- `t(9)`: `iscn.short_form.unsupported` -> `iscn.event.invalid`; `TP53 Synonymous Mutation`: `hgvs.protein_position.invalid` -> `input.trailing.invalid`.
- Newly read forms + `(acquired)` now report `alteration.origin.invalid` (`GENE-ITD  (acquired)` matches `GENE-ITD (acquired)` with `hgvs.protein_opaque.unsupported`); `StrucVarCount 5 - 3` and `BRAF V600E  (somatic) (somatic)` keep their code with shifted span.

### Public API, schemas, and proof

- Added `alteration::Change::PredictedProtein { protein, coding: Option<Box<NaChange>> }` (`Change` stays 144 B, `Alteration` 168 B; `hgvs_layout.rs` unchanged; rustdoc & schema warn callers matching only `Protein` or ignoring JSON `"predicted"`), `alteration::AlterationCode::StarOrStopInvalid`, `alteration::Scope::CodingSpan.tilde: bool`, `alteration::Segment` (`biodata.alteration-segment/1`), `alteration::GeneEvent.segment: Option<Segment>`; widened `hgvs::NaEdit::Insertion(Option<Nucleotides>)` (strict `hgvs::parse` never yields `None`).
- Red runs: `9de92e7` (`BRAF (V600E)`), `17227ef` (`FLT3 ITD ((Y599_E604dup))`, `BRAF c.1799T>A (acquired)`), `019eb01` (`TP53 (*394Q)`).
- Public corpora (`crates/biodata/tests/corpora`, 26,187 lines, 5 runs `--test-threads=1` on same remote builder): before (`d53a0961`) median `0.2775s` (max `0.5189s`), after median `0.288s` (max `0.5178s`, +3.8% within 1/20); identical SHA-256 hashes for `clinvar.tsv`, `grammar.tsv`, `vrs.tsv`, `yen.tsv`.
