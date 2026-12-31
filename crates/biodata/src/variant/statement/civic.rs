//! CIViC molecular profiles, their member variants and their evidence and assertion claims.
//!
//! Field meanings follow CIViC's GraphQL schema:
//! https://github.com/griffithlab/civic-v2/tree/main/server/app/graphql/types
use super::{Attribution, Curie, PublisherRecord, SourceReference, Statement, Term, VariantRef};
use crate::{CivicRating, DiseaseConcept, Markdown, Pmid, SourceIdentifier, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One CIViC molecular profile with every member variant, without its claims.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CivicProfile {
        /// CIViC's profile identifier and link.
        pub record: PublisherRecord,
        /// Whole profile name as CIViC displays it, including any logical expression.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// CIViC's raw expression, whose operands are variant identifiers.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub raw_name: Option<Text>,
        /// The variant or expression the profile names, when its members could be read as one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub subject: Option<VariantRef>,
        /// CIViC's complex-profile flag; false marks a profile of one variant.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub compound: Option<bool>,
        /// Every member variant, in CIViC's order; a compound profile keeps all of them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub members: Box<[CivicMember]>,
    }
}

crate::serde_object::object_record! {
    /// A CIViC molecular profile named without its members or claims.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CivicProfileName {
        /// CIViC's profile identifier.
        pub id: Text,
        /// Whole profile name as CIViC displays it, including any logical expression.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// CIViC's complex-profile flag; false marks a profile of one variant.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub compound: Option<bool>,
    }
}

crate::serde_object::object_record! {
    /// One CIViC variant in a profile, including variants on fusions, factors and regions.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CivicMember {
        /// CIViC's variant identifier and link.
        pub record: PublisherRecord,
        /// Whole variant name as CIViC displays it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// Name of the feature the variant is on, such as a gene or a fusion.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub feature: Option<Text>,
        /// CIViC's identifier of that feature, distinct from the variant identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub feature_record: Option<Curie>,
        /// Kind of feature CIViC states.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub feature_type: Option<CivicFeatureType>,
        /// NCI Thesaurus code CIViC gives a factor feature.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ncit_id: Option<Text>,
        /// ISCN name CIViC gives a region variant.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub iscn_name: Option<Text>,
        /// Every HGVS description CIViC lists, unchanged and without choosing a transcript.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub hgvs_descriptions: Box<[Text]>,
        /// The variant as a common reference, when its description supports one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub subject: Option<VariantRef>,
        /// Genome build CIViC states for the variant's coordinates, as spelled, including builds no reader supports.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reference_build: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// One CIViC evidence item or assertion, with its common statement when one fits.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CivicStatement {
        /// True when the claim fits no common subject or proposition, so only its CIViC facts are given.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "std::ops::Not::not")
        )]
        pub statement_unmapped: bool,
        /// The claim as a common statement, when it fits one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub statement: Option<Statement>,
        /// The claim's facts as CIViC gives them, when no common statement holds them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub native: Option<CivicNativeClaim>,
        /// CIViC's evidence or assertion identifier and link.
        pub record: PublisherRecord,
        /// Every source CIViC cites for the claim, with its system and original ID, including
        /// sources outside PubMed such as conference abstracts.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub references: Box<[SourceReference]>,
        /// Evidence or assertion type CIViC states.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<CivicKind>,
        /// CIViC's curation status; a claim is not accepted unless it says so.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub status: Option<CivicStatus>,
        /// CIViC's direction as spelled; DOES_NOT_SUPPORT never implies the opposite effect.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub direction: Option<CivicDirection>,
        /// CIViC's significance.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub significance: Option<CivicSignificance>,
        /// CIViC's AMP/ASCO/CAP level as spelled, including NA.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub amp_level: Option<Text>,
        /// CIViC's relationship between the claim's therapies, such as COMBINATION, SUBSTITUTES or SEQUENTIAL.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub therapy_interaction_type: Option<CivicTherapyInteractionType>,
        /// CIViC curator star rating (1 to 5) for an evidence item; absent on assertions and unrated evidence.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub rating: Option<CivicRating>,
        /// Whether CIViC has an open curator flag on the claim; absent means not stated, false means explicitly unflagged.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub flagged: Option<bool>,
        /// CIViC curator prose for the evidence statement or assertion description, keeping paragraph line breaks.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Markdown>,
    }
}

