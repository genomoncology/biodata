//! Source-preserving registry protocol records; no clinical interpretation.
use crate::{
    Markdown, PublisherDate, SourceIdentifier, SourceIdentifierNamespace, Text, TrialEnrollment,
    TrialSex,
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    custom
    /// A trial cross-reference with its publisher-assigned identifier and issuing authority.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct TrialIdentifier {
        /// Name of the issuing authority as supplied, or unknown if the authority was unstated.
        pub namespace: SourceIdentifierNamespace,
        /// Identifier assigned by that authority, with the original scalar type preserved.
        pub id: Text,
        /// Type reported by the publisher, when provided.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub id_type: Option<Text>,
    }
}
impl TrialIdentifier {
    /// Store a namespaced identifier from the publisher.
    pub fn new(identifier: SourceIdentifier<Text>) -> Self {
        Self {
            namespace: identifier.namespace,
            id: identifier.id,
            id_type: None,
        }
    }
}

crate::serde_object::object_record! {
    /// The protocol values a registry search row shows beside the trial's identity: titles,
    /// status, phases, sponsor and key dates. `TrialProtocol` holds these with its identity and
    /// the rest of the protocol.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialProtocolSummary {
        /// Source brief title, absent when missing or rejected.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub title: Option<Box<str>>,
        /// Short name or acronym the registry lists for the study.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub acronym: Option<Box<str>>,
        /// Official protocol title the registry lists.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub official_title: Option<Box<str>>,
        /// Exact overall status spelling reported by the registry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub status: Option<Box<str>>,
        /// The registry's own reason the study stopped early, absent when it gives none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub why_stopped: Option<Box<str>>,
        /// Exact phase spellings reported by the registry.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub phases: Box<[Box<str>]>,
        /// Primary purpose of the study as the registry spells it, such as TREATMENT.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub primary_purpose: Option<Box<str>>,
        /// Lead sponsor as registered.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub sponsor: Option<Box<str>>,
        /// Source start date, when present.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub start: Option<TrialDate>,
        /// Source primary completion date, when present.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub primary_completion: Option<TrialDate>,
        /// Last posted registry update, absent when missing or rejected.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub updated: Option<PublisherDate>,
        /// Whether the registry says results have been posted, absent when the record carries
        /// no flag.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub has_results: Option<bool>,
        /// Canonical publisher record URL, when available.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// Protocol as reported by one trial registry.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialProtocol {
        /// Primary identifier in the publisher's registry.
        pub id: SourceIdentifier<Text>,
        /// Titles, status, phases, sponsor and key dates.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub summary: TrialProtocolSummary,
        /// Additional identifiers in source order. An empty list records that the source
        /// gave none. An absent field means the identifiers were omitted or unavailable.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub secondary_ids: Option<Box<[TrialIdentifier]>>,
        /// Exact study type spelling reported by the registry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub study_type: Option<Box<str>>,
        /// Registered enrollment, absent when the record carries no usable count.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub enrollment: Option<TrialEnrollment>,
        /// All registered condition names.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub conditions: Box<[Box<str>]>,
        /// All registered intervention names.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub interventions: Box<[Box<str>]>,
        /// Source completion date, when present.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub completion: Option<TrialDate>,
        /// Qualifier attached to the posted update date when the registry supplies one.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub updated_kind: Option<TrialDateKind>,
        /// Update-date qualifier that is neither actual nor estimated, kept as published while
        /// updated_kind stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub updated_unlisted_kind: Option<Box<str>>,
        /// Date results were first posted publicly, distinct from submission and update dates.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub results_first_posted: Option<PublisherDate>,
        /// Whole brief summary, preserving whitespace.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub brief_summary: Option<Markdown>,
    }
}
/// Source age limit; absence is explicit and never a fabricated number.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "state", rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum TrialAgeBound {
    /// Registry supplied no limit.
    NoLimit,
    /// Unchanged source value; no local age conversion.
    Source {
        /// Registry age expression.
        raw: Box<str>,
    },
}
crate::serde_object::object_record! {
    /// Structured eligibility fields and complete original criteria.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialEligibility {
        /// Registry minimum age.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub minimum_age: Option<TrialAgeBound>,
        /// Registry maximum age.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub maximum_age: Option<TrialAgeBound>,
        /// Registry sex restriction.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub sex: Option<TrialSex>,
        /// Registry sex restriction outside ALL, FEMALE and MALE, kept as published while sex
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_sex: Option<Box<str>>,
        /// Registry healthy volunteer flag.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub healthy_volunteers: Option<bool>,
        /// Original criteria text without heading interpretation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub criteria: Option<Markdown>,
    }
}
crate::wire_enum! {
    /// Registry outcome collection.
    TrialOutcomeKind {
        /// Primary registered outcome.
        Primary => "primary",
        /// Secondary registered outcome.
        Secondary => "secondary",
        /// Other registered outcome.
        Other => "other",
    }
}
crate::serde_object::object_record! {
    /// One whole registered outcome with its attached time frame.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialOutcome {
        /// Source collection.
        pub kind: TrialOutcomeKind,
        /// Name of the outcome or endpoint measured in the trial.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub measure: Option<Box<str>>,
        /// Registry explanation of how the outcome is defined or measured.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Markdown>,
        /// When the outcome is assessed, in the registry's original wording.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub time_frame: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Registry arm with source intervention relationships.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialArm {
        /// Exact arm label.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub label: Option<Box<str>>,
        /// Registry category of the study arm, such as experimental or active comparator.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<TrialArmKind>,
        /// Registry arm category outside the published list, kept as published while kind stays
        /// empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_kind: Option<Box<str>>,
        /// Original arm description.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Markdown>,
        /// Intervention names assigned to this arm, with any published prefixes.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub intervention_names: Box<[Box<str>]>,
    }
}
crate::serde_object::object_record! {
    /// Registry intervention, retaining aliases and arm labels.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialIntervention {
        /// Intervention name exactly as listed by the registry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Box<str>>,
        /// Registry category of the intervention, such as drug or procedure.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<TrialInterventionKind>,
        /// Registry intervention category outside the published list, kept as published while kind
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_kind: Option<Box<str>>,
        /// Registry explanation of what the intervention involves.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Markdown>,
        /// Source arm relationships.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub arm_group_labels: Box<[Box<str>]>,
        /// Source aliases, without invented expansion.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub other_names: Box<[Box<str>]>,
    }
}

