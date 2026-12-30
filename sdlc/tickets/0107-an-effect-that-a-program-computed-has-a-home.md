# 0107 — An effect that a program computed has a home

Status: COMPLETE.
Landed: 39fb7eec059a2ac0becbd885d43b5322790c0c43

Wave A. What two consumers need before they can send an effect that they computed themselves.

## Problem

`TranscriptConsequence` is a publisher's statement: it demands an attribution (`annotation.rs:156`) and at least one consequence term (`:173`). A program that computes the effect of a change on a transcript has no publisher to name, and it may name no term. The type is frozen by the decision of 2026-12-13.

## Wanted

Where in the transcript the change lies, with the bases to each end, is ticket 0109.

- **A computed effect has a home in `TranscriptConsequence`,** which then has exactly one origin: a publisher, or a program with its version. With a publisher all stays as strict as today. The JSON schema refuses both and neither, as the type does. The record holds:
  - the transcript and its strand (`Strand` exists);
  - the consequence terms, possibly none;
  - the protein's state: `known`, `unknown`, `absent`, `refused`. `absent` means only that there is none, as in an intron. `refused` comes with the program's own code. An unknown one may still have a name, such as `NP_000050.3:p.(Met1?)`;
  - who computed it, with version, instead of a publisher.
- **Four words to add:** `SO:0001567` stop retained (4,391 rows on GRCh38, 4,497 on GRCh37), `SO:0001631` before the transcript, `SO:0001632` after it, and `SO:0001577` for a deletion or insertion over the border of an exon.

## Proof

- Real effects from two consumers, as made-up copies: a missense change, a start loss, an intron, a change across two exons, a promoter, a refused protein.
- For each: written, read back, and compared field by field.
- Every `TranscriptConsequence` that can be read today gives the same value and the same JSON.

## Type review

1. **Does BioData have it already?** Nearly: `TranscriptConsequence` demands a publisher and a term. `Consequence` beside it allows no term, but has no JSON, names or origin. **I recommend one record: `TranscriptConsequence` also serves a computed effect.** It has exactly one origin, `attribution` (a publisher) or `computed_by` (a program and its version). The type refuses both and neither.
   - **With `attribution`** all stays as strict as today: at least one term, no state for the protein. What can be read today gives the same value and JSON. **With `computed_by`** the terms may be empty and the protein may have a state. `strand` is optional in both.
   - **The other way: a second record, `ComputedConsequence`.** The frozen type would stay untouched. But it repeats six of seven fields, and whoever shows effects reads two types for one thing. The check above keeps the same strictness, so I advise against it.
   - **May a frozen type change?** The decision of 2026-12-13 is about growth after 1.0. We are before it, and no consumer's code uses this type. After 1.0 only the second record is left.

