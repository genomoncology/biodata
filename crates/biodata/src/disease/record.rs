use crate::{Attribution, Curie, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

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
        /// Native label when supplied and valid.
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
        /// Native identity and complete primary label.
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
        /// Publisher obsolete flag.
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
        /// Publisher explicit replacement identifiers; null preserves no native replacement.
        #[cfg_attr(feature = "serde", serde(default))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub replaced_by: Option<Box<[Curie]>>,
        /// Publisher record and version.
        pub attribution: Attribution,
    }
}
