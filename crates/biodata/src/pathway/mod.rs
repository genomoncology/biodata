use crate::{HgncId, SourceIdentifier, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::num::NonZeroU64;
mod ids;
pub use ids::{PathwayId, PathwayRef, ReactomeId, WikiPathwaysId};
crate::wire_enum! {
    /// Source-stated human species; no species inference from a title.
    PathwaySpecies { #[doc = "Source states human species."] Human => "Homo sapiens" }
}
crate::serde_object::object_record! {
    /// Neutral pathway facts, without display sections or source calls.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Pathway {
        /// Checked source-owned identity.
        pub id: PathwayId,
        /// Name assigned to the pathway by its publisher.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Text>,
        /// Explicit source-stated human species.
        pub species: PathwaySpecies,
        /// Full description supplied for the pathway. An empty string remains distinct from an absent field.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Reactome summary entries for the pathway, in the order listed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub summations: Option<Box<[PathwaySummation]>>,
        /// References cited for the pathway as a whole, separate from summaries.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub references: Option<Box<[PathwayLiteratureRef]>>,
        /// Catalog citation text from WikiPathways' `citedIn`, which can be empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub cited_in: Option<Box<str>>,
        /// Complete versioned identifier from Reactome's `stIdVersion`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// WikiPathways revision identifier, independent of the pathway identifier itself.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub revision: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Identifier within a named provider or database, with its original namespace retained.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct PathwaySourceRef {
        /// Name of the database or scheme that owns the reference identifier.
        pub namespace: crate::SourceIdentifierNamespace,
        /// Identifier in the named database, including any isoform suffix.
        pub id: Text,
    }
}
crate::serde_object::object_record! {
    /// One source membership reference, without name-based gene inference.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PathwayMember {
        /// Identifier of the data node in the pathway diagram. Several nodes can point to the same entry.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub node_id: Option<Text>,
        /// Identifier and namespace of the record linked from the diagram.
        pub reference: PathwaySourceRef,
        /// Label displayed for the node or record in the pathway.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Link to the external record, which can describe a therapeutic without specifying its action.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub source_url: Option<Text>,
        /// Exact resolved gene identifier, absent when no checked join exists.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene: Option<HgncId>,
        /// Publisher's classification of the referenced record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub schema_class: Option<Text>,
        /// Number of source physical entity contexts carrying this exact reference.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub physical_context_count: u64,
        /// Complete physical contexts, disclosed only by the explicit details view.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub participants: Option<Box<[PathwayParticipant]>>,
    }
}
/// An event object or unresolved integer reference; never the parent's inferred ID.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum PathwayEventRef {
    /// Reactome event named only by its numeric database identifier.
    Database {
        /// Positive integer identifier assigned to the event by Reactome.
        db_id: SourceIdentifier<NonZeroU64>,
    },
    /// Expanded Reactome event record, with stable identity and other metadata when supplied.
    Object {
        /// Positive integer identifying this event within Reactome.
        db_id: SourceIdentifier<NonZeroU64>,
        /// Reactome stable identifier for the event, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        id: Option<ReactomeId>,
        /// Publisher record URL for the event's own stable identity, never the parent pathway.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        source_url: Option<Text>,
        /// Complete versioned event identifier from Reactome's `stIdVersion`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        version: Option<Text>,
        /// Name used to display this event in Reactome.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        name: Option<Text>,
        /// Reactome class of the event, which can distinguish a reaction from a pathway.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        schema_class: Option<Text>,
    },
}

crate::serde_object::object_record! {
    /// One Reactome summary record with its own identifier and text.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PathwaySummation {
        /// Reactome database identifier assigned to the summary record.
        pub db_id: SourceIdentifier<NonZeroU64>,
        /// Full summary text as supplied by Reactome.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub text: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// A paper or other reference explicitly linked to the whole pathway.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PathwayLiteratureRef {
        /// Reactome database identifier for the literature record.
        pub db_id: SourceIdentifier<NonZeroU64>,
        /// PubMed identifier in decimal digits, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub pubmed: Option<crate::Pmid>,
        /// Title of the publication when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Text>,
        /// Source record URL when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Physical entity in the pathway with the record to which it points.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PathwayParticipant {
        /// Reactome database identifier for the physical entity itself.
        pub db_id: SourceIdentifier<NonZeroU64>,
        /// Whole physical entity label, including source-stated modification context.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Text>,
        /// Reactome class of the physical entity, independent of the referenced record's class.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub schema_class: Option<Text>,
    }
}
