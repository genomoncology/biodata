use crate::{AlleleOrigin, ReviewStatus};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_enum! {
FrameworkCodeFields, "system", "code", "snake_case";
/// A code in one explicitly named source framework.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(tag = "system", content = "code"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum FrameworkCode {
    /// ClinVar publisher review status.
    #[cfg_attr(feature = "serde", serde(rename = "clinvar_review_status"))]
    ClinvarReviewStatus(ReviewStatus),
    /// ClinVar publisher allele origin.
    #[cfg_attr(feature = "serde", serde(rename = "clinvar_allele_origin"))]
    ClinvarAlleleOrigin(AlleleOrigin),
    /// OncoKB classification of the alteration's effect on cancer development.
    #[cfg_attr(feature = "serde", serde(rename = "oncokb_oncogenicity"))]
    OncokbOncogenicity(OncokbOncogenicityCode),
    /// OncoKB level for therapeutic sensitivity, resistance, diagnosis or prognosis.
    #[cfg_attr(feature = "serde", serde(rename = "oncokb_level"))]
    OncokbLevel(OncokbLevelCode),
    /// CIViC category describing the kind of study or inference backing the claim.
    #[cfg_attr(feature = "serde", serde(rename = "civic_evidence_level"))]
    CivicEvidenceLevel(CivicEvidenceLevelCode),
    /// 2015 ACMG/AMP classification of a variant's role in a Mendelian condition.
    #[cfg_attr(feature = "serde", serde(rename = "acmg_amp_2015"))]
    AcmgAmp2015(AcmgAmp2015Code),
    /// ClinGen category for a low-penetrance variant or a disease risk allele.
    #[cfg_attr(feature = "serde", serde(rename = "clingen_low_penetrance_2024"))]
    ClingenLowPenetrance2024(ClingenLowPenetrance2024Code),
    /// 2017 AMP/ASCO/CAP tier for a somatic variant's clinical significance.
    #[cfg_attr(feature = "serde", serde(rename = "amp_asco_cap_2017_tier"))]
    AmpAscoCap2017Tier(AmpAscoCap2017TierCode),
    /// 2017 AMP/ASCO/CAP evidence level underlying the somatic interpretation.
    #[cfg_attr(feature = "serde", serde(rename = "amp_asco_cap_2017_level"))]
    AmpAscoCap2017Level(AmpAscoCap2017LevelCode),
    /// ClinGen, CGC and VICC classification of whether a somatic variant promotes cancer.
    #[cfg_attr(feature = "serde", serde(rename = "clingen_cgc_vicc_2022"))]
    ClingenCgcVicc2022(ClingenCgcVicc2022Code),
    /// Kind of assessment submitted to ClinVar, such as germline pathogenicity.
    #[cfg_attr(feature = "serde", serde(rename = "clinvar_classification_type"))]
    ClinvarClassificationType(crate::ClinvarClassificationCode),
    /// Sequence Ontology consequence or edit.
    #[cfg_attr(feature = "serde", serde(rename = "so"))]
    So(crate::SoCode),
    /// HPO mode of inheritance.
    #[cfg_attr(feature = "serde", serde(rename = "hpo"))]
    Hpo(crate::HpoInheritanceCode),
    /// ClinGen assessment of the evidence linking a gene to a condition.
    #[cfg_attr(feature = "serde", serde(rename = "clingen_gene_validity_2017"))]
    ClingenGeneValidity2017(crate::ClingenGeneValidity2017Code),
    /// ClinGen evidence score for the effect of losing or gaining a gene copy.
    #[cfg_attr(feature = "serde", serde(rename = "clingen_dosage_score"))]
    ClingenDosageScore(crate::ClingenDosageScoreCode),
    /// GenCC assessment of the evidence linking a gene to a condition.
    #[cfg_attr(feature = "serde", serde(rename = "gencc_classification"))]
    GenccClassification(crate::GenccClassificationCode),
    /// UniProtKB protein sequence feature type.
    #[cfg_attr(feature = "serde", serde(rename = "uniprot_feature_type"))]
    UniprotFeatureType(crate::UniprotFeatureTypeCode),
    /// ClinVar-specific variant classification term outside the four guideline vocabularies.
    #[cfg_attr(feature = "serde", serde(rename = "clinvar_classification"))]
    ClinvarClassification(crate::ClinvarClassificationTermCode),
    /// CIViC variant origin describing somatic, germline, mixed or combined origin.
    #[cfg_attr(feature = "serde", serde(rename = "civic_variant_origin"))]
    CivicVariantOrigin(crate::CivicVariantOriginCode),
    /// 2015 ACMG/AMP evidence criterion, such as PM3, without any strength that was changed.
    #[cfg_attr(feature = "serde", serde(rename = "acmg_amp_2015_criterion"))]
    AcmgAmp2015Criterion(crate::AcmgAmp2015CriterionCode),
}
}

pub use crate::coding::{
    AcmgAmp2015Code, AmpAscoCap2017LevelCode, AmpAscoCap2017TierCode, CivicEvidenceLevelCode,
    ClingenCgcVicc2022Code, ClingenLowPenetrance2024Code, OncokbLevelCode, OncokbOncogenicityCode,
};