2. **How do FHIR and mCODE say it, and then the others?**
   - *FHIR Genomics Reporting 3.0.0,* [Molecular Consequence](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-molecular-consequence.html): `transcript-ref-seq`, `coding-hgvs`, `protein-hgvs`, and `feature-consequence`, none to many, from Sequence Ontology. It keeps `performer` (who vouches) apart from `device` (what produced it), as we do. It has nothing for exon or intron. *mCODE 4.0.0* still has `molecular-consequence` inside its [variant](https://hl7.org/fhir/us/mcode/StructureDefinition-mcode-genomic-variant.html). We follow the newer one: an effect belongs to a transcript.
   - *Why a value is missing:* FHIR R4's [`dataAbsentReason`](https://hl7.org/fhir/R4/codesystem-data-absent-reason.html) has `unknown`, `not-applicable` (our `absent`) and `unsupported` (our `refused`). It only stands where there is no value; our `unknown` may have a name beside it.
   - *GA4GH VA-Spec 1.1.0,* draft [`VariantMolecularConsequenceProposition`](https://va-spec.ga4gh.org/en/1.1.0/va-standard-profiles/base-profiles/proposition-profiles.html#variantmolecularconsequenceproposition): at least one term, no state for the protein. Its `Agent` can be `software`. *Cat-VRS* has one term for a group of variants (`FunctionConstraint`), *VRS 2.1.1* nothing.
   - *Ensembl VEP 116* writes [`EXON`, `INTRON`](https://jun2026.archive.ensembl.org/info/docs/tools/vep/vep_formats.html) as number out of total, and `STRAND`; no reason for an empty protein name.
   - *Sequence Ontology (2026-08-07)* does have words where this ticket expects none: `SO:0001631` upstream_gene_variant for a promoter (Ensembl uses it) and `SO:0001577` complex_transcript_variant for a deletion over an exon's border. I'd add both and `SO:0001632` downstream_gene_variant, with `SO:0001567`.

3. **Which real file or consumer needs it?** Two consumers compute effects and define them themselves. The six examples are real answers; the program's name is made up. Start loss and promoter came without a term, and the promoter without a row for the transcript; the terms there are my proposal.

4. **Which fields are optional, and what does empty mean?** Demanded are `transcript`, `consequences` and one origin. An empty `consequences` means "the program names no term", never "no effect". No `protein_state`: the program doesn't say. No `region`: not inside one exon or intron, or not stated.

   | `protein_state` | Meaning | Real case | The type refuses |
   |---|---|---|---|
   | `known` | The change is predicted. | `NP_000050.3:p.(Arg2336His)` | it without a name |
   | `unknown` | There is a protein, and nobody can say what becomes of it. | `NP_000050.3:p.(Met1?)` | nothing |
   | `absent` | There is no protein change to name. | `NM_000059.4:c.68-7T>A`, in an intron | it with a name |
   | `refused` | The program gives no prediction. | `NM_020469.2:c.262A>G`, where genome and transcript differ | it with a name, or without the program's code |

   **Strings:** the program's name, version and refusal code are its own words; no shared list exists.

5. **Who has to change when it changes?** `transcript-consequence` goes from 3 to 4, because `attribution` becomes optional; no consumer publishes it. New: the program and the protein's state.

Missense, the last base of exon 13:

```json
{"transcript":"NM_000059.4","gene":{"label":"BRCA2"},"strand":"+","consequences":[{"system":"so","code":"SO:0001583"},{"system":"so","code":"SO:0001630"}],"coding_hgvs":"NM_000059.4:c.7007G>A","protein_hgvs":"NP_000050.3:p.(Arg2336His)","protein_state":{"kind":"known"},"region":{"kind":"exon","number":13,"total":27,"bases_to_start":69,"bases_to_end":0},"computed_by":{"name":"example-program","version":"1.4.0"}}
```

Start loss:

```json
{"transcript":"NM_000059.4","gene":{"label":"BRCA2"},"strand":"+","consequences":[{"system":"so","code":"SO:0002012"}],"coding_hgvs":"NM_000059.4:c.3G>A","protein_hgvs":"NP_000050.3:p.(Met1?)","protein_state":{"kind":"unknown"},"region":{"kind":"exon","number":2,"total":27,"bases_to_start":41,"bases_to_end":64},"computed_by":{"name":"example-program","version":"1.4.0"}}
```

Intron, seven bases before the next exon:

```json
{"transcript":"NM_000059.4","gene":{"label":"BRCA2"},"strand":"+","consequences":[{"system":"so","code":"SO:0001630"}],"coding_hgvs":"NM_000059.4:c.68-7T>A","protein_state":{"kind":"absent"},"region":{"kind":"intron","number":2,"total":26,"bases_to_start":2543,"bases_to_end":7},"computed_by":{"name":"example-program","version":"1.4.0"}}
```

Across exons 2 and 3, so no region:

```json
{"transcript":"NM_000059.4","gene":{"label":"BRCA2"},"strand":"+","consequences":[{"system":"so","code":"SO:0001822"}],"coding_hgvs":"NM_000059.4:c.67_69del","protein_hgvs":"NP_000050.3:p.(Asp23del)","protein_state":{"kind":"known"},"computed_by":{"name":"example-program","version":"1.4.0"}}
```

Promoter, `NC_000005.10:g.1295113G>A`. It lies before the transcript's first base, so there is no coding name and no region:

```json
{"transcript":"NM_198253.3","gene":{"label":"TERT"},"strand":"-","consequences":[{"system":"so","code":"SO:0001631"}],"protein_state":{"kind":"absent"},"computed_by":{"name":"example-program","version":"1.4.0"}}
```

Refused protein, `NC_000009.12:g.133257521T>C`. GRCh38 has more or fewer bases here than the transcript, so the program names neither term nor protein:

```json
{"transcript":"NM_020469.2","gene":{"label":"ABO"},"strand":"-","consequences":[],"coding_hgvs":"NM_020469.2:c.262A>G","protein_state":{"kind":"refused","code":"other_bases"},"region":{"kind":"exon","number":6,"total":7},"computed_by":{"name":"example-program","version":"1.4.0"}}
```

Type review: yes, by BioData's PM, December 30, 2026. One record with exactly one origin is better than two for the same thing; a publisher's statement stays as strict and reads as before.

## Where this stands

- Done (2026-12-30): added `Program`, `ProteinState`, four `SoTerm` variants (`SO:0001567`, `SO:0001631`, `SO:0001632`, `SO:0001577`), origin XOR (`attribution` vs `computed_by`), optional `strand` and checked `protein_state` rules on `TranscriptConsequence`, merged `origin/main` with landed 0109, added the two agreed `Region` distance sentences and tests (`NM_007294.4:c.5266dup`, `NM_000059.4:c.7007_7007+1insA`), regenerated all schemas and TypeScript declarations, updated `sdlc/designs/2026-10-28-reconciliation.md`, and passed every `make gate` target.
- Not done / open: none in this repository; consumer adoption of `biodata.transcript-consequence/4` and adding `Region` description review rows once consumer pins advance past 0109 remain outside this ticket.
- Assumed / got in the way: Serde ignores `deny_unknown_fields` on unit enum variants and accepts sequences for internally tagged unit variants, so `ProteinState` deserializes through an empty-struct helper under `object_deserialize!` to keep Rust and JSON Schema strict together; the first remote build host refused a worktree slot, so builds ran on the fallback remote host.

## Report

**What to doubt first:** JSON Schema enforces origin XOR (`oneOf` on non-null `attribution` vs `computed_by`), publisher nonempty `consequences` and absent `protein_state`, computed `protein_state` pairing (`known` requires non-null `protein_hgvs`; `absent` and `refused` forbid it), `Program` fields, `ProteinState` variants (requiring nonempty `code` on `refused`), `Strand`, `SoCode`, and `additionalProperties: false`. Only transcript accession kind, SO-consequence-only terms, and duplicate terms stay Rust/Serde-only, as in `/3`. `schemas/reviews.md` keeps 0109's 32 `new optional field` rows and holds no `description` rows for the two added `Region` sentences because `schemas/pins.json` still pins pre-0109 commits and `check-schema-majors.py` fails on dead rows; `check-schema-majors.py --pin c138cca` confirms only those 30 `Region` description updates appear against `main`.

**Review fix (schema strictness):** Both branches of `TranscriptConsequence`'s `oneOf` now enforce the full origin and `protein_state` rules directly in `biodata.transcript-consequence/4` (no `schema_exceptions.rs` entries needed for `protein_state`), and the both/neither origin tests assert `consequence.origin.invalid`. The new schema strictness test failed red against the prior `/4` schema and now passes with all `make gate` targets green.

**Six review examples (`example-program`) vs what the type refuses:**

- Missense (`BRCA2` exon 13, `known` + `protein_hgvs`): refuses `known` without `protein_hgvs`, or a stray `code` field.
- Start loss (`BRCA2` exon 2, `unknown` + `protein_hgvs`): accepts `unknown` with or without `protein_hgvs`; refuses a stray `code` field or any `protein_state` with `attribution`.
- Intron (`BRCA2` intron 2, `absent`, no `protein_hgvs`): refuses `absent` with `protein_hgvs`, or distance `0` in an intron.
- Across exons 2–3 (`BRCA2`, `known` + `protein_hgvs`, no `region`): refuses `known` without `protein_hgvs`.
- Promoter (`TERT` `-` strand, `SO:0001631`, `absent`, no `coding_hgvs`/`region`): refuses `absent` with `protein_hgvs`, or an unlisted SO code.
- Refused protein (`ABO` `-` strand, `consequences: []`, `refused` + `code: "other_bases"`): refuses `refused` with `protein_hgvs`, missing/blank `code`, or empty `consequences` with `attribution`; both or neither origin (including `null`) is refused by type and schema across all cases.

**Schemas:** 2 new (`biodata.program/1`, `biodata.protein-state/1`); 1 replaced (`biodata.transcript-consequence/3` gone, `biodata.transcript-consequence/4` added because `attribution` became optional); 23 updated in place with unchanged major numbers (`biodata.region/2` for the two distance sentences, `biodata.so-code/2` plus 7 `SoCode`-only schemas for the four SO codes, and 14 schemas embedding both `Region` and `SoCode`).

**What a consumer has to change:** `TranscriptConsequence::attribution(&self)` now returns `Option<&Attribution>` instead of `&Attribution`; `TranscriptConsequence::new` keeps its 7-argument publisher signature and gains `computed`, `with_gene`, `with_strand`, `with_coding_hgvs`, `with_protein`, `with_region`, and field accessors. Consumers move from `biodata.transcript-consequence/3` to `/4`, handle the four new `SoTerm` variants (`StopRetained`, `UpstreamGene`, `DownstreamGene`, `ComplexTranscript`), and handle `ConsequenceError::Origin` and `ConsequenceError::ProteinState`.

**What ran and what didn't:**

- Ran and passed: red run of `tests/transcript_consequence.rs` (initial 5 failed / 1 passed; review-fix schema test 1 failed / 8 passed); `check-reconciliation.py --merged` (855 public items, 0 problems), `check-fixture-provenance.py` (26 files), `check-schema-majors.py` (3 pins vs 755 schemas), `unittest discover -s scripts` (50 tests), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked` (including doctests, 9 `transcript_consequence` and 9 `region` tests), `check-macro-callers.py` (basic, serde, schema), `make check-public-schemas` (755 roots, 8,484 descriptions), `make check-crate-alone` (1,137 files), `make check-typescript` (755 roots + `tsc --noEmit --strict`), and `make check-dependencies` (`cargo-shear`, no issues).
- Didn't run: single-host `make gate` (Rust and TypeScript checks ran on the remote build host without Git history, and `check-schema-majors.py` ran locally with full Git history); external consumer builds outside this repository.
