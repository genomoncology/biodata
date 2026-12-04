//! Closed code vocabularies used by shared codings.
use crate::{AlleleOrigin, ClassificationType, ReviewStatus};

macro_rules! codes {
    (frozen $name:ident, $doc:literal { $($(#[$variant_doc:meta])* $variant:ident => $code:literal),+ $(,)? }) => {
        codes!(@define [Hash] $name, $doc { $($(#[$variant_doc])* $variant => $code),+ });
        impl $name {
            /// Canonical wire spelling from the closed vocabulary.
            pub const fn as_str(self) -> &'static str { self.code() }
        }
        impl std::str::FromStr for $name {
            type Err = crate::Error;
            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::from_code(value).ok_or(crate::Error::WireEnumUnknown)
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.as_str()) }
        }
    };

    ($name:ident, $doc:literal { $($(#[$variant_doc:meta])* $variant:ident => $code:literal),+ $(,)? }) => {
        codes!(@define [] $name, $doc { $($(#[$variant_doc])* $variant => $code),+ });
    };
    (@define [$($extra:path),*] $name:ident, $doc:literal { $($(#[$variant_doc:meta])* $variant:ident => $code:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq $(, $extra)*)]
        #[doc = $doc]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum $name {
            $($(#[$variant_doc])*
              #[cfg_attr(feature = "serde", serde(rename = $code))]
              $variant),+
        }

        impl $name {
            /// Published code text.
            pub const fn code(self) -> &'static str {
                match self { $(Self::$variant => $code),+ }
            }

            pub(super) fn from_code(code: &str) -> Option<Self> {
                [$(Self::$variant),+].into_iter().find(|value| value.code() == code)
            }
        }
    };
}

codes!(frozen AcmgAmp2015Code, "Variant classification code from the 2015 ACMG/AMP guidelines." {
    /// Pathogenic.
    Pathogenic => "pathogenic",
    /// Likely pathogenic.
    LikelyPathogenic => "likely_pathogenic",
    /// Classification of uncertain significance.
    UncertainSignificance => "uncertain_significance",
    /// Likely benign.
    LikelyBenign => "likely_benign",
    /// Benign.
    Benign => "benign",
});
codes!(frozen ClingenLowPenetrance2024Code, "Variant classification code from the 2024 ClinGen guidance on low penetrance and risk alleles." {
    /// Pathogenic, low penetrance.
    PathogenicLowPenetrance => "pathogenic_low_penetrance",
    /// Likely pathogenic, low penetrance.
    LikelyPathogenicLowPenetrance => "likely_pathogenic_low_penetrance",
    /// Established risk allele.
    EstablishedRiskAllele => "established_risk_allele",
    /// Likely risk allele.
    LikelyRiskAllele => "likely_risk_allele",
    /// Uncertain risk allele.
    UncertainRiskAllele => "uncertain_risk_allele",
});
codes!(frozen AmpAscoCap2017TierCode, "Tier code from the 2017 AMP/ASCO/CAP guidelines." {
    /// Tier I.
    TierI => "tier_i",
    /// Tier II.
    TierIi => "tier_ii",
    /// Tier III.
    TierIii => "tier_iii",
    /// Tier IV.
    TierIv => "tier_iv",
});
codes!(frozen AmpAscoCap2017LevelCode, "Evidence level code from the 2017 AMP/ASCO/CAP guidelines." {
    /// Evidence level A.
    LevelA => "level_a",
    /// Evidence level B.
    LevelB => "level_b",
    /// Evidence level C.
    LevelC => "level_c",
    /// Evidence level D.
    LevelD => "level_d",
});
codes!(frozen ClingenCgcVicc2022Code, "Somatic variant classification code from the 2022 ClinGen/CGC/VICC guidelines." {
    /// Oncogenic.
    Oncogenic => "oncogenic",
    /// Likely oncogenic.
    LikelyOncogenic => "likely_oncogenic",
    /// Classification of uncertain significance.
    UncertainSignificance => "uncertain_significance",
    /// Likely benign.
    LikelyBenign => "likely_benign",
    /// Benign.
    Benign => "benign",
});
codes!(frozen CivicEvidenceLevelCode, "Evidence level code used by CIViC." {
    /// CIViC evidence level A.
    A => "a",
    /// CIViC evidence level B.
    B => "b",
    /// CIViC evidence level C.
    C => "c",
    /// CIViC evidence level D.
    D => "d",
    /// CIViC evidence level E.
    E => "e",
});
codes!(frozen OncokbLevelCode, "Evidence level code used by OncoKB." {
    /// OncoKB evidence level 1.
    Level1 => "level_1",
    /// OncoKB evidence level 2.
    Level2 => "level_2",
    /// OncoKB evidence level 3A.
    Level3a => "level_3a",
    /// OncoKB evidence level 3B.
    Level3b => "level_3b",
    /// OncoKB evidence level 4.
    Level4 => "level_4",
    /// OncoKB evidence level R1.
    LevelR1 => "level_r1",
    /// OncoKB evidence level R2.
    LevelR2 => "level_r2",
    /// OncoKB evidence level DX1.
    LevelDx1 => "level_dx1",
    /// OncoKB evidence level DX2.
    LevelDx2 => "level_dx2",
    /// OncoKB evidence level DX3.
    LevelDx3 => "level_dx3",
    /// OncoKB evidence level PX1.
    LevelPx1 => "level_px1",
    /// OncoKB evidence level PX2.
    LevelPx2 => "level_px2",
    /// OncoKB evidence level PX3.
    LevelPx3 => "level_px3",
});
codes!(frozen OncokbOncogenicityCode, "Oncogenicity code used by OncoKB." {
    /// Oncogenic.
    Oncogenic => "oncogenic",
    /// Likely oncogenic.
    LikelyOncogenic => "likely_oncogenic",
    /// Likely neutral.
    LikelyNeutral => "likely_neutral",
    /// Inconclusive.
    Inconclusive => "inconclusive",
    /// Resistance.
    Resistance => "resistance",
    /// Unknown.
    Unknown => "unknown",
});
/// A ClinVar classification type that carries an actual classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClinvarClassificationCode(ClassificationType);

impl ClinvarClassificationCode {
    /// Germline disease classification.
    pub const GERMLINE: Self = Self(ClassificationType::Germline);
    /// Somatic clinical impact classification.
    pub const SOMATIC_CLINICAL_IMPACT: Self = Self(ClassificationType::Somatic);
    /// Oncogenicity classification.
    pub const ONCOGENICITY: Self = Self(ClassificationType::Oncogenicity);

    /// Published code text.
    pub const fn code(self) -> &'static str {
        match self.0 {
            ClassificationType::Germline => "germline",
            ClassificationType::Somatic => "somatic_clinical_impact",
            ClassificationType::Oncogenicity => "oncogenicity",
            ClassificationType::NoClassification => unreachable!(),
        }
    }

    pub(super) fn from_code(code: &str) -> Option<Self> {
        match code {
            "germline" => Some(Self::GERMLINE),
            "somatic_clinical_impact" => Some(Self::SOMATIC_CLINICAL_IMPACT),
            "oncogenicity" => Some(Self::ONCOGENICITY),
            _ => None,
        }
    }

    /// Existing ClinVar classification type.
    pub const fn classification_type(self) -> ClassificationType {
        self.0
    }
}
codes!(HpoInheritanceCode, "Mode of inheritance identified by a Human Phenotype Ontology accession." {
    /// Autosomal dominant inheritance.
    AutosomalDominant => "HP:0000006",
    /// Autosomal recessive inheritance.
    AutosomalRecessive => "HP:0000007",
    /// X-linked inheritance.
    XLinked => "HP:0001417",
    /// Mitochondrial inheritance.
    Mitochondrial => "HP:0001427",
    /// Semidominant inheritance.
    Semidominant => "HP:0032113",
});
codes!(ClingenGeneValidity2017Code, "Gene-disease validity classification code used by ClinGen." {
    /// Definitive.
    Definitive => "definitive",
    /// Strong.
    Strong => "strong",
    /// Moderate.
    Moderate => "moderate",
    /// Limited.
    Limited => "limited",
    /// Disputed.
    Disputed => "disputed",
    /// Refuted.
    Refuted => "refuted",
    /// No known disease relationship.
    NoKnownDiseaseRelationship => "no_known_disease_relationship",
});
codes!(ClingenDosageScoreCode, "Dosage sensitivity score code used by ClinGen." {
    /// Dosage sensitivity score 0.
    Zero => "0",
    /// Dosage sensitivity score 1.
    One => "1",
    /// Dosage sensitivity score 2.
    Two => "2",
    /// Dosage sensitivity score 3.
    Three => "3",
    /// Dosage sensitivity score 30.
    Thirty => "30",
    /// Dosage sensitivity score 40.
    Forty => "40",
});

pub(super) fn review_code(value: ReviewStatus) -> &'static str {
    value.code()
}

pub(super) fn review_from_code(code: &str) -> Option<ReviewStatus> {
    ReviewStatus::ALL
        .into_iter()
        .find(|value| value.code() == code)
}

pub(super) fn origin_code(value: AlleleOrigin) -> &'static str {
    value.code()
}

pub(super) fn origin_from_code(code: &str) -> Option<AlleleOrigin> {
    AlleleOrigin::ALL
        .into_iter()
        .find(|value| value.code() == code)
}

impl TryFrom<ClassificationType> for ClinvarClassificationCode {
    type Error = super::CodingError;

    fn try_from(value: ClassificationType) -> Result<Self, Self::Error> {
        match value {
            ClassificationType::Germline => Ok(Self::GERMLINE),
            ClassificationType::Somatic => Ok(Self::SOMATIC_CLINICAL_IMPACT),
            ClassificationType::Oncogenicity => Ok(Self::ONCOGENICITY),
            ClassificationType::NoClassification => Err(super::CodingError),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ClinvarClassificationCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}
#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ClinvarClassificationCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_code(&<String as serde::Deserialize>::deserialize(deserializer)?)
            .ok_or_else(|| serde::de::Error::custom(super::CodingError))
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for ClinvarClassificationCode {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ClinvarClassificationCode".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type":"string","enum":["germline","somatic_clinical_impact","oncogenicity"]})
    }
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for HpoInheritanceCode {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "HpoInheritanceCode".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type":"string", "enum":["HP:0000006", "HP:0000007", "HP:0001417", "HP:0001427", "HP:0032113"]})
    }
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for ClingenGeneValidity2017Code {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ClingenGeneValidity2017Code".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type":"string", "enum":["definitive", "strong", "moderate", "limited", "disputed", "refuted", "no_known_disease_relationship"]})
    }
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for ClingenDosageScoreCode {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ClingenDosageScoreCode".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type":"string", "enum":["0", "1", "2", "3", "30", "40"]})
    }
}
