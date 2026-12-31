# 0117 — A ClinVar record without a classification is held as unclassified

Status: COMPLETE.
Landed: 12684049a36594698911b5f71f3e1b3dbbf48d3d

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

## Where this stands

- Done (2026-12-30): changed `ClinvarSummaryClassification.domain` from `ClinvarClassificationCode` to `ClassificationType` with an updated field description in `assertion.rs`; added `ClinvarClassificationCode::UNCLASSIFIED` (`"unclassified"`) in `coding/vocab.rs` and updated `TryFrom<ClassificationType>` and `JsonSchema` so `NoClassification` returns `Ok(UNCLASSIFIED)` and only `Unknown(_)` fails; added two field-description review rows in `schemas/reviews.md`; regenerated the 30 affected schemas and TypeScript declarations; updated tests in `summary_and_protein.rs`, `values_variant_assertion_contracts.rs`, and `growable_records.rs`; merged `origin/main` and passed all parts of `make gate`.
- Not done / open: nothing remains open in BioData; two consumers still need to switch `ClinvarSummaryClassification.domain` callers from `ClinvarClassificationCode` to `ClassificationType` and handle `ClinvarClassificationCode::UNCLASSIFIED`.
- Assumed / got in the way: nothing blocked the build. Streaming the 6.1 GB weekly December 2026 XML release over the network exceeded the ten-minute command cap, so full-XML counts come from the archived May 2026 release (`2026-05-03`) alongside `variant_summary.txt.gz` (`2026-12-28`), `ClinVar_VCV.xsd` v2.6 (`2026-02-26`), and live E-utilities XML for `VCV004507303`.

## Report

**What to doubt first:** `ClinVar_VCV.xsd` v2.6 defines `<NoClassification><Description>` with `minOccurs="0"`, while `ClinvarSummaryClassification.classification` stays required non-empty `Text` (0 of 242,777 real May 2026 records omit it, so nothing fails today, but a future `<NoClassification>` without `<Description>` would be refused). `ClassificationType` accepts any string in JSON, including empty or whitespace strings, unlike closed `ClinvarClassificationCode`. `ClinvarClassificationCode` is a single-byte tuple struct with a private field, so adding `UNCLASSIFIED` keeps its size and breaks no exhaustive matches; `ClinvarSummaryClassification.domain` changing from `ClinvarClassificationCode` to `ClassificationType` is a Rust source-breaking change.

**Counts from the real files (NCBI ClinVar public domain, checked 2026-12-30):**
- `ClinVar_VCV.xsd` v2.6 (`2026-02-26`): `typeAggregateClassificationSet` lists the four `<Classifications>` children (`GermlineClassification`, `SomaticClinicalImpact`, `OncogenicityClassification`, `NoClassification`), where `typeSingleNoClassification` fixes `<ReviewStatus>` to `"no classification provided"` and marks `<Description>` optional `xs:string`.
- `ClinVarVCVRelease_2026-05.xml.gz` (`ReleaseDate="2026-05-03"`, 4,524,432 VCVs): 4,284,484 `GermlineClassification`, 3,055 `SomaticClinicalImpact`, 3,704 `OncogenicityClassification`, 242,777 `NoClassification`, and 0 other `<Classifications>` child elements (discrepancy: 242,777 vs 242,776 in the ticket, a difference of 1). Every one of the 242,777 `<NoClassification>` summaries carries `<Description>evidence_only</Description>` and `<ReviewStatus>no classification provided</ReviewStatus>`; 0 of 4,534,020 `<Classifications>` entries have a missing or empty `<Description>`. Outside `<Classifications>`, 910,896 RCV/SCV `<NoClassification>` elements appear. `VCV004507303` matches (`evidence_only`, `no classification provided`) in both the May release and live NCBI E-utilities XML.
- `variant_summary.txt.gz` (`2026-12-28`, 9,372,437 rows, 4,720,806 distinct VariationIDs): 242,094 distinct VariationIDs carry `-` across germline, somatic clinical impact, and oncogenicity columns (including `VCV004507303`).

**Schemas changed:** 30 schemas changed (with their copies in `crates/biodata/schemas/` and `bindings/typescript/`), plus two `description` rows (`no`, source `0117`) in `schemas/reviews.md`. No major number changed: `biodata.clinvar-summary-classification/2` and `biodata.clinvar-variation-title/2` already sit at `/2` (opened by 0115 above pinned `/1`), and `biodata.clinvar-classification-code/1` plus 27 schemas embedding `ClinvarClassificationCode` via `FrameworkCode`/`Term` only added `"unclassified"` to the enum, which never causes an older reader to misread existing records.

**What a consumer has to change:** Update Rust callers reading or constructing `ClinvarSummaryClassification.domain` from `ClinvarClassificationCode` to `ClassificationType`, and stop refusing or dropping `<NoClassification>` summaries. Callers mapping `ClassificationType` to `FrameworkCode::ClinvarClassificationType` via `ClinvarClassificationCode::try_from` now receive `Ok(ClinvarClassificationCode::UNCLASSIFIED)` for `NoClassification` and leave `Term.codings` empty only for `Unknown(_)`. No schema IDs change.

**What ran and what didn't:** Before production code, all 3 "Fails first" tests failed red (`unclassified_summary_reads_vcv004507303_and_round_trips`, `future_clinvar_domain_summary_round_trips`, `unclassified_clinvar_classification_code_is_accepted_and_unknown_is_refused`) while the unchanged and empty-classification tests passed green. After the change and merging `origin/main`, every part of `make gate` passed: `check-reconciliation.py --merged` (861 items, 0 problems), `check-fixture-provenance.py` (26 files), `check-schema-majors.py` with full Git history (3 pins, 760 schemas), script `unittest` (51 tests), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked` (all tests and 7 doctests), `check-macro-callers.py` (basic, serde, schema), `check-public-schemas` (760 roots, 8,695 properties), `check-crate-alone` (1,148 files packaged and verified), `check-typescript` (760 roots + `tsc --strict`), and `check-dependencies` (`cargo-shear`: 0 issues). Only the full weekly `ClinVarVCVRelease_2026-1228.xml.gz` XML stream did not finish under the ten-minute command limit; `ClinVarVCVRelease_2026-05.xml.gz` and `variant_summary.txt.gz` (`2026-12-28`) ran in full.
