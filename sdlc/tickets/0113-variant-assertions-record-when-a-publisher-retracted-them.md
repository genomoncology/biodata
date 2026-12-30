# 0113 — Variant assertions record when a publisher retracted them

Status: COMPLETE.
Landed: a940f2ec5ce8fadc753b8da74ede5cfee7c2f1ff

Wave A.

## Problem

`VariantAssertion` (`crates/biodata/src/variant/statement/assertion.rs`) has no field for whether the publisher withdrew or retracted an assertion. ClinGen's Evidence Repository marks retracted expert-panel curations in its `Retracted` column—for example `CA199322` (`MECP2` `NM_001110792.2:c.1250C>T`, `MONDO:0010726`, `Assertion: Benign`, `Retracted: true`, UUID `88dbea59-2fc0-49e6-9200-9a675d39f17a`)—so a consumer sending that row today either drops it or emits it as if it were an active Benign classification.

## Wanted

- Add optional `pub retracted: Option<bool>` to `VariantAssertion` (`variant/statement/assertion.rs`), omitted on the wire when `None`:
  - `Some(true)`: the publisher explicitly marks this assertion retracted or withdrawn.
  - `Some(false)`: the publisher explicitly states this assertion is not retracted.
  - `None`: not stated or not held by the sender (never interpreted as `false`).
