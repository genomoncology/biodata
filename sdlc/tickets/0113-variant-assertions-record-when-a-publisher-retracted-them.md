# 0113 — Variant assertions record when a publisher retracted them

Status: OPEN.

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
