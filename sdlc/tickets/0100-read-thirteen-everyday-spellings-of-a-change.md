# 0100 — Read thirteen everyday spellings of a change

Status: OPEN.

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