- Do not duplicate retraction in `Statement.status`; `VariantAssertion.retracted` is the single home for withdrawal on `VariantAssertion`.
- Bump `biodata.variant-assertion` from `/4` to `/5` because an older reader that drops `"retracted": true` would silently misread a withdrawn classification as active. (ClinVar's separate `<DeletedSCVList>` deletion tombstones carry no classification and stay out of scope until a consumer sends them.)

## Proof

- Fails first: `VariantAssertion` for ClinGen `CA199322` (`kind: "erepo"`, `domain: "germline"`, `retracted: true`, `statement` Benign) serializes with `"retracted": true` and round-trips to the exact same value and JSON.
- Fails first: `retracted: Some(false)` serializes `"retracted": false` (never stripped as a default) and differs from `retracted: None` (omitted from JSON).
- Fails first: schema check confirms `biodata.variant-assertion/5` is published and `biodata.variant-assertion/4` is retired.
- Unchanged: every existing `VariantAssertion` JSON without `"retracted"` deserializes with `retracted: None` and serializes identically.

## Type review

1. **Does BioData have it already?** No. `Statement.status` (`variant/statement/mod.rs`) holds optional free `Term` text, is absent on `unmapped` rows, and is not a typed withdrawal modifier. `VariantAssertion` has no retraction field.
2. **How do FHIR and mCODE say it, and then the others?** FHIR R4 [`Observation.status`](https://hl7.org/fhir/R4/observation.html) (inherited by FHIR Genomics Reporting 3.0.0 and mCODE 4.0.0) marks record status (`final`, `amended`, `cancelled`, `entered-in-error`) as a modifier element (`isModifier = true`) because ignoring it reverses clinical meaning. GA4GH VA-Spec 1.1.0 ([Statement](https://va-spec.ga4gh.org/en/1.1.0/core-information-model/entities/information-entities/statement.html)) has no dedicated `retracted` boolean. ClinGen's ERepo export carries a boolean `Retracted` column independent of version history; we follow FHIR's modifier-safety rule by bumping the schema major number.
3. **Which real file or consumer needs it?** Two consumers reading ClinGen's Evidence Repository ([`erepo.tabbed.txt`](https://erepo.clinicalgenome.org/evrepo/api/classifications/all?format=tabbed), CC0, checked 2026-12-30). In the first 5,904 rows: `Retracted` is `'false'` in 5,897 rows and `'true'` in 6 rows (9 rows in a consumer's full index), including `CA199322` (`MECP2`), `CA134968` (`GJB2`), `CA399802407` and `CA399802416` (`ITGA2B`).
4. **Which fields are optional, and what does empty mean?** `retracted` is optional (`Option<bool>`): absent means not stated (never "not retracted"), and `false` means explicitly not retracted. Because `retracted` is boolean rather than a word list, any richer status word a publisher adds tomorrow belongs in `Statement.status: Option<Term>` (keeping its verbatim `label`) and is never collapsed into `false` or dropped silently.
5. **Who has to change when it changes?** `biodata.variant-assertion/4` bumps to `biodata.variant-assertion/5` because an older reader that ignores `"retracted": true` misreads a retracted curation as an active classification. Every consumer publishing or reading `VariantAssertion` updates to `/5` and must handle `retracted == Some(true)` before treating the assertion as active.

Type review: yes, by BioData's PM, December 30, 2026. A withdrawn assessment read as a valid one is the worst reading a consumer can make; the flag says true, false or not stated, and the number goes up because an older reader would miss it.

## Where this stands

- Done (2026-12-30): added optional `pub retracted: Option<bool>` (omitted on the wire when `None`) to `VariantAssertion` in `crates/biodata/src/variant/statement/assertion.rs`, bumped `biodata.variant-assertion` from `/4` to `/5` in `schemas/ids.json`, recorded the `/properties/retracted` misreading row for `0113` in `schemas/reviews.md`, regenerated the checked-in schema and TypeScript declarations (retiring `/4`), updated `crates/biodata/tests/object_inputs.rs` and `crates/biodata/tests/values_variant_assertion_contracts.rs`, verified live ClinGen Evidence Repository counts, and passed every `make gate` target.
- Not done / open: none in this repository; consumers reading or emitting `VariantAssertion` still need to adopt `biodata.variant-assertion/5` and act on `retracted == Some(true)`.
- Assumed / got in the way: `"retracted": null` deserializes to `None` and serializes omitted, matching every other `Option<T>` field on `VariantAssertion`. Nothing blocked the build; the change is 6 lines of production Rust.

## Report

**What to doubt first:** `VariantAssertion` accepts `"retracted": null` as `None` (absent) and omits it on serialization, matching other optional fields; callers must still treat `None` as "not stated", never as active, and must check `retracted == Some(true)` before using `statement` or `unmapped` as a valid classification. `VariantAssertion` still allows unknown JSON fields on deserialization, so an older `/4` reader will silently drop `"retracted": true` unless the consumer enforces the `/5` schema ID.

**Counts from real files:** Checked the live ClinGen Evidence Repository tabbed export (`erepo.tabbed.txt`, CC0, 2026-12-30): 14,380 lines (1 header + 14,379 data rows), with `Retracted` equal to `'false'` in 14,373 rows, `'true'` in 6 rows, and 0 blank or non-boolean rows. In the first 5,904 lines (5,903 data rows), `Retracted` is `'false'` in 5,897 rows and `'true'` in 6 rows, matching the ticket's prefix count; however, the full live export contains 6 retracted rows total (rows 1016 `CA134968` `GJB2`, 1316 `CA179511` `USH2A`, 1924 `CA399802407` `ITGA2B`, 1953 `CA399802416` `ITGA2B`, 3010 `CA199322` `MECP2`, and 3788 `CA291612` `UBE3A`), not the 9 rows noted from a consumer's index.

**Schemas changed:** Only `biodata.variant-assertion` changed, bumping from `biodata.variant-assertion/4` to `biodata.variant-assertion/5` (replacing `schemas/biodata.variant-assertion-4.schema.json`, `crates/biodata/schemas/biodata.variant-assertion-4.schema.json`, and `bindings/typescript/variant-assertion-4.d.ts`, and updating `schemas/ids.json`, `crates/biodata/schemas/published.rs`, `bindings/typescript/index.d.ts`, and `schemas/reviews.md`). Its major number went up once above pinned `/4` because dropping `"retracted": true` lets an older reader misread a withdrawn classification as active. None of the other 752 published schemas embed `VariantAssertion`, so no other schema changed or bumped.

**What a consumer has to change:** Update any pinned schema ID or TypeScript import from `biodata.variant-assertion/4` (`variant-assertion-4`) to `biodata.variant-assertion/5` (`variant-assertion-5`), populate `retracted: Some(true)` or `Some(false)` when the publisher states withdrawal (such as ClinGen ERepo's `Retracted` column) and leave `None` when not stated, and gate downstream clinical use on `retracted != Some(true)`. Rust callers using `VariantAssertion::new` or struct patterns with `..` need no signature change because `VariantAssertion` is `#[non_exhaustive]`.

**What ran and what didn't:** Saw all three "Fails first" tests fail red (`CA199322` dropped `"retracted": true`, `Some(false)` matched absent, and `/5` was absent) while the "Unchanged" test passed green before any production code. After the change, every target of `make gate` passed: `check-reconciliation.py --merged` (853 items, 0 problems), `check-fixture-provenance.py` (26 files), `check-schema-majors.py` against full Git history (3 pinned commits, 753 schemas), `unittest` (50 script tests), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked`, `check-macro-callers.py` (`basic`, `serde`, `schema`), `check-public-schemas` (753 roots, 8,460 descriptions), `check-crate-alone`, `check-typescript` (753 roots + `tsc --strict`), and `check-dependencies` (`cargo-shear`: 0 issues). Nothing was skipped.

**Review follow-up (2026-12-30):** Added the two requested sentences to `VariantAssertion.retracted` (`assertion.rs`) and the cross-reference sentence to `Statement.status` (`mod.rs`), regenerated the five affected schemas and TypeScript files while keeping `biodata.variant-assertion/5` at `/5` and the four other schemas (`biodata.statement/9`, `biodata.civic-common-statement/3`, `biodata.civic-statement/4`, `biodata.curated-implication/3`) at their current major numbers with four `description` (`no`) rows in `schemas/reviews.md`, and re-passed `make gate` and `check-schema-majors.py`.
