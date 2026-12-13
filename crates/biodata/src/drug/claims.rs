use super::{DrugDiseaseReference, DrugNativeReference, DrugStage};
use super::{DrugId, DrugIdentity};
use crate::{Attribution, PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One independently identified label set and revision.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugLabelReference {
        /// Published identifier for the label set or individual label record.
        pub id: DrugId,
        /// Revision identifier for this version of the drug label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// Source-stated revision date.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub revised: Option<PublisherDate>,
        /// Web address of the specific drug label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
        /// Label provenance.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// Full text from one named section of the published drug label.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugLabelSection {
        /// Label identity and revision.
        pub label: DrugLabelReference,
        /// Field name or heading under which the label publisher supplied the text.
        pub heading: Text,
        /// Original text, preserving whitespace; consumer paging never summarizes it.
        pub text: Box<str>,
    }
}
crate::serde_object::object_record! {
    /// One indication as its source words it: populations, combination members, stage and references, without the drug it belongs to or its provenance.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugIndication {
        /// Full wording of the indication as published on the label.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub indication: Option<Text>,
        /// Disease identifiers and labels explicitly linked to the claim by the source.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub disease_references: Box<[DrugDiseaseReference]>,
        /// Source-stated development stage, separate from authorization events.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub stage: Option<DrugStage>,
        /// References cited by the publisher in support of the claim.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub references: Box<[DrugNativeReference]>,
        /// Population wording explicitly supplied separately.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub population: Option<Text>,
        /// Complete source-stated combination members, without local joins.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub combination: Box<[DrugIdentity]>,
    }
}
crate::serde_object::object_record! {
    /// A source indication retaining its full population and combination wording.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugIndicationClaim {
        /// Source drug identity.
        pub drug: DrugIdentity,
        /// The indication's wording, disease references, stage, references, population and combination.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub statement: DrugIndication,
        /// Publisher and source record from which the claim was taken.
        pub attribution: Attribution,
    }
}
