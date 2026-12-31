# 0120 — Evidence criteria carry a typed rule and the strength that was changed

Status: OPEN.

## Problem

`Statement.criteria`, `Statement.criteria_not_met` (`crates/biodata/src/variant/statement/mod.rs`), `AssertionDetail.met_criteria` and `unmet_criteria` (`assertion_detail.rs`) hold plain `Box<[Text]>`. ClinGen's Evidence Repository writes modified ACMG/AMP 2015 rules as combined strings such as `PM3_Strong`, `PM3_Very Strong` and `BS2_Stand Alone` (68 spellings in the first 5,904 live rows, e.g. `CA199322` with `BS2_Stand Alone, BS1`), which consumers currently pass as unparsed text—and one consumer's whitespace split even produced truncated strings like `PM3_Very` and `BS2_Stand`.

## Wanted

- Add `AcmgAmp2015CriterionCode` (`coding/vocab.rs`) and `FrameworkCode::AcmgAmp2015Criterion` (`system: "acmg_amp_2015_criterion"`) with all 28 ACMG/AMP 2015 codes (`PVS1`, `PS1`–`PS4`, `PM1`–`PM6`, `PP1`–`PP5`, `BA1`, `BS1`–`BS4`, `BP1`–`BP7`).
- Add `native_enum!` `EvidenceStrength`: `StandAlone => "stand_alone"`, `VeryStrong => "very_strong"`, `Strong => "strong"`, `Moderate => "moderate"`, `Supporting => "supporting"`, plus `Unknown(SourceText)` so any modified strength word a publisher adds tomorrow is kept verbatim rather than refused or dropped as unmodified.
- Add checked `AppliedCriterion` (private fields behind `new(rule: Term, strength: Option<EvidenceStrength>)` and `TryFrom` on JSON) holding `rule: Term` and optional `strength: Option<EvidenceStrength>` (omitted when the publisher gives bare `PM3` with no modified strength—never filled in from the standard). Refuse contradictory pairs **only when both sides are known**: an `acmg_amp_2015_criterion` pathogenic code (`PVS*`/`PS*`/`PM*`/`PP*`) with `StandAlone`, or a benign code (`BA*`/`BS*`/`BP*`) with `VeryStrong`.
- Provide `AppliedCriterion::parse_clingen(&str)` reading ClinGen's `CODE` and `CODE_Strength` forms (including two-word `Very Strong` and `Stand Alone`), keeping any unrecognized non-empty suffix after `_` in `EvidenceStrength::Unknown(raw)` (so a future strength word is kept and truncated `"PM3_Very"` is never guessed as `VeryStrong`) while refusing empty parts (`""`, `"PM3_"`, `"_Strong"`) and known-contradictory pairs.
- Change `Statement.criteria`, `Statement.criteria_not_met`, `AssertionDetail.met_criteria` and `AssertionDetail.unmet_criteria` from `Box<[Text]>` to `Box<[AppliedCriterion]>`. Non-ACMG rules (such as CIViC oncogenicity `OS2` / `SBVS1_Strong`) remain representable via `Term.label` + `strength`.

## Proof

- Fails first: `AppliedCriterion::parse_clingen` parses all 68 spellings seen in ClinGen's live ERepo TSV, including `"PM3"` (`strength: None`), `"PM3_Strong"`, `"PM3_Very Strong"`, and `"BS2_Stand Alone"` (`CA199322`), and round-trips through JSON.
- Fails first: a future criterion rule (`"ACMG4_X1"`) stays in `rule.label` with empty `codings`, and a future or unrecognized strength (`"PM3_PointBased"`, `"PM3_Very"`) stays in `strength: Some(EvidenceStrength::Unknown(...))` (`is_unknown() == true`) rather than being guessed, refused or dropped to `None`.
- Fails first: Rust and JSON refuse empty parts (`"PM3_"`), `PM3` + `StandAlone`, and `BS2` + `VeryStrong` with stable refusal codes.
- Unchanged: `Statement` and `AssertionDetail` records with empty criteria lists serialize identically, and `AssertionAssessment` (`assertion_detail.rs`) keeps raw SEPIO document fields untouched.

## Type review

1. **Does BioData have it already?** No. `Statement` and `AssertionDetail` store criteria as plain `Box<[Text]>`. `AssertionAssessment` (`assertion_detail.rs`) stores raw SEPIO document strings and IRIs rather than shared typed criteria. `sdlc/plan.md` deferred ACMG criteria with strength until a consumer needed them.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 ([Diagnostic Implication](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-diagnostic-implication.html)) and mCODE 4.0.0 have no structured ACMG criterion-plus-strength profile. GA4GH VA-Spec 1.1.0 ([EvidenceLine](https://va-spec.ga4gh.org/en/1.1.0/core-information-model/entities/information-entities/evidence-line.html)) models each criterion assessment with its rule and `strengthOfEvidenceProvided` (`stand-alone`, `very-strong`, `strong`, `moderate`, `supporting`), which we mirror in `AppliedCriterion` while keeping BioData's flat `Statement` shape. ACMG/AMP 2015 ([Richards et al.](https://pubmed.ncbi.nlm.nih.gov/25741868/)) defines the 28 codes and 5 strength levels.
3. **Which real file or consumer needs it?** Two consumers reading ClinGen's Evidence Repository ([`erepo.tabbed.txt`](https://erepo.clinicalgenome.org/evrepo/api/classifications/all?format=tabbed), CC0, checked 2026-12-30). Across the first 5,904 rows, 68 distinct spellings appear across met and unmet columns—top values `PP3` (3,556), `PM2_Supporting` (2,671), `BP4` (2,604), `BA1` (2,531), `PP4_Moderate` (963), `PM3_Very Strong` (114), `PS2_Very Strong` (57), `BS2_Stand Alone` (1), `BS1_Stand Alone` (1)—and zero truncated `*_Very` or `*_Stand` spellings exist in ClinGen's file.
4. **Which fields are optional, and what does empty mean?** `AppliedCriterion.strength` is optional: `None` means the publisher stated no modified strength (never filled in by standard, and never used for an unknown strength word). A criterion code a publisher adds tomorrow stays verbatim in `rule.label` with empty `codings`, and a new modified strength word stays verbatim in `EvidenceStrength::Unknown(SourceText)`, never vanishing as unmodified.
5. **Who has to change when it changes?** Changing `Box<[Text]>` to `Box<[AppliedCriterion]>` bumps `biodata.statement/9` to `/10` and `biodata.curated-implication/3` to `/4`; `biodata.assertion-detail/4`, `biodata.variant-assertion/5` and `biodata.civic-statement/5` have already risen since the last joint move and don't rise again (each at most once above `schemas/pins.json`); publishes `biodata.applied-criterion/1`, `biodata.evidence-strength/1` and `biodata.acmg-amp2015-criterion-code/1`. Consumers writing criteria on `Statement` or `AssertionDetail` construct `AppliedCriterion`.

Type review: yes, by BioData's PM, December 30, 2026. The rule and its changed strength stand apart, an unknown strength is kept and never guessed, and only pairs known to contradict are refused.
