# 0116 — A somatic impact in ClinVar is one checked pair

Status: OPEN.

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
