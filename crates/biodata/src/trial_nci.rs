//! Trial values that NCI's registry publishes beyond the shared protocol records; no clinical
//! interpretation, and concept codes are never replaced by names.
use crate::{
    FiniteNumber, NcitId, Text, TrialArmKind, TrialEligibility, TrialOutcomeKind, WithUnit,
};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// A disease concept the registry attaches to a trial, with its coding markers.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialDisease {
        /// Disease or condition name as the registry lists it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// NCI Thesaurus concept that identifies the disease.
        pub ncit_id: NcitId,
        /// Registry coding marker for this concept, such as TRIAL or TREE, kept without
        /// interpretation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub inclusion: Option<Text>,
        /// Whether the registry marks this disease as the trial's lead disease.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub lead: Option<bool>,
        /// Registry categories of the concept, such as maintype, subtype or stage.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type", default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub kind: Box<[Text]>,
        /// Immediate parent concepts in the registry's disease hierarchy.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub parents: Box<[Text]>,
        /// Alternative disease names the registry lists.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub synonyms: Box<[Text]>,
    }
}

crate::serde_object::object_record! {
    /// A disease concept named by its code and name only; the full concept carries the markers.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialDiseaseRef {
        /// Disease or condition name as the registry lists it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// NCI Thesaurus concept that identifies the disease.
        pub ncit_id: NcitId,
    }
}

crate::serde_object::object_record! {
    /// A biomarker the registry lists in a trial's eligibility; it does not establish that any
    /// patient is eligible.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialBiomarker {
        /// NCI Thesaurus concept that identifies the biomarker.
        pub ncit_id: NcitId,
        /// Whether the registry lists the biomarker among inclusion or exclusion criteria,
        /// without a positivity inference.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub eligibility_criterion: Option<Box<str>>,
        /// Registry coding marker for this concept, such as TRIAL or TREE, kept without
        /// interpretation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub inclusion: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// An intervention concept attached to one trial arm, with its NCI Thesaurus identity.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialInterventionConcept {
        /// Intervention name as the registry lists it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Registry explanation of what the intervention involves.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Box<str>>,
        /// NCI Thesaurus concept that identifies the intervention.
        pub ncit_id: NcitId,
        /// Registry category of the intervention, such as Drug or Procedure/Surgery.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type", skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<Text>,
        /// Registry grouping of the concept, such as agent or agent category.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub category: Option<Text>,
        /// Registry coding marker for this concept, such as TRIAL or TREE, kept without
        /// interpretation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub inclusion: Option<Text>,
        /// Immediate parent concepts in the registry's intervention hierarchy.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub parents: Box<[Text]>,
        /// Alternative intervention names the registry lists.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub synonyms: Box<[Text]>,
    }
}

crate::serde_object::object_record! {
    /// One whole eligibility criterion; the registry supplies its inclusion marker.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialCriterion {
        /// Whole criterion wording, preserving every character.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// True for an inclusion criterion and false for an exclusion criterion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub inclusion: Option<bool>,
        /// Position the registry gives the criterion when it is displayed.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub display_order: Option<u32>,
    }
}

