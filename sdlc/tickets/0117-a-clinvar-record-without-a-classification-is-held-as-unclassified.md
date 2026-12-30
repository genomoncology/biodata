# 0117 — A ClinVar record without a classification is held as unclassified

Status: OPEN.

Wave A.

## Problem

`ClinvarSummaryClassification.domain` (`crates/biodata/src/variant/statement/assertion.rs`) uses the closed `ClinvarClassificationCode` (`germline`, `somatic_clinical_impact`, `oncogenicity`) instead of `ClassificationType`, which `VariantAssertion.domain` already uses. So 242,776 `<NoClassification>` summaries such as `VCV004507303` (`<Description>evidence_only</Description>`) are refused, and so is any domain that ClinVar adds tomorrow.

## The rule

**A ClinVar record without a classification is held as unclassified, not refused.**

## Wanted

- Change `ClinvarSummaryClassification.domain` (`assertion.rs`) from `ClinvarClassificationCode` to `ClassificationType` (matching `VariantAssertion.domain`), accepting `"unclassified"` and keeping any future ClinVar `<Classifications>` element name in `ClassificationType::Unknown(SourceText)`. Update its field description and existing refusal tests (`tests/summary_and_protein.rs`, `tests/values_variant_assertion_contracts.rs`).
- Add `ClinvarClassificationCode::UNCLASSIFIED` (`"unclassified"`) in `coding/vocab.rs` for `FrameworkCode::ClinvarClassificationType`, updating `TryFrom<ClassificationType>` so `NoClassification` returns `Ok(UNCLASSIFIED)` and only `Unknown(_)` fails (leaving `Term.codings` empty for an unknown domain).

## Proof

- Fails first: `ClinvarSummaryClassification` reads `VCV004507303` (`{"domain":"unclassified","classification":"evidence_only"}`) and a future ClinVar domain (`{"domain":"SomaticPredispositionClassification","classification":"predisposing"}`) as `ClassificationType::Unknown(...)`; both round-trip unchanged.
- Fails first: `FrameworkCode::from_system_code("clinvar_classification_type", "unclassified")` and `ClinvarClassificationCode::try_from(ClassificationType::NoClassification)` return `Ok(UNCLASSIFIED)`.
- Refused as before: an empty `classification`.
- Unchanged: the summaries `germline`, `somatic_clinical_impact` and `oncogenicity`, and `VariantAssertion`.

## Type review

1. **Does BioData have it already?** Yes: `ClassificationType` (`clinvar_value.rs`) carries `"unclassified"` and `Unknown(SourceText)`. The summary moves to it, so one type says it in both places; `ClinvarClassificationCode` stays only on `FrameworkCode::ClinvarClassificationType`.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 and mCODE 4.0.0 have no place for ClinVar's kind of classification; they bind the significance itself to an extensible `CodeableConcept`. ClinVar defines `<NoClassification>` beside the three others in [`ClinVar_VCV.xsd`](https://ftp.ncbi.nlm.nih.gov/pub/clinvar/xsd_public/ClinVar_VCV.xsd) v2.6.
3. **Which real file or consumer needs it?** Two consumers indexing ClinVar; 242,776 `<NoClassification>` summaries in a consumer's index.
4. **Which fields are optional, and what does empty mean?** None changes: `domain` and `classification` stay required. A domain that ClinVar adds later keeps its name in `Unknown(SourceText)`.
5. **Who has to change when it changes?** Rust callers reading `ClinvarSummaryClassification.domain` get `ClassificationType` instead of `ClinvarClassificationCode`. `biodata.clinvar-summary-classification` and `biodata.clinvar-variation-title` stay at `/2`, opened by 0115 since the last joint move; `"unclassified"` on `biodata.clinvar-classification-code/1` raises no major number.

Type review: yes, by BioData's PM, December 30, 2026. The summary uses the type that the assertion already uses.
