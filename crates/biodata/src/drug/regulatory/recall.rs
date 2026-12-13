//! FDA drug enforcement reports: recall headers and full recall records.
use crate::{DrugRecallNumber, PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::canonical_enum! {
    /// FDA's recall classification as published, with no local ranking.
    DrugRecallClassification, SourceUnknown {
        /// FDA's Class I.
        ClassI => "Class I",
        /// FDA's Class II.
        ClassII => "Class II",
        /// FDA's Class III.
        ClassIII => "Class III",
    }
}
crate::serde_object::object_record! {
    /// One FDA drug recall record's header, independent of its recall event.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugRecallHeader {
        /// Recall number FDA assigns.
        pub recall_number: DrugRecallNumber,
        /// FDA classification as published, without interpretation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Text>,
        /// Recall status as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub status: Option<Text>,
        /// Recalling firm as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub firm: Option<Text>,
        /// Product wording as published; harmonized names never enter this field.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_description: Option<Text>,
        /// Day the recall was initiated.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub initiated: Option<PublisherDate>,
        /// Day of the enforcement report.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported: Option<PublisherDate>,
    }
}
crate::serde_object::object_record! {
    /// One FDA drug recall record in full: its header and the report's reason, distribution and codes.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugRecall {
        /// The recall's header.
        pub header: DrugRecallHeader,
        /// Reason for recall as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reason: Option<Text>,
        /// Where the recalled product was distributed, in the firm's words as FDA publishes them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub distribution_pattern: Option<Text>,
        /// Product code information as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub code_info: Option<Text>,
        /// Whether the recall is voluntary or mandated, as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub voluntary_mandated: Option<Text>,
    }
}