crate::serde_object::object_record! {
    /// Structured eligibility with the registry's numeric age limits; sentinel ages such as
    /// 999 Years stay as published.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialStructuredEligibility {
        /// Age bounds, sex and healthy volunteer rule in the shared trial fields.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub eligibility: TrialEligibility,
        /// Minimum age as a number with the registry's unit.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub minimum_age_number: Option<WithUnit<FiniteNumber>>,
        /// Maximum age as a number with the registry's unit.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub maximum_age_number: Option<WithUnit<FiniteNumber>>,
        /// Minimum age the registry converted to years.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub minimum_age_in_years: Option<WithUnit<FiniteNumber>>,
        /// Maximum age the registry converted to years.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub maximum_age_in_years: Option<WithUnit<FiniteNumber>>,
        /// Registry sex value that is not ALL, FEMALE or MALE, kept as published while sex stays
        /// empty.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub unlisted_sex: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// A registered outcome with the registry's own code for its collection, such as
    /// OTHER_PRE_SPECIFIED for an other outcome; a missing or new code never drops the outcome.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialCodedOutcome {
        /// Primary, secondary or other collection; empty when the registry code is missing or
        /// not one of those.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<TrialOutcomeKind>,
        /// Registry spelling of the collection code, kept whether or not it was read as a kind.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind_code: Option<Box<str>>,
        /// Name of the outcome or endpoint measured in the trial.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub measure: Option<Box<str>>,
        /// Registry explanation of how the outcome is measured, in its published plain text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Box<str>>,
        /// When the outcome is assessed, in the registry's original wording.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub time_frame: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// A registry arm with its published plain-text description; an arm type outside the listed
    /// kinds is kept as published.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialCodedArm {
        /// Exact arm label.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub label: Option<Box<str>>,
        /// Registry category of the arm, such as experimental or active comparator.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<TrialArmKind>,
        /// Registry arm type that is not one of the listed kinds, kept as published while kind
        /// stays empty.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub unlisted_kind: Option<Box<str>>,
        /// Registry description of the arm in its published plain text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// One trial site summarized by its published name, place and recruitment status; a listed
    /// site is not necessarily enrolling.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialSiteSummary {
        /// Organization name of the site as the registry lists it.
        pub name: Text,
        /// City in which the site is located.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub city: Option<Text>,
        /// State or province in which the site is located.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub state_or_province: Option<Text>,
        /// Recruitment status the registry reports for this site, without translation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub recruitment_status: Option<Text>,
    }
}

// NCI STRAP glossary, Study Design > Design > Phase, publishes this complete list.
// https://clinicaltrialsapi.cancer.gov/glossary
crate::wire_enum! {
    /// Trial phase in NCI Clinical Trials Search's own spelling.
    NciTrialPhase {
        /// Registry NA value: phase not applicable.
        NotApplicable => "NA",
        /// Registry phase 0 value.
        Phase0 => "0",
        /// Registry phase I value.
        Phase1 => "I",
        /// Registry combined phase I and II value.
        Phase1And2 => "I_II",
        /// Registry phase II value.
        Phase2 => "II",
        /// Registry combined phase II and III value.
        Phase2And3 => "II_III",
        /// Registry phase III value.
        Phase3 => "III",
        /// Registry phase IV value.
        Phase4 => "IV",
    }
}

// Publisher OpenAPI components.parameters.current_trial_status, checked 2026-10-29.
// https://clinicaltrialsapi.cancer.gov/api/v2/docs
crate::wire_enum! {
    /// Current trial status in NCI Clinical Trials Search's own spelling.
    NciTrialStatus {
        /// Registry Active value.
        Active => "Active",
        /// Registry Administratively Complete value.
        AdministrativelyComplete => "Administratively Complete",
        /// Registry Approved value.
        Approved => "Approved",
        /// Registry Closed to Accrual value.
        ClosedToAccrual => "Closed to Accrual",
        /// Registry Closed to Accrual and Intervention value.
        ClosedToAccrualAndIntervention => "Closed to Accrual and Intervention",
        /// Registry Complete value.
        Complete => "Complete",
        /// Registry INACTIVE value.
        Inactive => "INACTIVE",
        /// Registry Enrolling by Invitation value.
        EnrollingByInvitation => "Enrolling by Invitation",
        /// Registry Temporarily Closed to Accrual value.
        TemporarilyClosedToAccrual => "Temporarily Closed to Accrual",
        /// Registry Temporarily Closed to Accrual and Intervention value.
        TemporarilyClosedToAccrualAndIntervention => "Temporarily Closed to Accrual and Intervention",
        /// Registry Withdrawn value.
        Withdrawn => "Withdrawn",
    }
}
crate::source_text_value::publisher_text!(
    NciTrialText(Box<str>),
    "All or part of a text field NCI's trial registry publishes for a trial, such as its summary, \
     whitespace included."
);
