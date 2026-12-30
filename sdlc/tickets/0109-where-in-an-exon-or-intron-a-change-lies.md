# 0109 — Where in an exon or intron a change lies

Status: COMPLETE.
Landed: 9493cc3bed47dbaab42767275b87092aca21c6fb

Wave A. Cut out of 0107, so that each has one rule.

## Problem

Two consumers know how far a change lies from the ends of its exon or intron, and `Region` (`crates/biodata/src/transcript_region.rs`) has no place for it. `TranscriptRegion` beside it says nearly the same thing a second time, without JSON.

## Wanted

- **`Region` gets `bases_to_start` and `bases_to_end`,** each optional by itself. Counted along the transcript from the changed base nearest to that end. An exon's own first and last base are 0, an intron's are 1, as in `c.100+1`. The rule stands beside the fields. An insertion counts from its neighbor farther from that end.
- **`TranscriptRegion` goes.** The one consumer that uses it keeps "before" and "after the transcript" for itself. A record says them as terms, `SO:0001631` and `SO:0001632`.
- What `Region` can read today gives the same value and the same JSON.

## Proof

- The first and the last base of an exon, the first and the last base of an intron, a deletion of several bases, and an insertion, on both strands. Each is written, read back and compared.
- The case that fails first: the last base of an exon has `bases_to_end` 0, the next base, in the intron, has `bases_to_start` 1.
- The numbers of three real changes are compared with what a second program says.

## Type review

Answered with 0107, questions 1, 4 and 5 (shortened here to `Region`, its two fields and `TranscriptRegion`):

1. **Does BioData have it already?** Yes. `Region` stays, with its JSON and two new optional fields. `TranscriptRegion` goes: it has no JSON, and one consumer uses it inside its program. That consumer keeps "before" and "after the transcript" for itself; a record says them as terms (`SO:0001631` and `SO:0001632`). The decision of 2026-12-13 is about growth after 1.0; we are before it.

4. **Which fields are optional, and what does empty mean?** `bases_to_start` and `bases_to_end` in `Region`, each optional by itself: *counted along the transcript from the changed base nearest to that end, where an exon's own first and last base are 0 and an intron's are 1, as in `c.100+1`.* An insertion counts from its neighbor farther from that end. Omitting either field means not stated; no plain strings are added.

5. **Who has to change when it changes?** `region/2` and the 15 other schemas that hold it keep their numbers: an older reader that drops the two new optional fields cannot misread the record, it only knows less. The one consumer of `TranscriptRegion` moves to `Region`.

Last base of exon 13 (*BRCA2* `NM_000059.4:c.7007G>A`):

```json
{"kind":"exon","number":13,"total":27,"bases_to_start":69,"bases_to_end":0}
```

Intron 2, seven bases before exon 3 (*BRCA2* `NM_000059.4:c.68-7T>A`):

```json
{"kind":"intron","number":2,"total":26,"bases_to_start":2543,"bases_to_end":7}
```

Without distances (same JSON as today):

```json
{"kind":"exon","number":6,"total":7}
```

Type review: yes, by BioData's PM, December 30, 2026. The two fields say something that no type holds today, their rule is written beside them, and one of two types for the same thing goes. The type is frozen only from 1.0 on.

## Where this stands

- Done (2026-12-30): added optional `bases_to_start` and `bases_to_end` (`Option<u32>`) and `Region::with_distances` to `Region`, removed `TranscriptRegion` and `TranscriptRegionKind`, boxed `VariantRef` inside private `SubjectFields`/`SubjectWire` (`crates/biodata/src/source_shapes.rs`) to keep `clippy::large_enum_variant` green with zero wire or API change, updated `sdlc/designs/2026-10-28-reconciliation.md`, added 32 rows to `schemas/reviews.md`, regenerated all 16 affected schemas and TypeScript declarations, verified three real changes against Ensembl VEP and GRCh38 MANE Select exon tables, and passed every `make gate` target.
- Not done / open: none in this repository; consumer migration off `TranscriptRegion` and `TranscriptConsequence` updates wait for ticket 0107 and the consumer move.
- Assumed / got in the way: `Region::with_distances` uses `Option<u32>` and refuses `0` in an intron (`transcript.region.distance`) without adding a new error type; growing `Region` pushed `VariantRef` over Clippy's enum-size threshold in `source_shapes.rs`, resolved by boxing `VariantRef` in the two private wrapper enums.

