//! ClinVar publisher vocabularies shared by aggregate and submission records.
use std::str::FromStr;

/// A text value or somatic clinical impact pair is invalid in ClinVar's publisher vocabularies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClinVarValueError {
    /// The text is not a review status.
    ReviewStatus,
    /// The text is not an allele origin.
    AlleleOrigin,
    /// A known somatic impact assertion type and significance do not belong together.
    ClinicalImpactMismatch,
}
impl ClinVarValueError {
    /// Stable refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::ReviewStatus => "clinvar.review_status.invalid",
            Self::AlleleOrigin => "clinvar.allele_origin.invalid",
            Self::ClinicalImpactMismatch => "clinvar.clinical_impact.mismatch",
        }
    }
}
impl std::fmt::Display for ClinVarValueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}
impl std::error::Error for ClinVarValueError {}

crate::native_enum! {
    /// The kind of classification reported by ClinVar, which ClinVar keeps in its own record element. A kind ClinVar adds later keeps the name of its element, such as `SomaticPredispositionClassification`.
    ClassificationType {
        /// Germline disease classification.
        Germline => "germline",
        /// Somatic clinical impact classification.
        Somatic => "somatic_clinical_impact",
        /// Oncogenicity classification.
        Oncogenicity => "oncogenicity",
        /// Publisher states that no classification was supplied.
        NoClassification => "unclassified",
    }
}

/// Publisher review status for an aggregate or submitted classification.
///
/// Source: https://www.ncbi.nlm.nih.gov/clinvar/docs/review_status/
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReviewStatus {
    /// A practice guideline supplies the classification.
    PracticeGuideline,
    /// An expert panel reviewed the classification.
    ExpertPanel,
    /// Multiple submitters supplied criteria and agree.
    CriteriaMultipleSubmittersNoConflicts,
    /// Multiple submitters supplied criteria but conflict.
    CriteriaConflictingClassifications,
    /// Multiple submitters supplied criteria; consensus is not evaluated.
    CriteriaMultipleSubmitters,
    /// One submitter supplied criteria.
    CriteriaSingleSubmitter,
    /// No assertion criteria were supplied.
    NoAssertionCriteria,
    /// No classification was supplied.
    NoClassification,
    /// No classification directly names this individual variant.
    NoClassificationForIndividualVariant,
    /// ClinVar flagged the submission.
    FlaggedSubmission,
    /// No unflagged record supplies a classification.
    NoClassificationsFromUnflaggedRecords,
}
impl ReviewStatus {
    pub(crate) const ALL: [Self; 11] = [
        Self::PracticeGuideline,
        Self::ExpertPanel,
        Self::CriteriaMultipleSubmittersNoConflicts,
        Self::CriteriaConflictingClassifications,
        Self::CriteriaMultipleSubmitters,
        Self::CriteriaSingleSubmitter,
        Self::NoAssertionCriteria,
        Self::NoClassification,
        Self::NoClassificationForIndividualVariant,
        Self::FlaggedSubmission,
        Self::NoClassificationsFromUnflaggedRecords,
    ];

    /// Snake-case code used in a shared Coding value.
    pub const fn code(self) -> &'static str {
        match self {
            Self::PracticeGuideline => "practice_guideline",
            Self::ExpertPanel => "expert_panel",
            Self::CriteriaMultipleSubmittersNoConflicts => {
                "criteria_provided_multiple_submitters_no_conflicts"
            }
            Self::CriteriaConflictingClassifications => {
                "criteria_provided_conflicting_classifications"
            }
            Self::CriteriaMultipleSubmitters => "criteria_provided_multiple_submitters",
            Self::CriteriaSingleSubmitter => "criteria_provided_single_submitter",
            Self::NoAssertionCriteria => "no_assertion_criteria_provided",
            Self::NoClassification => "no_classification_provided",
            Self::NoClassificationForIndividualVariant => {
                "no_classification_for_the_individual_variant"
            }
            Self::FlaggedSubmission => "flagged_submission",
            Self::NoClassificationsFromUnflaggedRecords => {
                "no_classifications_from_unflagged_records"
            }
        }
    }

    /// Exact publisher text.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PracticeGuideline => "practice guideline",
            Self::ExpertPanel => "reviewed by expert panel",
            Self::CriteriaMultipleSubmittersNoConflicts => {
                "criteria provided, multiple submitters, no conflicts"
            }
            Self::CriteriaConflictingClassifications => {
                "criteria provided, conflicting classifications"
            }
            Self::CriteriaMultipleSubmitters => "criteria provided, multiple submitters",
            Self::CriteriaSingleSubmitter => "criteria provided, single submitter",
            Self::NoAssertionCriteria => "no assertion criteria provided",
            Self::NoClassification => "no classification provided",
            Self::NoClassificationForIndividualVariant => {
                "no classification for the single variant"
            }
            Self::FlaggedSubmission => "flagged submission",
            Self::NoClassificationsFromUnflaggedRecords => {
                "no classifications from unflagged records"
            }
        }
    }
}
impl std::fmt::Display for ReviewStatus {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
impl FromStr for ReviewStatus {
    type Err = ClinVarValueError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text == "no classification for the individual variant" {
            return Ok(Self::NoClassificationForIndividualVariant);
        }
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == text)
            .ok_or(ClinVarValueError::ReviewStatus)
    }
}

