# 0112 — CIViC therapy interaction and direction stand once, in fixed words

Status: OPEN.

Wave A.

## Problem

`CivicStatement` (`crates/biodata/src/variant/statement/civic.rs`) holds `therapy_interaction_type` twice—once directly on `CivicStatement` and again inside `CivicStatement.statement: Option<CivicCommonStatement>` (`CivicCommonStatement` is only `Statement` flattened with a second `therapy_interaction_type`)—and stores both `direction` and `therapy_interaction_type` as plain `Option<Text>` beside a bare constant `DIRECTION_NOT_APPLICABLE = "NA"`. On real entries such as `EID36` (`NRAS Q61`, `Cetuximab` + `Chemotherapy`, `Supports`, `Combination`), one `CivicStatement` today repeats `therapy_interaction_type` or can contradict itself, and leaves CIViC's two fixed three-word vocabularies untyped.

## Wanted

- Add two `native_enum!` types in `variant/statement/civic.rs`, matching `CivicStatus`, `CivicKind` and `CivicSignificance`:
  - `CivicDirection`: `Supports => "SUPPORTS"`, `DoesNotSupport => "DOES_NOT_SUPPORT"`, `NotApplicable => "NA"`, plus `CivicDirection::from_assertion(String) -> Self` treating `"NA"` as `Unknown` (CIViC's `assertion_direction_type.rb` allows only `SUPPORTS` and `DOES_NOT_SUPPORT`).
  - `CivicTherapyInteractionType`: `Combination => "COMBINATION"`, `Substitutes => "SUBSTITUTES"`, `Sequential => "SEQUENTIAL"`.
- Change `CivicStatement.direction` to `Option<CivicDirection>`, `CivicStatement.therapy_interaction_type` to `Option<CivicTherapyInteractionType>`, and remove `CivicStatement::DIRECTION_NOT_APPLICABLE`.
- Change `CivicStatement.statement` from `Option<CivicCommonStatement>` to `Option<Statement>`, and delete `CivicCommonStatement` from `variant/statement/civic.rs`, `variant/statement/mod.rs`, `lib.rs`, tests and `schemas/` (`biodata.civic-common-statement/3`).
- Bump `biodata.civic-statement` from `/4` to `/5`.

## Proof

- Fails first: `CivicStatement` for `EID36` (`NRAS Q61`, `Predictive`, `direction: "SUPPORTS"`, `therapy_interaction_type: "COMBINATION"`) deserializes `"statement"` directly as `Statement`, reads both fields as typed enums, and round-trips to JSON with `therapy_interaction_type` written once.
- Fails first: `CivicDirection::from_assertion("NA".into()).is_unknown()` is true; an unlisted string such as `"SYNTHETIC_DIRECTION"` stays `Unknown(...)` and round-trips unchanged.
- Fails first: `CivicCommonStatement` is no longer exported from `biodata` and `biodata.civic-common-statement/3` is removed from `schemas/ids.json`.
- Unchanged: `Statement`, `CivicNativeClaim`, and every other `CivicStatement` field keep the same names, types and JSON, and CIViC GraphQL spellings (`"SUPPORTS"`, `"NA"`, `"COMBINATION"`, `"SEQUENTIAL"`) keep the exact same wire strings.

## Type review

1. **Does BioData have it already?** Twice for `therapy_interaction_type` (`CivicStatement` and `CivicCommonStatement` in `civic.rs`), and untyped for both fields. `Statement.direction` (`variant/statement/mod.rs`) holds VA-Spec `Direction` (`supports`/`disputes`/`neutral`), which cannot keep CIViC's native `DOES_NOT_SUPPORT` vs `NA` distinction. `CivicCommonStatement` is used nowhere else in BioData.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 ([Therapeutic Implication](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-therapeutic-implication.html)) and mCODE 4.0.0 state the therapy relationship once per implication (encoding `AND` via repeated `therapy-assessed` components and `OR` via separate `Observation` instances, without `SEQUENTIAL`). GA4GH VA-Spec 1.1.0 ([Statement](https://va-spec.ga4gh.org/en/1.1.0/core-information-model/entities/information-entities/statement.html)) states `direction` (`supports`, `disputes`, `neutral`) and `TherapyGroup.membershipOperator` (`AND`, `OR`) once. CIViC's [`evidence_item_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/entities/evidence_item_type.rb), [`assertion_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/entities/assertion_type.rb), [`evidence_direction_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/evidence_direction_type.rb), [`assertion_direction_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/assertion_direction_type.rb) and [`therapy_interaction_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/therapy_interaction_type.rb) each define one field and both 3-word lists.
3. **Which real file or consumer needs it?** Two consumers indexing CIViC's CC0 nightly summaries (2026-12-30). In [`nightly-ClinicalEvidenceSummaries.tsv`](https://civicdb.org/downloads/nightly/nightly-ClinicalEvidenceSummaries.tsv) (5,067 rows): `evidence_direction` is `Supports` (4,507), `Does Not Support` (543), `N/A` (17); `therapy_interaction_type` is `Combination` (365, e.g. `EID36`), `Substitutes` (336), `Sequential` (12), empty (4,354). In [`nightly-AssertionSummaries.tsv`](https://civicdb.org/downloads/nightly/nightly-AssertionSummaries.tsv) (235 rows): `assertion_direction` is `Supports` (235).
4. **Which fields are optional, and what does empty mean?** `statement`, `direction` and `therapy_interaction_type` stay optional; absent `therapy_interaction_type` means not stated (0 or 1 therapy). Both enums use `native_enum!` so future CIViC values stay marked `Unknown` without breaking readers; no plain strings remain.
5. **Who has to change when it changes?** Removing `CivicCommonStatement` bumps `biodata.civic-statement/4` (pin max `4`) to `/5`, retires `biodata.civic-common-statement/3` (which requires a retirement allowance in `scripts/check-schema-majors.py` or a pin move), and publishes `biodata.civic-direction/1` and `biodata.civic-therapy-interaction-type/1`. Consumers switch `CivicStatement.statement` directly to `Statement`, read `therapy_interaction_type` once from `CivicStatement`, and replace `Text` / `DIRECTION_NOT_APPLICABLE` with the new enums.

Type review: yes, by BioData's PM, December 30, 2026. A field that stood twice stands once, and two plain strings become CIViC's own fixed words, with room for a word that CIViC adds later.
