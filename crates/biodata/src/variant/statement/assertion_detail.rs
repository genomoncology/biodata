//! Publisher detail of a ClinVar or ClinGen assertion that the shared statement cannot hold.
use super::{Curie, SourceConcept, Term};
use crate::{Pmid, PublisherDate, SourceGeneRef, SourceText, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// Publisher detail of one assertion that does not fit the compact shared statement.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AssertionDetail {
        /// Somatic impact assertion type as the publisher wrote it, without deriving a predicate.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub impact_assertion_type: Option<Text>,
        /// Somatic clinical significance as the publisher wrote it, independent of the tier label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub impact_clinical_significance: Option<Text>,
        /// Therapy wording for a somatic impact, without splitting it or assigning it to a predicate.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub impact_therapies: Option<Text>,
        /// Classification comments in publisher order, without extracting clinical claims.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub comments: Box<[Text]>,
        /// Assertion method labels the publisher states, not inferred from clinical testing.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub methods: Box<[Text]>,
        /// Every condition the publisher names; a condition given only by identifier stays without a label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub conditions: Box<[AssertionCondition]>,
        /// True when ClinVar supplied no condition for this variation and condition (RCV) record.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        pub conditions_missing: bool,
        /// Relationships between traits that the publisher states, kept apart from the assertion's conditions.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub condition_relationships: Box<[AssertionConditionRelationship]>,
        /// Every observation the publisher lists, in its order; identical observations repeat.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub observations: Box<[AssertionObservation]>,
        /// Every reference the publisher gives, with its role, identifier system and original ID.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub references: Box<[SourceReference]>,
        /// Publisher prose for the assertion, kept apart from structured criteria.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub summary: Option<Text>,
        /// Criteria the publisher explicitly marks as not met.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub unmet_criteria: Box<[Text]>,
        /// Criteria the publisher marks as met, kept here when no shared statement can carry them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub met_criteria: Box<[Text]>,
        /// Gene the publisher limits the assessment to, kept here when the conclusion has no shared statement.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene_context: Option<SourceGeneRef>,
        /// Date the publisher made the record public; never an inferred evaluation date.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub published: Option<PublisherDate>,
        /// Date the publisher approved the record, distinct from evaluation and publication.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub approved: Option<PublisherDate>,
        /// Evidence-repository document facts for an explicitly selected historical version.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub document: Option<AssertionDocument>,
        /// Document versions the publisher offers for this record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub versions: Box<[Text]>,
    }
}

impl AssertionDetail {
    /// PubMed IDs of the references whose role is classification support, in publisher order.
    pub fn supporting_pmids(&self) -> Box<[Pmid]> {
        self.references
            .iter()
            .filter(|reference| reference.role == SourceReferenceRole::ClassificationSupport)
            .filter_map(SourceReference::pmid)
            .collect()
    }

    /// Distinct observation origins in first-seen order, a summary of `observations`.
    pub fn distinct_origins(&self) -> Vec<&Term> {
        let mut origins = Vec::new();
        for origin in self
            .observations
            .iter()
            .filter_map(|observation| observation.origin.as_ref())
        {
            if !origins.contains(&origin) {
                origins.push(origin);
            }
        }
        origins
    }
}

crate::serde_object::object_record! {
    /// One observation a publisher lists for an assertion, such as one sample group.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AssertionObservation {
        /// Allele origin of the observed sample as the publisher wrote it, such as germline, with its `clinvar_allele_origin` code when known.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub origin: Option<Term>,
        /// Species of the observed sample as the publisher wrote it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub species: Option<Text>,
        /// Whether the observed individuals were affected, in the publisher's wording.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub affected_status: Option<Text>,
        /// Collection method of the observation as the publisher wrote it, such as clinical testing.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub method: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// One reference a publisher gives for an assertion, with the role the publisher gives it and
    /// its original identifier.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct SourceReference {
        /// Where the publisher attached the citation in the assertion.
        pub role: SourceReferenceRole,
        /// Assessment or observation method label, when the publisher groups the reference under one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub method: Option<Text>,
        /// Identifier system of the reference: PubMed, DOI, Bookshelf or other.
        pub system: SourceReferenceSystem,
        /// Publisher's own name for an identifier system outside the listed ones, such as ASCO.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub system_name: Option<Text>,
        /// Reference identifier exactly as the publisher wrote it.
        pub id: Text,
        /// Publisher's own category for the citation, such as a practice guideline.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub citation_type: Option<SourceText>,
        /// Short citation label supplied by the publisher.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub abbreviation: Option<SourceText>,
    }
}