/// The submitted allele origin term, without inferred germline grouping.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AlleleOrigin {
    /// Germline origin.
    Germline,
    /// Somatic origin.
    Somatic,
    /// De novo origin.
    DeNovo,
    /// Inherited origin.
    Inherited,
    /// Maternal origin.
    Maternal,
    /// Paternal origin.
    Paternal,
    /// Biparental origin.
    Biparental,
    /// Uniparental origin.
    Uniparental,
    /// The submitter did not provide an origin.
    NotProvided,
    /// Unknown origin.
    Unknown,
    /// An origin does not apply.
    NotApplicable,
    /// The origin was not reported.
    NotReported,
    /// Origin testing was inconclusive.
    TestedInconclusive,
    /// Variant was experimentally generated.
    ExperimentallyGenerated,
}
impl AlleleOrigin {
    pub(crate) const ALL: [Self; 14] = [
        Self::Germline,
        Self::Somatic,
        Self::DeNovo,
        Self::Inherited,
        Self::Maternal,
        Self::Paternal,
        Self::Biparental,
        Self::Uniparental,
        Self::NotProvided,
        Self::Unknown,
        Self::NotApplicable,
        Self::NotReported,
        Self::TestedInconclusive,
        Self::ExperimentallyGenerated,
    ];

    /// Snake-case code used in a shared Coding value.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Germline => "germline",
            Self::Somatic => "somatic",
            Self::DeNovo => "de_novo",
            Self::Inherited => "inherited",
            Self::Maternal => "maternal",
            Self::Paternal => "paternal",
            Self::Biparental => "biparental",
            Self::Uniparental => "uniparental",
            Self::NotProvided => "not_provided",
            Self::Unknown => "unknown",
            Self::NotApplicable => "not_applicable",
            Self::NotReported => "not_reported",
            Self::TestedInconclusive => "tested_inconclusive",
            Self::ExperimentallyGenerated => "experimentally_generated",
        }
    }

    /// Exact ClinVar origin term.
    /// Source: https://www.ncbi.nlm.nih.gov/clinvar/docs/properties/
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Germline => "germline",
            Self::Somatic => "somatic",
            Self::DeNovo => "de novo",
            Self::Inherited => "inherited",
            Self::Maternal => "maternal",
            Self::Paternal => "paternal",
            Self::Biparental => "biparental",
            Self::Uniparental => "uniparental",
            Self::NotProvided => "not provided",
            Self::Unknown => "unknown",
            Self::NotApplicable => "not applicable",
            Self::NotReported => "not-reported",
            Self::TestedInconclusive => "tested-inconclusive",
            Self::ExperimentallyGenerated => "experimentally generated",
        }
    }
}
impl std::fmt::Display for AlleleOrigin {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
impl FromStr for AlleleOrigin {
    type Err = ClinVarValueError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|origin| origin.as_str() == text)
            .ok_or(ClinVarValueError::AlleleOrigin)
    }
}