crate::serde_object::object_record! {
    /// A CIViC claim's facts as CIViC gives them.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CivicNativeClaim {
        /// CIViC's significance as a label, when it is not empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Term>,
        /// CIViC's evidence level, when stated.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub strength: Option<Term>,
        /// The claim's disease, with its Disease Ontology identifier and name read independently.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub condition: Option<DiseaseConcept>,
        /// The claim's therapies, in CIViC's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub therapies: Box<[CivicTherapy]>,
        /// Variant origin CIViC states, such as somatic or germline.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub allele_origin: Option<Term>,
        /// PubMed identifiers the claim cites.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub citations: Box<[Pmid]>,
        /// The claim's provenance.
        pub attribution: Attribution,
    }
}

crate::serde_object::object_record! {
    /// One therapy a CIViC claim names; a name does not imply an identifier.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CivicTherapy {
        /// CIViC's therapy identifier, when given.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub id: Option<SourceIdentifier<u64>>,
        /// Whole therapy name as CIViC gives it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}

crate::native_enum! {
    /// CIViC curation status (evidence_status_type.rb). A status CIViC adds later is kept as published.
    CivicStatus {
        /// Accepted by CIViC's editors.
        Accepted => "ACCEPTED",
        /// Submitted and not yet reviewed.
        Submitted => "SUBMITTED",
        /// Rejected by CIViC's editors.
        Rejected => "REJECTED",
    }
}
crate::native_enum! {
    /// CIViC evidence or assertion type (evidence_type_type.rb). A type CIViC adds later is kept as published.
    CivicKind {
        /// Diagnostic claim.
        Diagnostic => "DIAGNOSTIC",
        /// Prognostic claim.
        Prognostic => "PROGNOSTIC",
        /// Predictive claim.
        Predictive => "PREDICTIVE",
        /// Predisposing claim.
        Predisposing => "PREDISPOSING",
        /// Functional claim.
        Functional => "FUNCTIONAL",
        /// Oncogenic claim.
        Oncogenic => "ONCOGENIC",
    }
}
crate::native_enum! {
    /// CIViC significance (evidence_significance_type.rb and assertion_significance_type.rb). A value CIViC adds later is kept as published.
    CivicSignificance {
        /// Sensitivity or response.
        SensitivityResponse => "SENSITIVITYRESPONSE",
        /// Resistance.
        Resistance => "RESISTANCE",
        /// Better outcome.
        BetterOutcome => "BETTER_OUTCOME",
        /// Poor outcome.
        PoorOutcome => "POOR_OUTCOME",
        /// Positive.
        Positive => "POSITIVE",
        /// Negative.
        Negative => "NEGATIVE",
        /// Not applicable.
        NotApplicable => "NA",
        /// Adverse response.
        AdverseResponse => "ADVERSE_RESPONSE",
        /// Pathogenic.
        Pathogenic => "PATHOGENIC",
        /// Likely pathogenic.
        LikelyPathogenic => "LIKELY_PATHOGENIC",
        /// Benign.
        Benign => "BENIGN",
        /// Likely benign.
        LikelyBenign => "LIKELY_BENIGN",
        /// Uncertain significance.
        UncertainSignificance => "UNCERTAIN_SIGNIFICANCE",
        /// Reduced sensitivity.
        ReducedSensitivity => "REDUCED_SENSITIVITY",
        /// Gain of function.
        GainOfFunction => "GAIN_OF_FUNCTION",
        /// Loss of function.
        LossOfFunction => "LOSS_OF_FUNCTION",
        /// Unaltered function.
        UnalteredFunction => "UNALTERED_FUNCTION",
        /// Neomorphic.
        Neomorphic => "NEOMORPHIC",
        /// Unknown function.
        UnknownFunction => "UNKNOWN",
        /// Dominant negative.
        DominantNegative => "DOMINANT_NEGATIVE",
        /// Predisposition.
        Predisposition => "PREDISPOSITION",
        /// Protectiveness.
        Protectiveness => "PROTECTIVENESS",
        /// Oncogenicity.
        Oncogenicity => "ONCOGENICITY",
        /// Likely oncogenic.
        LikelyOncogenic => "LIKELY_ONCOGENIC",
        /// Oncogenic, an assertion significance only.
        Oncogenic => "ONCOGENIC",
    }
}
crate::native_enum! {
    /// CIViC evidence or assertion direction (evidence_direction_type.rb and assertion_direction_type.rb). A direction CIViC adds later is kept as published.
    CivicDirection {
        /// Evidence or assertion supports the claim.
        Supports => "SUPPORTS",
        /// Evidence or assertion does not support the claim; never implies the opposite effect.
        DoesNotSupport => "DOES_NOT_SUPPORT",
        /// Direction does not apply to this evidence item.
        NotApplicable => "NA",
    }
}
crate::native_enum! {
    /// CIViC therapy interaction type (therapy_interaction_type.rb). A type CIViC adds later is kept as published.
    CivicTherapyInteractionType {
        /// Therapies are given together.
        Combination => "COMBINATION",
        /// Each therapy can be taken in place of another.
        Substitutes => "SUBSTITUTES",
        /// Therapies are given in order.
        Sequential => "SEQUENTIAL",
    }
}
crate::native_enum! {
    /// Kind of feature a CIViC variant is on, in lower case. A kind CIViC adds later is kept as published.
    CivicFeatureType {
        /// A gene.
        Gene => "gene",
        /// A fusion.
        Fusion => "fusion",
        /// A genome-wide or molecular factor.
        Factor => "factor",
        /// A cytogenetic region.
        Region => "region",
    }
}

impl CivicStatus {
    /// Read a CIViC nightly TSV curation status such as `accepted`; any other spelling is kept as published.
    pub fn from_tsv(value: &str) -> Self {
        match value {
            "accepted" => Self::Accepted,
            "submitted" => Self::Submitted,
            "rejected" => Self::Rejected,
            other => Self::Unknown(other.to_owned().into()),
        }
    }
}
impl CivicDirection {
    /// Read a CIViC nightly TSV direction such as `Does Not Support`; any other spelling is kept as published.
    pub fn from_tsv(value: &str) -> Self {
        match value {
            "Supports" => Self::Supports,
            "Does Not Support" => Self::DoesNotSupport,
            "N/A" => Self::NotApplicable,
            other => Self::Unknown(other.to_owned().into()),
        }
    }
    /// Read an assertion direction, whose vocabulary has no NA member.
    pub fn from_assertion(value: String) -> Self {
        match Self::from(value.clone()) {
            Self::NotApplicable => Self::Unknown(value.into()),
            known => known,
        }
    }
    /// Read a CIViC nightly TSV assertion direction, whose vocabulary has no N/A member.
    pub fn from_assertion_tsv(value: &str) -> Self {
        match Self::from_tsv(value) {
            Self::NotApplicable => Self::Unknown(value.to_owned().into()),
            known => known,
        }
    }
}
impl CivicKind {
    /// Read a CIViC nightly TSV evidence or assertion type such as `Predictive`; any other spelling is kept as published.
    pub fn from_tsv(value: &str) -> Self {
        match value {
            "Diagnostic" => Self::Diagnostic,
            "Prognostic" => Self::Prognostic,
            "Predictive" => Self::Predictive,
            "Predisposing" => Self::Predisposing,
            "Functional" => Self::Functional,
            "Oncogenic" => Self::Oncogenic,
            other => Self::Unknown(other.to_owned().into()),
        }
    }
    /// Read an assertion type, whose vocabulary has no FUNCTIONAL member.
    pub fn from_assertion(value: String) -> Self {
        match Self::from(value.clone()) {
            Self::Functional => Self::Unknown(value.into()),
            known => known,
        }
    }
    /// Read a CIViC nightly TSV assertion type, whose vocabulary has no Functional member.
    pub fn from_assertion_tsv(value: &str) -> Self {
        match Self::from_tsv(value) {
            Self::Functional => Self::Unknown(value.to_owned().into()),
            known => known,
        }
    }
}
impl CivicSignificance {
    /// Read a CIViC nightly TSV significance such as `Sensitivity/Response`; any other spelling is kept as published.
    pub fn from_tsv(value: &str) -> Self {
        match value {
            "Sensitivity/Response" => Self::SensitivityResponse,
            "Resistance" => Self::Resistance,
            "Better Outcome" => Self::BetterOutcome,
            "Poor Outcome" => Self::PoorOutcome,
            "Positive" => Self::Positive,
            "Negative" => Self::Negative,
            "N/A" => Self::NotApplicable,
            "Adverse Response" => Self::AdverseResponse,
            "Pathogenic" => Self::Pathogenic,
            "Likely Pathogenic" => Self::LikelyPathogenic,
            "Benign" => Self::Benign,
            "Likely Benign" => Self::LikelyBenign,
            "Uncertain Significance" => Self::UncertainSignificance,
            "Reduced Sensitivity" => Self::ReducedSensitivity,
            "Gain of Function" => Self::GainOfFunction,
            "Loss of Function" => Self::LossOfFunction,
            "Unaltered Function" => Self::UnalteredFunction,
            "Neomorphic" => Self::Neomorphic,
            "Unknown" => Self::UnknownFunction,
            "Dominant Negative" => Self::DominantNegative,
            "Predisposition" => Self::Predisposition,
            "Protectiveness" => Self::Protectiveness,
            "Oncogenicity" => Self::Oncogenicity,
            "Likely Oncogenic" => Self::LikelyOncogenic,
            "Oncogenic" => Self::Oncogenic,
            other => Self::Unknown(other.to_owned().into()),
        }
    }
    /// Read an evidence significance, whose vocabulary has no ONCOGENIC member.
    pub fn from_evidence(value: String) -> Self {
        match Self::from(value.clone()) {
            Self::Oncogenic => Self::Unknown(value.into()),
            known => known,
        }
    }
    /// Read a CIViC nightly TSV evidence significance, whose vocabulary has no Oncogenic member.
    pub fn from_evidence_tsv(value: &str) -> Self {
        match Self::from_tsv(value) {
            Self::Oncogenic => Self::Unknown(value.to_owned().into()),
            known => known,
        }
    }
    /// Read an assertion significance, whose vocabulary lacks the functional and predisposition members.
    pub fn from_assertion(value: String) -> Self {
        match Self::from(value.clone()) {
            Self::GainOfFunction
            | Self::LossOfFunction
            | Self::UnalteredFunction
            | Self::Neomorphic
            | Self::UnknownFunction
            | Self::DominantNegative
            | Self::Predisposition
            | Self::Protectiveness
            | Self::Oncogenicity => Self::Unknown(value.into()),
            known => known,
        }
    }
    /// Read a CIViC nightly TSV assertion significance, whose vocabulary lacks the functional and predisposition members.
    pub fn from_assertion_tsv(value: &str) -> Self {
        match Self::from_tsv(value) {
            Self::GainOfFunction
            | Self::LossOfFunction
            | Self::UnalteredFunction
            | Self::Neomorphic
            | Self::UnknownFunction
            | Self::DominantNegative
            | Self::Predisposition
            | Self::Protectiveness
            | Self::Oncogenicity => Self::Unknown(value.to_owned().into()),
            known => known,
        }
    }
}
impl CivicTherapyInteractionType {
    /// Read a CIViC nightly TSV therapy interaction type such as `Combination`; any other spelling is kept as published.
    pub fn from_tsv(value: &str) -> Self {
        match value {
            "Combination" => Self::Combination,
            "Substitutes" => Self::Substitutes,
            "Sequential" => Self::Sequential,
            other => Self::Unknown(other.to_owned().into()),
        }
    }
}
impl CivicFeatureType {
    /// Read CIViC's GraphQL feature type, such as GENE; any other spelling is kept as published.
    pub fn from_graphql(value: &str) -> Self {
        match value {
            "GENE" => Self::Gene,
            "FUSION" => Self::Fusion,
            "FACTOR" => Self::Factor,
            "REGION" => Self::Region,
            other => Self::Unknown(other.to_owned().into()),
        }
    }
}
