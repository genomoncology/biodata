# 0116 — A somatic impact in ClinVar is one checked pair

Status: COMPLETE.
Landed: d494ad60d52e145167a5393b905fee91dc729a42

Wave A. Cut from the ticket on review status and origin (0115); it uses the same files.

## Problem

`AssertionDetail.impact_assertion_type` and `AssertionDetail.impact_clinical_significance` (`crates/biodata/src/variant/statement/assertion_detail.rs`) are two independent `Option<Text>`. So one record can say `"diagnostic"` and `"resistance"` together, which ClinVar never does: its somatic impact is one of seven fixed pairs (for example `SCV005870910` on `VCV000013961`).

## The rule

**A somatic impact is one value: what kind of impact, and the significance that belongs to it.** A pair is refused only when both words are known and don't belong together. A word that ClinVar adds tomorrow is kept.

## Wanted

- **Somatic clinical impact (`clinvar_value.rs`, `assertion_detail.rs`, `lib.rs`):** define `native_enum!` `ClinvarImpactAssertionType` (`therapeutic`, `diagnostic`, `prognostic`, plus `Unknown(SourceText)`) and `ClinvarImpactSignificance` (`sensitivity_response`, `resistance`, `reduced_sensitivity`, `supports_diagnosis`, `excludes_diagnosis`, `better_outcome`, `poor_outcome`, plus `Unknown(SourceText)` and `from_source_label(&str) -> Self` mapping XML text and keeping any new word in `Unknown`). Wrap them in checked `ClinvarClinicalImpact` (`new(assertion_type, significance: Option<...>)` + `TryFrom` on JSON) that refuses a pair **only when both words are known and do not belong together** (`therapeutic` only `sensitivity_response`/`resistance`/`reduced_sensitivity`; `diagnostic` only `supports_diagnosis`/`excludes_diagnosis`; `prognostic` only `better_outcome`/`poor_outcome`). Replace `impact_assertion_type` and `impact_clinical_significance` on `AssertionDetail` with `pub clinical_impact: Option<ClinvarClinicalImpact>` (keep `impact_therapies: Option<Text>`).

## Proof

- Fails first: `ClinvarClinicalImpact` accepts all 7 known pairs (`SCV005870910` `therapeutic`+`sensitivity_response`, `diagnostic`+`excludes_diagnosis`), `significance: None`, and pairs with an `Unknown` word, while refusing mismatched known pairs (`diagnostic`+`resistance`, `prognostic`+`supports_diagnosis`, `therapeutic`+`better_outcome`) in Rust and JSON.
- Fails first: an unlisted word (`Unknown("partial sensitivity")`) round-trips unchanged, beside a known kind and beside an unknown one.
- Every pair in today's `ClinVarVCVRelease` or, if that is too large to read, in `submission_summary.txt.gz`, is read and counted; none is refused.
- Unchanged: `impact_therapies`, every other field of `AssertionDetail`, and every record without a somatic impact.

## Type review

1. **Does BioData have it already?** No. `Statement`'s `Proposition` and `Predicate` model general claims of GA4GH's VA-Spec; `AssertionDetail` holds ClinVar's own attributes without deriving a predicate from them.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 splits it across its [diagnostic](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-diagnostic-implication.html) and [therapeutic implication](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-therapeutic-implication.html), so there too the kind and the significance belong together. GA4GH VA-Spec 1.1.0 has a [proposition profile](https://va-spec.ga4gh.org/en/1.1.0/va-standard-profiles/base-profiles/proposition-profiles.html) for each kind. ClinVar defines the pairs in [`submission_api_schema.json`](https://github.com/ncbi/clinvar/blob/master/submission_api_schema/submission_api_schema.json) (`assertionTypeForClinicalImpact`).
3. **Which real file or consumer needs it?** Two consumers indexing ClinVar. Across a consumer's index, somatic impact pairs match by family (`diagnostic`/`supports diagnosis` 1,510; `prognostic` 34 = `better outcome` 27 + `poor outcome` 7; `therapeutic` 13 = `sensitivity/response` 8 + `reduced sensitivity` 3 + `resistance` 2; `excludes diagnosis` 0 live, 1 of 7 schema values).
4. **Which fields are optional, and what does empty mean?** `clinical_impact` is optional: empty means that ClinVar states no somatic impact. `significance` inside it is optional: empty means that ClinVar names the kind alone. A new word stays in `Unknown(SourceText)`, never as "not stated".
5. **Who has to change when it changes?** The two consumers read one field instead of two. `biodata.assertion-detail` stays at `/4` and `biodata.variant-assertion` at `/5`, both opened by 0115 and 0113 since the last joint move. New: `biodata.clinvar-clinical-impact/1`, `biodata.clinvar-impact-assertion-type/1`, `biodata.clinvar-impact-significance/1`.

Type review: yes, by BioData's PM, December 30, 2026. Two strings that can contradict each other become one checked pair, and a new word stays readable.

## Where this stands

