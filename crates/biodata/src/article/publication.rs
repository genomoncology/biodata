use crate::{Pmid, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// One source-labelled abstract paragraph.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AbstractPart {
        /// Heading that identifies the abstract section, such as Methods or Results.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub label: Option<Text>,
        /// Whole paragraph text.
        pub text: crate::Markdown,
    }
}
crate::canonical_enum! {
    /// Source correction relationship kind.
    PublicationRelationKind, SourceUnknown {
        /// Retraction relationship.
        Retraction => "retraction",
        /// Erratum relationship.
        Erratum => "erratum",
        /// Expression of concern relationship.
        ExpressionOfConcern => "expression-of-concern",
        /// Publisher relation without a mapped correction kind.
        Unknown => "unknown",
    }
}
crate::canonical_enum! {
    /// Direction of a source correction relationship.
    PublicationRelationDirection, SourceUnknown {
        /// The related record is the notice.
        Notice => "notice",
        /// The related record is the original.
        Original => "original",
        /// Publisher relation without a mapped direction.
        Unknown => "unknown",
    }
}
crate::serde_object::object_record! {
    /// One publisher-stated relationship to another publication.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PublicationRelation {
        /// Correction category.
        pub kind: PublicationRelationKind,
        /// Whether the related record is a notice or original.
        pub relation: PublicationRelationDirection,
        /// Publisher’s relationship term.
        #[cfg_attr(
            feature = "serde",
            serde(
                default,
                deserialize_with = "present",
                skip_serializing_if = "Option::is_none"
            )
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub raw_relation: Option<Text>,
        /// Related PMID, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(
                default,
                deserialize_with = "present",
                skip_serializing_if = "Option::is_none"
            )
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Pmid"))]
        pub pmid: Option<Pmid>,
    }
}

#[cfg(feature = "serde")]
pub(super) fn present<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}
crate::serde_object::object_record! {
    /// A MeSH descriptor and its qualifiers retain their independent major-topic flags.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct MeshHeading {
        /// Medical Subject Headings term assigned to the article.
        pub descriptor: Text,
        /// Descriptor major-topic flag.
        pub major: bool,
        /// Subheadings that narrow the meaning of the assigned MeSH term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub qualifiers: Box<[MeshQualifier]>,
    }
}
crate::serde_object::object_record! {
    /// A qualifier attached to a MeSH descriptor.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct MeshQualifier {
        /// Source qualifier.
        pub name: Text,
        /// Qualifier major-topic flag.
        pub major: bool,
    }
}