impl ReviewStatus {
    /// Parse an exact source wire code without interpreting the publisher label.
    pub fn from_code(value: &str) -> Result<Self, ClinVarValueError> {
        Self::ALL
            .into_iter()
            .find(|item| item.code() == value)
            .ok_or(ClinVarValueError::ReviewStatus)
    }
    /// Read an exact publisher label when known.
    pub fn from_source_label(value: &str) -> Option<Self> {
        value.parse().ok()
    }
}
#[cfg(feature = "serde")]
impl serde::Serialize for ReviewStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}
#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ReviewStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_code(&<String as serde::Deserialize>::deserialize(deserializer)?)
            .map_err(serde::de::Error::custom)
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for ReviewStatus {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ClinvarReviewStatusCode".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type":"string", "description":"Checked ClinVar review status codes.", "enum":Self::ALL.map(Self::code)})
    }
}

impl AlleleOrigin {
    /// Parse an exact source wire code without interpreting the publisher label.
    pub fn from_code(value: &str) -> Result<Self, ClinVarValueError> {
        Self::ALL
            .into_iter()
            .find(|item| item.code() == value)
            .ok_or(ClinVarValueError::AlleleOrigin)
    }
    /// Read an exact publisher label when known.
    pub fn from_source_label(value: &str) -> Option<Self> {
        value.parse().ok()
    }
}
#[cfg(feature = "serde")]
impl serde::Serialize for AlleleOrigin {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}
#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for AlleleOrigin {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_code(&<String as serde::Deserialize>::deserialize(deserializer)?)
            .map_err(serde::de::Error::custom)
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for AlleleOrigin {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ClinvarAlleleOriginCode".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type":"string", "description":"Checked ClinVar allele origin codes.", "enum":Self::ALL.map(Self::code)})
    }
}

crate::native_enum! {
    /// Kind of somatic clinical impact ClinVar states. A kind ClinVar adds later is kept as published.
    ClinvarImpactAssertionType {
        /// Effect of the variant on response to a therapy.
        Therapeutic => "therapeutic",
        /// Role of the variant in establishing or excluding a diagnosis.
        Diagnostic => "diagnostic",
        /// Association of the variant with patient outcome.
        Prognostic => "prognostic",
    }
}

crate::native_enum! {
    /// Somatic clinical significance paired with a ClinVar impact assertion type. A value ClinVar adds later is kept as published.
    ClinvarImpactSignificance {
        /// Variant predicts sensitivity or response to a therapy.
        SensitivityResponse => "sensitivity_response",
        /// Variant predicts resistance to a therapy.
        Resistance => "resistance",
        /// Variant predicts reduced sensitivity to a therapy.
        ReducedSensitivity => "reduced_sensitivity",
        /// Variant supports a diagnosis.
        SupportsDiagnosis => "supports_diagnosis",
        /// Variant excludes a diagnosis.
        ExcludesDiagnosis => "excludes_diagnosis",
        /// Variant is associated with a better outcome.
        BetterOutcome => "better_outcome",
        /// Variant is associated with a poor outcome.
        PoorOutcome => "poor_outcome",
    }
}

/// The value whose ClinVar label this is, whatever its ASCII capitals.
fn labelled<T: Clone>(label: &str, known: &[(&str, T)]) -> Option<T> {
    let found = known
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(label));
    found.map(|(_, value)| value.clone())
}

impl ClinvarImpactAssertionType {
    /// Map a ClinVar XML `ClinicalImpactAssertionType` label in any capitals, keeping any unlisted value unchanged.
    pub fn from_source_label(label: &str) -> Self {
        let known = [
            ("therapeutic", Self::Therapeutic),
            ("diagnostic", Self::Diagnostic),
            ("prognostic", Self::Prognostic),
        ];
        labelled(label, &known).unwrap_or_else(|| Self::Unknown(label.into()))
    }
}

impl ClinvarImpactSignificance {
    /// Map a ClinVar XML `ClinicalImpactClinicalSignificance` label in any capitals, keeping any unlisted value unchanged.
    pub fn from_source_label(label: &str) -> Self {
        let known = [
            ("sensitivity/response", Self::SensitivityResponse),
            ("resistance", Self::Resistance),
            ("reduced sensitivity", Self::ReducedSensitivity),
            ("supports diagnosis", Self::SupportsDiagnosis),
            ("excludes diagnosis", Self::ExcludesDiagnosis),
            ("better outcome", Self::BetterOutcome),
            ("poor outcome", Self::PoorOutcome),
        ];
        labelled(label, &known).unwrap_or_else(|| Self::Unknown(label.into()))
    }
}

