//! Biomarker concepts from NCI's terminology, kept as published; a concept is not a test
//! result and its criteria do not establish eligibility.
use crate::{NcitId, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// A biomarker concept's codes, name, categories and trial count. Codes identify concepts,
    /// not unique rows.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct BiomarkerConcept {
        /// NCI Thesaurus codes of the concept, in the publisher's order.
        pub codes: Box<[NcitId]>,
        /// Concept name as the publisher lists it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Publisher categories of the concept; an empty list is omitted.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type", default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub kind: Box<[Text]>,
        /// Number of trials that list the concept, across every trial status.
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
    /// A biomarker concept with its synonyms, hierarchy and eligibility uses.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct BiomarkerConceptDetail {
        /// The concept's codes, name, categories and trial count.
        pub header: BiomarkerConcept,
        /// Alternative names the publisher lists for the concept.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub synonyms: Option<Box<[Text]>>,
        /// NCI Thesaurus codes of the concept's direct parents.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub parent_ids: Option<Box<[NcitId]>>,
        /// NCI Thesaurus codes of every ancestor of the concept.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub ancestor_ids: Option<Box<[NcitId]>>,
        /// Inclusion or exclusion uses the publisher records for the concept in trial
        /// eligibility, exactly as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub eligibility_criterion: Option<Box<[Text]>>,
    }
}
