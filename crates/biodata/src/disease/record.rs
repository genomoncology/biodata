use crate::{Attribution, Curie, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// A disease identity whose label and identifier are supplied independently.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseConcept {
        /// Source-stated exact identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub id: Option<Curie>,
        /// Display label of the concept referenced by the record, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub label: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A publisher's disease record.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Disease {
        /// The disease identifier and its primary display label.
        pub concept: DiseaseConcept,
        /// Complete source definition when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub definition: Option<Text>,
        /// Orphadata disorder type when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub disorder_type: Option<Text>,
        /// True when the publisher marks the disease term obsolete, meaning it is retired and should not be used for new records; false when the term is current.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub obsolete: Option<bool>,
        /// Publisher alternatives, never an automatic replacement.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub consider: Option<Box<[Curie]>>,
        /// Identifiers that the publisher explicitly recommends in place of this term. Null means no replacement was named.
        #[cfg_attr(feature = "serde", serde(default))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub replaced_by: Option<Box<[Curie]>>,
        /// Publisher record and version.
        pub attribution: Attribution,
    }
}
