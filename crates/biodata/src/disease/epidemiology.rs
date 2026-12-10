use crate::{Attribution, Curie, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One Orphanet epidemiology estimate exactly as Orphadata publishes it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct OrphanetPrevalence {
        /// Publisher estimate identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub id: Option<Text>,
        /// Estimate type, such as point prevalence, prevalence at birth, annual incidence or cases/families.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<Text>,
        /// Whether the publisher gives a value and class, a class only, or counted cases or families.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub qualification: Option<Text>,
        /// Publisher prevalence class, such as `1-9 / 100 000`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub class: Option<Text>,
        /// Publisher mean value as written: per 100,000 people for a value-and-class estimate, a count for
        /// cases or families. Omitted for a class-only estimate, where the file writes 0.0.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub value: Option<Text>,
        /// Geographic area of the estimate.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub geography: Option<Text>,
        /// Publisher source text, such as `15108197[PMID]` or `[EXPERT]`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub source: Option<Text>,
        /// PubMed identifiers written in the source text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub pmids: Box<[Text]>,
        /// Publisher validation status.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub validation: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// One Orphanet disorder's epidemiology and natural history from the Orphadata files.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct OrphanetEpidemiology {
        /// Orphanet disorder as `Orphanet:<ORPHAcode>`.
        pub id: Curie,
        /// Publisher disorder name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// Publisher disorder type, such as disease or malformation syndrome.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disorder_type: Option<Text>,
        /// Prevalence and incidence estimates in file order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub prevalence: Box<[OrphanetPrevalence]>,
        /// Average ages of onset in file order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub onset: Box<[Text]>,
        /// Types of inheritance in file order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub inheritance: Box<[Text]>,
        /// Orphadata record. When exports share a known version, the primary export's date is retained.
        pub attribution: Attribution,
    }
}
