# 0118 — Each of ClinVar's own classification words has a code

Status: OPEN.

Wave A. Behind the ticket on records without a classification; it uses the same files.

## Problem

`FrameworkCode` (`crates/biodata/src/variant/statement/coding.rs`) covers ACMG/AMP 2015, ClinGen 2024 low penetrance, AMP/ASCO/CAP 2017 and ClinGen/CGC/VICC 2022, but has no code for the 19 classifications that ClinVar itself uses outside of them, such as `Conflicting classifications of pathogenicity` (40,801 in the first 234,830 rows of `variant_summary.txt.gz`), `drug response`, `VUS-high` and `Conflicting classifications of oncogenicity` (`VCV003897758`). A consumer has to compare text to find them.

## The rule

**Every single classification word that ClinVar uses has a code.**

## Wanted

- Add `ClinvarClassificationTermCode` (`coding/vocab.rs`) and `FrameworkCode::ClinvarClassification(ClinvarClassificationTermCode)` (`system: "clinvar_classification"`) holding exactly the 19 ClinVar-specific single terms absent from the four guideline vocabularies:
  - Current submission terms: `vus_high`, `vus_mid`, `vus_low`, `affects`, `association`, `confers_sensitivity`, `drug_response`, `protective`, `other`, `not_provided`.
  - Legacy submission terms still live in ClinVar: `risk_factor`, `association_not_found`, `conflicting_data_from_submitters`, `no_known_pathogenicity`.
  - Aggregate and no-classification terms: `conflicting_classifications_of_pathogenicity`, `conflicting_classifications_of_oncogenicity`, `no_classifications_from_unflagged_records`, `no_classification_for_the_single_variant`, `evidence_only`.
- Provide `ClinvarClassificationTermCode::from_source_label(&str)`, which reads ClinVar's documented words without regard to ASCII capitals, as `ClinvarImpactAssertionType` does since 0116 (`Affects` and `affects`, `Association` and `association` both occur). Duplicate no ACMG/ClinGen/AMP/VICC code, and keep compound aggregate labels (`"Pathogenic/Likely pathogenic"`, `"Pathogenic; drug response"`) whole in `Term.label`.

## Proof

- Fails first: all 19 codes parse through `FrameworkCode::from_system_code("clinvar_classification", code)` and `from_source_label`, among them `VCV003897758` (`"Conflicting classifications of oncogenicity"`), `VCV005051572` (`"no classification for the single variant"`) and `VCV004507303` (`"evidence_only"`).
- Refused by `from_source_label`: a guideline's words (`"Pathogenic"`, `"Oncogenic"`, `"Tier I - Strong"`) and compound labels (`"Pathogenic/Likely pathogenic"`).
- Counted: every classification in today's `variant_summary.txt.gz` and `submission_summary.txt.gz` is a guideline's word, one of the 19 or a compound label; anything left over stands in the report with its number of rows.
- Unchanged: the other `FrameworkCode` systems, and `Statement` and `Term` in JSON.

## Type review

1. **Does BioData have it already?** No. The four guideline lists in `coding/vocab.rs` leave out ClinVar's own submission words, its three steps of uncertain significance, its older words and its conflicts.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 ([Diagnostic Implication](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-diagnostic-implication.html)) binds clinical significance to an extensible `CodeableConcept` (`coding` + `text`), matching `Term`; mCODE 4.0.0 ([Genomic Variant](https://hl7.org/fhir/us/mcode/StructureDefinition-mcode-genomic-variant.html)) inherits it. GA4GH VA-Spec 1.1.0 ([Statement](https://va-spec.ga4gh.org/en/1.1.0/core-information-model/entities/information-entities/statement.html)) uses `MappableConcept` (`name` + `mappings`). ClinVar defines `<NoClassification>` in [`ClinVar_VCV.xsd`](https://ftp.ncbi.nlm.nih.gov/pub/clinvar/xsd_public/ClinVar_VCV.xsd) v2.6 (2026-02-26) and the 19 terms in [`submission_api_schema.json`](https://github.com/ncbi/clinvar/blob/master/submission_api_schema/submission_api_schema.json) (`germlineClassificationDescription`) and [`ClassificationOnClinVar.md`](https://github.com/ncbi/clinvar/blob/master/somatic_classifications/ClassificationOnClinVar.md).
3. **Which real file or consumer needs it?** Two consumers indexing ClinVar. In the first 234,830 rows of [`variant_summary.txt.gz`](https://ftp.ncbi.nlm.nih.gov/pub/clinvar/tab_delimited/variant_summary.txt.gz) (2026-12-28): `Conflicting classifications of pathogenicity` (40,801), `not provided` (11,303), `other` (2,946), `risk factor` (416), `no classification for the single variant` (327; 1,396 rows in the whole file, 721 records), `drug response` (272), `conflicting data from submitters` (265), `association` (192), `no classifications from unflagged records` (156), `Affects` (155), `protective` (53). First 102,727 rows of [`submission_summary.txt.gz`](https://ftp.ncbi.nlm.nih.gov/pub/clinvar/tab_delimited/submission_summary.txt.gz) (2026-12-27): `VUS-high` (2), `VUS-mid` (1), `confers sensitivity` (2). Live ClinVar (2026-12-30): `Conflicting classifications of oncogenicity` (3, `VCV003897758`), `evidence_only` (`VCV004507303`); consumer full index also observes `VUS-low` (5), `association not found` (8), `no known pathogenicity` (1).
4. **Which fields are optional, and what does empty mean?** None changes. `Term.codings` stays empty for a compound label and for a word that ClinVar adds later: empty means "no code", never "not stated", because `Term.label` holds the word.
5. **Who has to change when it changes?** Nobody must; two consumers can drop their text comparison. A new branch on `biodata.framework-code` raises no major number. New: `biodata.clinvar-classification-term-code/1`.

Type review: yes, by BioData's PM, December 30, 2026. No word is taken from a guideline's list twice, combined labels stay whole, and a word that ClinVar adds later keeps its text.