crate::wire_enum! {
    /// Registry date qualifier, without local interpretation.
    TrialDateKind {
        /// Source marks this date actual.
        Actual => "ACTUAL",
        /// Source marks this date estimated.
        Estimated => "ESTIMATED",
    }
}
crate::serde_object::object_record! {
    /// A registry date retains its actual or estimated qualifier.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialDate {
        /// Checked source date at its original precision.
        pub date: PublisherDate,
        /// Source qualifier, absent if the registry omitted it or gave another one.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<TrialDateKind>,
        /// Registry qualifier that is neither actual nor estimated, kept as published while kind
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_kind: Option<Box<str>>,
    }
}
crate::wire_enum! {
    /// Category assigned to a group of participants by the trial registry.

    #[cfg_attr(feature = "schema", schemars(extend("x-enum-open" = true)))]
    TrialArmKind {
        /// EXPERIMENTAL source value.
        Experimental => "EXPERIMENTAL",
        /// ACTIVE_COMPARATOR source value.
        ActiveComparator => "ACTIVE_COMPARATOR",
        /// PLACEBO_COMPARATOR source value.
        PlaceboComparator => "PLACEBO_COMPARATOR",
        /// SHAM_COMPARATOR source value.
        ShamComparator => "SHAM_COMPARATOR",
        /// NO_INTERVENTION source value.
        NoIntervention => "NO_INTERVENTION",
        /// OTHER source value.
        Other => "OTHER",
    }
}
crate::wire_enum! {
    /// Category assigned to a treatment or procedure by the trial registry.

    #[cfg_attr(feature = "schema", schemars(extend("x-enum-open" = true)))]
    TrialInterventionKind {
        /// BEHAVIORAL source value.
        Behavioral => "BEHAVIORAL",
        /// BIOLOGICAL source value.
        Biological => "BIOLOGICAL",
        /// COMBINATION_PRODUCT source value.
        CombinationProduct => "COMBINATION_PRODUCT",
        /// DEVICE source value.
        Device => "DEVICE",
        /// DIAGNOSTIC_TEST source value.
        DiagnosticTest => "DIAGNOSTIC_TEST",
        /// DIETARY_SUPPLEMENT source value.
        DietarySupplement => "DIETARY_SUPPLEMENT",
        /// DRUG source value.
        Drug => "DRUG",
        /// GENETIC source value.
        Genetic => "GENETIC",
        /// PROCEDURE source value.
        Procedure => "PROCEDURE",
        /// RADIATION source value.
        Radiation => "RADIATION",
        /// OTHER source value.
        Other => "OTHER",
    }
}
