mod record;
pub use record::{Disease, DiseaseConcept};
mod curation;
pub use curation::{ClinGenSop, ClinGenValidity, GenccSubmission};
mod epidemiology;
pub use epidemiology::{OrphanetEpidemiology, OrphanetPrevalence};
mod hpo;
pub use hpo::{HpoDiseaseMatch, HpoGeneLink, HpoTermMatch};
mod site;
pub use site::DiseaseSite;
mod xref;
pub use xref::DiseaseXref;

use crate::{Attribution, Curie, FiniteNumber, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// One publisher row linking two concepts through a stated relationship.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseAssociation {
        /// The exact requested concept, including a queried parent.
        pub requested_id: Curie,
        /// Concept on the subject side of the association.
        pub subject: DiseaseEndpoint,
        /// Taxonomic identifier for the subject, when recorded in the association.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub subject_taxon: Option<Curie>,
        /// Namespaced relationship identifier linking the subject and object.
        pub predicate: Curie,
        /// Concept on the object side of the association.
        pub object: DiseaseEndpoint,
        /// Original source subject before source normalization.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub original_subject: Option<Curie>,
        /// Original source object before source normalization.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub original_object: Option<Curie>,
        /// Publisher, record and version information for the association.
        pub attribution: Attribution,
        /// Identifier of the original source of this association.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub primary_knowledge_source: Option<Curie>,
        /// Identifiers of sources that aggregated the association. Missing, null and lists are kept distinct.
        #[cfg_attr(
            feature = "serde",
            serde(
                default,
                deserialize_with = "aggregators",
                skip_serializing_if = "omit_aggregators"
            )
        )]
        pub aggregator_knowledge_source: Option<Option<Box<[Curie]>>>,
        /// Name or identifier of the collection that supplied the association.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub provided_by: Option<Text>,
        /// Source evidence terms; unavailable evidence stays absent.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub evidence: Option<Box<[DiseaseAssociationReference]>>,
        /// Additional descriptors such as the association's reported frequency or onset.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub qualifiers: Box<[DiseaseAssociationQualifier]>,
        /// Publications cited for the association, with any supplied labels and links.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub publications: Box<[DiseaseAssociationReference]>,
        /// Relationship text supplied before mapping to a normalized predicate.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub original_predicate: Option<Text>,
        /// Ontology identifier of the class assigned to the association.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub category: Option<Curie>,
        /// Publisher's code for the type of agent that produced the association.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub agent_type: Option<Text>,
        /// Publisher's characterization of the knowledge supporting the association.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub knowledge_level: Option<Text>,
        /// Number of supporting evidence items as reported, separate from the returned references.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub evidence_count: Option<u64>,
        /// Source negation; absent is not false.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub negated: Option<bool>,
        /// Count reported for the annotation, without deriving a denominator.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub has_count: Option<u64>,
        /// Total reported for the annotation, which need not describe an assayed population.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub has_total: Option<u64>,
        /// Percentage given by the publisher for the association.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub has_percentage: Option<FiniteNumber>,
        /// Quotient given by the publisher as a ratio of two quantities.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub has_quotient: Option<FiniteNumber>,
        /// Identifiers in the publisher's ontology closure for the subject concept.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub subject_closure: Box<[Curie]>,
        /// Identifiers in the publisher's ontology closure for the object concept.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub object_closure: Box<[Curie]>,
    }
}
crate::serde_object::object_record! {
    /// A publisher relation with distinct endpoints and predicate.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseRelation {
        /// Full description of the cross-reference when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Concept at the starting end of the relationship.
        pub subject: DiseaseEndpoint,
        /// Publisher predicate, without equivalence promotion.
        pub predicate: Curie,
        /// Concept at the other end of the relationship.
        pub object: DiseaseEndpoint,
        /// Publisher record and version.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// A publisher synonym with its scope and language.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseSynonym {
        /// Complete synonym text.
        pub value: Text,
        /// Publisher scope predicate.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub scope: Option<Curie>,
        /// Source language tag.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub language: Option<Text>,
        /// Publisher record and version.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// Source dimensions and filters used to select statistics.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StatisticSelector {
        /// Dimension used to filter the statistics request, such as sex or age.
        pub name: Text,
        /// Source selector code.
        pub code: Text,
        /// Display wording for the selected dimension value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A published statistic with requested and returned dimensions kept separately.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseStatistic {
        /// Identifier of the disease site selected in the request.
        pub requested_site: Text,
        /// Settings sent to the publisher.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub requested_selectors: Box<[StatisticSelector]>,
        /// Settings actually returned, never filled from request.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub returned_selectors: Box<[StatisticSelector]>,
        /// Calendar year associated with the annual result.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub year: Option<u32>,
        /// Name of the quantity measured in the statistics row.
        pub measure: Text,
        /// Observed estimate; missing stays absent.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub observed: Option<StatisticEstimate>,
        /// Modeled estimate kept separately.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub modeled: Option<StatisticEstimate>,
        /// Publisher record and dataset version when supplied.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// Source estimate and uncertainty without computed quantities.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StatisticEstimate {
        /// Numerical estimate with the unit supplied by the publisher.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub value: Option<crate::WithUnit<FiniteNumber>>,
        /// Standard error of the estimate, with its published unit.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub standard_error: Option<crate::WithUnit<FiniteNumber>>,
        /// Lower limit of the reported confidence interval, with its published unit.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub lower_ci: Option<crate::WithUnit<FiniteNumber>>,
        /// Upper limit of the reported confidence interval, with its published unit.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub upper_ci: Option<crate::WithUnit<FiniteNumber>>,
        /// Number reported in the row's count column. Its denominator is not derived here.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: Option<u64>,
    }
}

crate::serde_object::object_record! {
    /// Concept at one end of a relationship, with its identifier and optional label.
    /// A source can provide the concept identifier without a display label.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseEndpoint {
        /// Concept identifier in its publisher's namespace.
        pub id: Curie,
        /// Display wording for the concept at this end of the association.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}

#[cfg(feature = "serde")]
type Aggregators = Option<Option<Box<[Curie]>>>;
#[cfg(feature = "serde")]
fn omit_aggregators(value: &Aggregators) -> bool {
    value.is_none()
        || value
            .as_ref()
            .and_then(Option::as_ref)
            .is_some_and(|items| items.is_empty())
}
#[cfg(feature = "serde")]
fn aggregators<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Aggregators, D::Error> {
    Option::<Box<[Curie]>>::deserialize(d).map(Some)
}

crate::serde_object::object_record! {
    /// Supporting evidence or publication with separately supplied label and link.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseAssociationReference {
        /// Namespaced identifier of the supporting evidence or publication.
        pub id: Curie,
        /// Display label for the evidence or publication, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// Link provided for the evidence or publication, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// An additional descriptor attached to the association, with its role as supplied.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseAssociationQualifier {
        /// Name of the association field that supplies this qualifier.
        pub field: Text,
        /// Namespaced identifier assigned to the qualifier term.
        pub id: Curie,
        /// Display label supplied for the qualifier term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}