/// A ClinVar somatic clinical impact pairing its assertion kind with the significance that belongs to it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schema",
    schemars(
        with = "ClinvarClinicalImpactFields",
        extend("not" = {"anyOf": [
            {"required": ["assertion_type", "significance"], "properties": {
                "assertion_type": {"const": "therapeutic", "description": "Therapeutic somatic clinical impact assertion type."},
                "significance": {"enum": ["supports_diagnosis", "excludes_diagnosis", "better_outcome", "poor_outcome"], "description": "Known non-therapeutic somatic clinical significance forbidden on therapeutic assertions."}
            }},
            {"required": ["assertion_type", "significance"], "properties": {
                "assertion_type": {"const": "diagnostic", "description": "Diagnostic somatic clinical impact assertion type."},
                "significance": {"enum": ["sensitivity_response", "resistance", "reduced_sensitivity", "better_outcome", "poor_outcome"], "description": "Known non-diagnostic somatic clinical significance forbidden on diagnostic assertions."}
            }},
            {"required": ["assertion_type", "significance"], "properties": {
                "assertion_type": {"const": "prognostic", "description": "Prognostic somatic clinical impact assertion type."},
                "significance": {"enum": ["sensitivity_response", "resistance", "reduced_sensitivity", "supports_diagnosis", "excludes_diagnosis"], "description": "Known non-prognostic somatic clinical significance forbidden on prognostic assertions."}
            }}
        ]})
    )
)]
pub struct ClinvarClinicalImpact(ClinvarClinicalImpactFields);

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct ClinvarClinicalImpactFields {
    /// Kind of somatic clinical impact ClinVar states, such as therapeutic, diagnostic or prognostic.
    assertion_type: ClinvarImpactAssertionType,
    /// Somatic clinical significance belonging to the assertion type, when ClinVar states one.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    significance: Option<ClinvarImpactSignificance>,
}

impl ClinvarClinicalImpact {
    /// Keep a somatic clinical impact pair, refusing it only when both words are known and do not belong together.
    pub fn new(
        assertion_type: ClinvarImpactAssertionType,
        significance: Option<ClinvarImpactSignificance>,
    ) -> Result<Self, ClinVarValueError> {
        let valid = match (&assertion_type, &significance) {
            (ClinvarImpactAssertionType::Therapeutic, Some(sig)) => matches!(
                sig,
                ClinvarImpactSignificance::SensitivityResponse
                    | ClinvarImpactSignificance::Resistance
                    | ClinvarImpactSignificance::ReducedSensitivity
                    | ClinvarImpactSignificance::Unknown(_)
            ),
            (ClinvarImpactAssertionType::Diagnostic, Some(sig)) => matches!(
                sig,
                ClinvarImpactSignificance::SupportsDiagnosis
                    | ClinvarImpactSignificance::ExcludesDiagnosis
                    | ClinvarImpactSignificance::Unknown(_)
            ),
            (ClinvarImpactAssertionType::Prognostic, Some(sig)) => matches!(
                sig,
                ClinvarImpactSignificance::BetterOutcome
                    | ClinvarImpactSignificance::PoorOutcome
                    | ClinvarImpactSignificance::Unknown(_)
            ),
            (ClinvarImpactAssertionType::Unknown(_), _) | (_, None) => true,
        };
        if !valid {
            return Err(ClinVarValueError::ClinicalImpactMismatch);
        }
        Ok(Self(ClinvarClinicalImpactFields {
            assertion_type,
            significance,
        }))
    }

    /// Kind of somatic clinical impact ClinVar states.
    pub fn assertion_type(&self) -> &ClinvarImpactAssertionType {
        &self.0.assertion_type
    }

    /// Somatic clinical significance paired with the assertion type, when stated.
    pub fn significance(&self) -> Option<&ClinvarImpactSignificance> {
        self.0.significance.as_ref()
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ClinvarClinicalImpactFields> for ClinvarClinicalImpact {
    type Error = ClinVarValueError;

    fn try_from(fields: ClinvarClinicalImpactFields) -> Result<Self, Self::Error> {
        Self::new(fields.assertion_type, fields.significance)
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(ClinvarClinicalImpact, ClinvarClinicalImpactFields);
