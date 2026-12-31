//! Source assertions without ranking, merging or clinical inference.
use crate::{Pmid, PublisherDate, SourceGeneRef, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

mod coding;
pub use coding::*;
mod profile;
pub use profile::{ProfileExpression, ProfileNode};
mod haplotype;
pub use haplotype::{ClinvarHaplotype, ClinvarHaplotypeMember};
mod reference;
pub use reference::{Curie, VariantRef};
mod assertion;
pub use assertion::{
    AssertionKind, ClinvarIncluded, ClinvarSummaryClassification, ClinvarVariationTitle,
    UnmappedAssertion, VariantAssertion,
};
mod assertion_detail;
pub use assertion_detail::{
    AssertionAssessment, AssertionCondition, AssertionConditionRelationship, AssertionDetail,
    AssertionDocument, AssertionObservation, SourceReference, SourceReferenceRole,
    SourceReferenceSystem,
};
mod record;
pub use record::PublisherRecord;
mod criterion;
pub use criterion::{AppliedCriterion, EvidenceStrength};
mod civic;
pub use civic::{
    CivicDirection, CivicFeatureType, CivicKind, CivicMember, CivicNativeClaim, CivicProfile,
    CivicProfileName, CivicSignificance, CivicStatement, CivicStatus, CivicTherapy,
    CivicTherapyInteractionType,
};
mod curated;
pub use curated::{CuratedImplication, CuratedVariant, DrugConcept, TextCitation};
crate::serde_object::object_record! {
    custom
    /// One source claim, kept in its own framework and context.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Statement {
        /// Method the publisher used to make or evaluate the claim.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub method: Option<crate::Method>,
        /// Pattern of inheritance associated with the claim's condition.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub mode_of_inheritance: Option<Term>,
        /// Criteria assessed and not met.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub criteria_not_met: Box<[AppliedCriterion]>,
        /// Publication or review state assigned by the source. Withdrawal of a variant assertion belongs in VariantAssertion.retracted, never here.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub status: Option<Term>,
        /// Source-owned subject reference.
        pub subject: crate::Subject,
        /// Kind of claim, such as disease causality or drug response.
        pub proposition: Proposition,
        /// Relationship the publisher asserts between the subject and its context.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub predicate: Option<Predicate>,
        /// Source-stated assessment direction.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub direction: Option<Direction>,
        /// Whole source classification label.
        pub classification: Term,
        /// Source evidence level or review status.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub strength: Option<Term>,
        /// Source disease or tumor context.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub condition: Option<SourceConcept>,
        /// Therapies named in the statement, in the publisher's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub therapies: Box<[SourceConcept]>,
        /// Origin of the subject as stated in the record, such as germline or somatic.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub allele_origin: Option<Term>,
        /// Gene to which the publisher limits this assessment.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene_context: Option<SourceGeneRef>,
        /// Criteria met, in source order, each with the strength the source changed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub criteria: Box<[AppliedCriterion]>,
        /// PubMed identifiers cited in support of this statement.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub citations: Box<[Pmid]>,
        /// One source record and its provenance.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// A source label with explicitly supported codings in source order.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Term {
        /// Display wording used for the assessment or category in the source.
        pub label: Text,
        /// Published vocabulary codes that the source explicitly associates with the label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub codings: Box<[FrameworkCode]>,
    }
}
crate::serde_object::object_record! {
    /// One source concept with its optional ontology identifier.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct SourceConcept {
        /// Source-stated concept identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub id: Option<Curie>,
        /// Name used for the concept in the source, which can be supplied without an identifier.
        pub label: Text,
    }
}
crate::serde_object::object_record! {
    /// Provenance for one source record.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Attribution {
        /// Date the publisher approved the record, with its supplied calendar precision.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub approved: Option<PublisherDate>,
        /// Date the record was made public, with its supplied calendar precision.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub published: Option<PublisherDate>,
        /// Source responsible for the claim.
        pub source: Text,
        /// Identifier of the record in which the publisher made the assertion.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub record: Option<Text>,
        /// Version identifier assigned to the particular source record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// Release of the publisher's dataset that contained this record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub release: Option<Text>,
        /// Source submitter or panel.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submitter: Option<Text>,
        /// Date the claim was evaluated by the source, with its supplied calendar precision.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub evaluated: Option<PublisherDate>,
        /// URL for the published record that supports this attribution.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}

// Proposition, direction and predicate in GA4GH VA-Spec 1.1:
// https://va-spec.ga4gh.org/en/1.1.0/core-information-model/entities/information-entities/statement.html
crate::wire_enum! {
    /// Domain of a source claim.

    #[cfg_attr(feature = "schema", schemars(extend("x-enum-open" = true)))]
    Proposition {
        /// Published pathogenicity value.
        Pathogenicity => "pathogenicity",
        /// Published oncogenicity value.
        Oncogenicity => "oncogenicity",
        /// Published clinical_significance value.
        ClinicalSignificance => "clinical_significance",
        /// Published therapeutic_response value.
        TherapeuticResponse => "therapeutic_response",
        /// Published diagnostic value.
        Diagnostic => "diagnostic",
        /// Published prognostic value.
        Prognostic => "prognostic",
        /// Published functional_impact value.
        FunctionalImpact => "functional_impact",
        /// Source gene disease validity.
        GeneDiseaseValidity => "gene_disease_validity",
        /// Source haploinsufficiency.
        Haploinsufficiency => "haploinsufficiency",
        /// Source triplosensitivity.
        Triplosensitivity => "triplosensitivity",
        /// Source gene role.
        GeneRole => "gene_role",
    }
}
crate::wire_enum! {
    /// Assessment direction stated by the source.

    #[cfg_attr(feature = "schema", schemars(extend("x-enum-open" = true)))]
    Direction {
        /// Published supports value.
        Supports => "supports",
        /// Published disputes value.
        Disputes => "disputes",
        /// Published neutral value.
        Neutral => "neutral",
    }
}
crate::wire_enum! {
    /// Relationship between the subject and object of a VA-Spec 1.1 proposition.

    #[cfg_attr(feature = "schema", schemars(extend("x-enum-open" = true)))]
    Predicate {
        /// Published is_causal_for value.
        IsCausalFor => "is_causal_for",
        /// Published is_oncogenic_for value.
        IsOncogenicFor => "is_oncogenic_for",
        /// Published has_clinical_significance_for value.
        HasClinicalSignificanceFor => "has_clinical_significance_for",
        /// Published predicts_sensitivity_to value.
        PredictsSensitivityTo => "predicts_sensitivity_to",
        /// Published predicts_resistance_to value.
        PredictsResistanceTo => "predicts_resistance_to",
        /// Published is_diagnostic_inclusion_criterion_for value.
        IsDiagnosticInclusionCriterionFor => "is_diagnostic_inclusion_criterion_for",
        /// Published is_diagnostic_exclusion_criterion_for value.
        IsDiagnosticExclusionCriterionFor => "is_diagnostic_exclusion_criterion_for",
        /// Published associated_with_better_outcome_for value.
        AssociatedWithBetterOutcomeFor => "associated_with_better_outcome_for",
        /// Published associated_with_worse_outcome_for value.
        AssociatedWithWorseOutcomeFor => "associated_with_worse_outcome_for",
        /// Published impacts_function_of value.
        ImpactsFunctionOf => "impacts_function_of",
    }
}

impl Statement {
    /// Build one explicit source claim with absent qualifiers and empty source lists.
    pub fn new(
        subject: crate::Subject,
        proposition: Proposition,
        classification: Term,
        attribution: Attribution,
    ) -> Self {
        Self {
            method: None,
            mode_of_inheritance: None,
            criteria_not_met: Box::default(),
            status: None,
            subject,
            proposition,
            predicate: None,
            direction: None,
            classification,
            strength: None,
            condition: None,
            therapies: Box::default(),
            allele_origin: None,
            gene_context: None,
            criteria: Box::default(),
            citations: Box::default(),
            attribution,
        }
    }
}

mod category;
pub use category::{Category, VariantRefError};
