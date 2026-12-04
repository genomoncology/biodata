use super::{ReportDate, ReportId};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// Native device facts; administrative addresses are outside the reviewed projection.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct MaudeDevice {
        /// Source sequence, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub sequence: Option<Box<str>>,
        /// Source brand name, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub brand_name: Option<Box<str>>,
        /// Source generic name, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub generic_name: Option<Box<str>>,
        /// Source manufacturer, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub manufacturer: Option<Box<str>>,
        /// Source product code, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_code: Option<Box<str>>,
        /// Source model number, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub model_number: Option<Box<str>>,
        /// Source catalog number, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub catalog_number: Option<Box<str>>,
        /// Source udi di, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub udi_di: Option<Box<str>>,
        /// Source udi public, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub udi_public: Option<Box<str>>,
        /// Source lot number, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub lot_number: Option<Box<str>>,
        /// Source device operator, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device_operator: Option<Box<str>>,
        /// Source implant flag, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub implant_flag: Option<Box<str>>,
        /// Source implanted, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub implanted: Option<ReportDate>,
        /// Source removal flag, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub removal_flag: Option<Box<str>>,
        /// Source removed, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub removed: Option<ReportDate>,
        /// Source device age text, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device_age_text: Option<Box<str>>,
        /// Source expiration date, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub expiration_date: Option<ReportDate>,
        /// Source availability, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub availability: Option<Box<str>>,
        /// Source manufacturer evaluation, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub manufacturer_evaluation: Option<Box<str>>,
        /// Source device event id, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device_event_id: Option<Box<str>>,
        /// Source received, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub received: Option<ReportDate>,
        /// Source other id, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub other_id: Option<Box<str>>,
        /// Source combination product flag, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub combination_product_flag: Option<Box<str>>,
        /// Source third party service flag, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub third_party_service_flag: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// One unchanged native narrative; never truncate an oversized row.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct MaudeNarrative {
        /// Source narrative id, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub narrative_id: Option<Box<str>>,
        /// Source patient sequence, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub patient_sequence: Option<Box<str>>,
        /// Source kind code, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub kind_code: Option<Box<str>>,
        /// Source text, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub text: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Kept MAUDE facts; native count strings remain separate from array lengths.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct MaudeReport {
        /// Opaque native report key.
        pub report_id: ReportId,
        /// Source report number, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub report_number: Option<Box<str>>,
        /// Source event type, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub event_type: Option<Box<str>>,
        /// Source event date, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub event_date: Option<ReportDate>,
        /// Source received, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub received: Option<ReportDate>,
        /// Source report date, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub report_date: Option<ReportDate>,
        /// Source reported, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported: Option<ReportDate>,
        /// Source reported to fda, with the original text when the date cannot be checked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported_to_fda: Option<ReportDate>,
        /// Source reported device count, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported_device_count: Option<Box<str>>,
        /// Source reported patient count, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported_patient_count: Option<Box<str>>,
        /// Ordered native device array.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub devices: Box<[MaudeDevice]>,
        /// Ordered native narrative array, including an empty array.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub narrative: Box<[MaudeNarrative]>,
    }
}