## Report

**What to doubt first:** `Region` enforces `> 0` for intron distances in Rust and Serde (`transcript.region.distance`), while JSON Schema keeps `minimum: 0` on each field (no `if`/`then`) so major schema numbers stay unchanged; callers still own counting from transcript coordinates (strand orientation, insertion neighbor choice, and exon/intron length bounds). Private `SubjectFields` and `SubjectWire` in `crates/biodata/src/source_shapes.rs` now box `VariantRef` to satisfy `clippy::large_enum_variant` without changing public API, JSON, or schemas.

**Three real changes (2026-12-30, Ensembl VEP REST `refseq=1&hgvs=1&numbers=1` and Ensembl GRCh38 MANE Select exon tables):**

- *BRCA2* `NM_000059.4:c.7007G>A` (`+`, `chr13:32346896`, VEP `exon=13/27`, exon 13 `32346827..32346896`, len 70): `bases_to_start=69`, `bases_to_end=0` (next base `c.7007+1`, intron 13 `32346897..32354860`, len 7964: `bases_to_start=1`, `bases_to_end=7964`).
- *BRCA2* `NM_000059.4:c.68-7T>A` (`+`, `chr13:32319070`, VEP `intron=2/26`, intron 2 `32316528..32319076`, len 2549): `bases_to_start=2543`, `bases_to_end=7` (matches HGVS `-7`).
- *BRCA1* `NM_007294.4:c.68_69del` (`-`, `chr17:43124028..43124029`, VEP `exon=2/23`, `cdna=181..182`, exon 2 `43124017..43124115`, len 99): `bases_to_start=86`, `bases_to_end=11`.

**Schemas changed and review rows:** 16 schemas changed in place with zero major number bumps (`biodata.region/2` plus 15 embedding schemas: `civic-common-statement/3`, `civic-member/3`, `civic-profile/3`, `civic-statement/4`, `cohort-observation/3`, `curated-implication/3`, `gnomad-counts/3`, `gnomad-population/3`, `population-frequency/10`, `predictor-score/3`, `statement/9`, `subject/3`, `transcript-consequence/3`, `variant-assertion/4`, `variant-ref/3`), with 32 `new optional field` / `no` rows (`0109`) in `schemas/reviews.md` (`/properties/bases_to_start`, `/properties/bases_to_end` on `region/2` and `/$defs/Region/properties/...` on the 15 others).

**What a consumer of `TranscriptRegion` has to change:** Move from `TranscriptRegion`/`TranscriptRegionKind` to `Region`/`RegionKind` via `Region::new(kind, Position1, Position1)` (and optional `.with_distances(start, end)`), converting `u16` ordinals/totals to `Position1`; keep upstream/downstream flanks consumer-internal or record them as `SO:0001631` / `SO:0001632`.

**What ran and what didn't:**

- Ran and passed: red run of `tests/region.rs` (5 new tests failed, 1 legacy test passed), `check-reconciliation.py --merged` (853 items, 0 problems), `check-fixture-provenance.py` (26 files), `check-schema-majors.py` (3 pinned commits vs 753 schemas), `unittest discover -s scripts` (50 tests), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked` (including doctests), `check-macro-callers.py`, `make check-public-schemas` (753 roots, 8,459 descriptions), `make check-crate-alone` (1,134 packaged files), `make check-typescript` (`generate-typescript.py --check` + `tsc --noEmit --strict`), and `make check-dependencies` (`cargo-shear`, no issues).
- Didn't run: one-shot `make gate` on a single host (Rust and TypeScript checks ran on the remote build host without Git history, and `check-schema-majors.py` ran locally against full Git history); external consumer builds outside this repository.