- Done: added `ClinvarImpactAssertionType`, `ClinvarImpactSignificance` (with `from_source_label`), `ClinvarClinicalImpact` (checked pair with JSON `TryFrom` and schema constraint), and `ClinVarValueError::ClinicalImpactMismatch` in `clinvar_value.rs`; exported them in `lib.rs`; replaced `impact_assertion_type` and `impact_clinical_significance` on `AssertionDetail` with `clinical_impact: Option<ClinvarClinicalImpact>`; updated `sdlc/designs/2026-10-28-reconciliation.md`, `schemas/reviews.md`, `schemas/ids.json`, generated schemas/TypeScript, and tests; verified all 3,149 live ClinVar VCV XML pairs and passed full `make gate`.
- Not done: nothing remains open in BioData; two consumers still need to switch to `AssertionDetail.clinical_impact`.
- Assumed / got in the way: nothing blocked the build. Because `ClinvarImpactAssertionType` has no case-folding helper, 8 live ClinVar submissions spelling `ClinicalImpactAssertionType="Therapeutic"` stay verbatim in `Unknown("Therapeutic")` rather than mapping to `Therapeutic`, and are accepted without refusal alongside `SensitivityResponse`.

## Report

**What to doubt first:** both `from_source_label` functions read ClinVar's XML words whatever their ASCII capitals, because 8 live submissions write `"Therapeutic"`; JSON knows only the listed codes, so `"Therapeutic"` there stays in `Unknown`. They map only ClinVar XML spellings (`"sensitivity/response"`, `"reduced sensitivity"`, etc.), while JSON uses snake_case wire spellings (`"sensitivity_response"`, etc.). `ClinVarValueError` is not `#[non_exhaustive]`, so adding `ClinicalImpactMismatch` breaks exhaustive matches on it. `ClinvarClinicalImpact` omits `deny_unknown_fields` to match growable assertion records.

**Counts from the real files (NCBI ClinVar public domain, checked 2026-12-30):**
- `submission_api_schema.json` (`assertionTypeForClinicalImpact`): 7 pairs across 3 assertion types, matching all 3 `ClinvarImpactAssertionType` and 7 `ClinvarImpactSignificance` variants.
- `ClinVarVCVRelease_2026-1228.xml.gz` (`ReleaseDate="2026-12-28"`): 3,149 pairs total (1,573 aggregate `<Description>` + 1,576 submission `<SomaticClinicalImpact>`) plus 176 tier-only submissions without impact attributes (matching `submission_summary.txt.gz` of 2026-12-27: 1,752 somatic submissions = 1,018 Tier I + 558 Tier II + 126 Tier III + 50 Tier IV). Every pair has both attributes and 0 of 3,149 were refused by `ClinvarClinicalImpact::new`, JSON round-trip, and the published JSON schema: aggregate `diagnostic`/`supports diagnosis` 1,521, `prognostic`/`better outcome` 27, `prognostic`/`poor outcome` 7, `therapeutic`/`sensitivity/response` 13, `therapeutic`/`reduced sensitivity` 3, `therapeutic`/`resistance` 2; submissions match except `therapeutic`/`sensitivity/response` 8 and capitalized `Therapeutic`/`sensitivity/response` 8 (read as `Therapeutic` since `from_source_label` ignores capitals); `excludes diagnosis` 0 live. Discrepancies vs ticket Q3: 1,521 vs 1,510 diagnostic pairs, 13 aggregate / 16 submission (8 lowercase + 8 capitalized `Therapeutic`) vs 8 therapeutic sensitivity/response.

**Schemas changed:** 3 new schemas (`biodata.clinvar-clinical-impact/1`, `biodata.clinvar-impact-assertion-type/1`, `biodata.clinvar-impact-significance/1`) and 2 updated schemas (`biodata.assertion-detail/4`, `biodata.variant-assertion/5`), plus `schemas/ids.json`, `schemas/reviews.md`, `crates/biodata/schemas/`, and `bindings/typescript/`. Neither `biodata.assertion-detail/4` nor `biodata.variant-assertion/5` bumped because 0115 and 0113 already opened `/4` and `/5` above pinned `/3` and `/4` in `schemas/pins.json`. Two `new optional field` rows (`no`, source `0116`) were added to `schemas/reviews.md`.

**What a consumer has to change:** Replace reads and writes of `AssertionDetail.impact_assertion_type` and `AssertionDetail.impact_clinical_significance` with `AssertionDetail.clinical_impact: Option<ClinvarClinicalImpact>` (mapping XML significance via `ClinvarImpactSignificance::from_source_label`); import the 3 new schema/TypeScript types if needed; handle `ClinVarValueError::ClinicalImpactMismatch` in exhaustive matches.

**What ran and what didn't:** Before any production code, 3 wire-level "Fails first" tests failed red while the "Unchanged" test passed green. After implementation, all 3,149 live VCV pairs passed Rust construction, JSON round-trip, and schema validation with 0 refusals, `--no-default-features` and `--no-default-features --features serde` checked cleanly, and every target of `make gate` passed (`check-reconciliation.py --merged`: 861 items, 0 problems; `check-fixture-provenance.py`: 26 files; full-history `check-schema-majors.py`: 3 pins, 760 schemas; script `unittest`: 51 tests; `cargo fmt --check`; `cargo clippy --all-targets --all-features -- -D warnings`; `cargo test --workspace --all-features --locked`; `check-macro-callers.py`; `check-public-schemas`: 760 roots, 8,695 properties; `check-crate-alone`; `check-typescript`: 760 roots + `tsc --strict`; `cargo-shear`: 0 issues). Nothing was skipped.

**After the planner's review (December 30, 2026):** every word counted above is in the lists of the two `from_source_label` functions, and every pair is one of the seven, so none of the 3,149 is left in `Unknown` or refused. This follows from the counts; the release file wasn't read a second time.