impl SourceReference {
    /// The PubMed ID, when the system is PubMed and the identifier reads as one.
    pub fn pmid(&self) -> Option<Pmid> {
        if self.system == SourceReferenceSystem::Pubmed {
            self.id.as_str().parse().ok()
        } else {
            None
        }
    }
}

crate::wire_enum! {
    described
    /// Citation role based on where the publisher places the reference.
    SourceReferenceRole {
        /// Cited with the classification itself.
        ClassificationSupport => "classification_support",
        /// Cited with an assessment or observation method.
        Method => "method",
        /// Cited elsewhere in the publisher's record.
        Cited => "cited",
    }
}

crate::wire_enum! {
    described
    /// Identifier system of a publisher reference.
    SourceReferenceSystem {
        /// PubMed identifier.
        Pubmed => "pubmed",
        /// Digital Object Identifier.
        Doi => "doi",
        /// NCBI Bookshelf accession, such as NBK1116.
        Bookshelf => "bookshelf",
        /// Another system, named by the reference's system_name.
        Other => "other",
    }
}

crate::serde_object::object_record! {
    /// A trait relationship the publisher states, without assigning a clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AssertionConditionRelationship {
        /// Relationship type exactly as the publisher wrote it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub relationship_type: Option<Text>,
        /// Conditions on the trait that owns this relationship.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub source_conditions: Box<[AssertionCondition]>,
        /// Conditions named by the related trait.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub related_conditions: Box<[AssertionCondition]>,
    }
}

crate::serde_object::object_record! {
    /// A condition the publisher names, whose database, accession, identifier and label are each optional.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AssertionCondition {
        /// Database name exactly as the publisher wrote it, without inventing a CURIE prefix.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub database: Option<Text>,
        /// Accession in that database, kept even when no CURIE namespace is recognized.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub accession: Option<Text>,
        /// Compact identifier, present only when the publisher's database and accession form one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub id: Option<Curie>,
        /// Condition name, present only when the publisher gives one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}

impl AssertionCondition {
    /// The condition as a shared concept, which exists only when the publisher gave a label.
    pub fn concept(&self) -> Option<SourceConcept> {
        self.label.clone().map(|label| SourceConcept {
            id: self.id.clone(),
            label,
        })
    }
}

crate::serde_object::object_record! {
    /// Facts of a ClinGen Evidence Repository (SEPIO) interpretation document, kept apart from the shared statement.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AssertionDocument {
        /// Document UUID, checked against the selected summary link.
        pub uuid: Text,
        /// The document's own interpretation identifier, separate from the summary's PCER identifier.
        pub native_id: Text,
        /// Interpretation type the document states.
        pub document_type: Text,
        /// Outcome identifier, without assigning a shared coding system.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub outcome_id: Option<Text>,
        /// Outcome IRI the document gives.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub outcome_iri: Option<Text>,
        /// Criterion assessments that directly support the interpretation, in document order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub assessments: Box<[AssertionAssessment]>,
    }
}

crate::serde_object::object_record! {
    /// One criterion assessment in an evidence-repository document; its labels and identifiers stay independent.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AssertionAssessment {
        /// Criterion code, such as an ACMG/AMP criterion, as the document writes it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub criterion: Option<Text>,
        /// Identifier the document gives for the criterion.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub criterion_id: Option<Text>,
        /// IRI the document gives for the criterion.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub criterion_iri: Option<Text>,
        /// The criterion's default strength, distinct from any applied evidence strength.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub default_strength: Option<Text>,
        /// Identifier of the criterion's default strength; not an applied evidence strength.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub default_strength_id: Option<Text>,
        /// IRI of the criterion's default strength.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub default_strength_iri: Option<Text>,
        /// Assessment outcome wording, such as met or not met.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub outcome: Option<Text>,
        /// Outcome identifier the document gives, kept even when it conflicts with the wording.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub outcome_id: Option<Text>,
        /// Outcome IRI the document gives.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub outcome_iri: Option<Text>,
    }
}

#[cfg(feature = "serde")]
fn is_false(value: &bool) -> bool {
    !value
}
