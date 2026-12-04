use super::{ReportDate, ReportId};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// Native device facts; administrative addresses are outside the reviewed projection.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct MaudeDevice {
        /// Device row sequence number as text from FDA MAUDE's `device_sequence_number`.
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
        /// Reported name of the device manufacturer from FDA MAUDE's `manufacturer_d_name`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub manufacturer: Option<Box<str>>,
        /// Reported device product code from FDA MAUDE's `device_report_product_code`.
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
        /// Reported implant date or year, or the supplied text if it cannot be parsed from FDA MAUDE's `implant_date_year`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub implanted: Option<ReportDate>,
        /// Flag associated with the reported removal date from FDA MAUDE's `date_removed_flag`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub removal_flag: Option<Box<str>>,
        /// Reported removal date or year, or the supplied text if it cannot be parsed from FDA MAUDE's `date_removed_year`.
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
        /// Reported device expiration date, or the supplied text if it cannot be parsed from FDA MAUDE's `expiration_date_of_device`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub expiration_date: Option<ReportDate>,
        /// Reported device availability as text from FDA MAUDE's `device_availability`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub availability: Option<Box<str>>,
        /// Reported indication of whether the manufacturer evaluated the device from FDA MAUDE's `device_evaluated_by_manufacturer`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub manufacturer_evaluation: Option<Box<str>>,
        /// Opaque identifier for the device event from FDA MAUDE's `device_event_key`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device_event_id: Option<Box<str>>,
        /// Date the device record was received, or the supplied text if it cannot be parsed from FDA MAUDE's `date_received`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub received: Option<ReportDate>,
        /// Other reported device identifier as text from FDA MAUDE's `other_id_number`.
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
        /// Flag indicating reported service by a third party from FDA MAUDE's `serviced_by_3rd_party_flag`.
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
        /// Opaque identifier for the narrative row from FDA MAUDE's `mdr_text_key`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub narrative_id: Option<Box<str>>,
        /// Sequence number of the patient row as text from FDA MAUDE's `patient_sequence_number`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub patient_sequence: Option<Box<str>>,
        /// Code for the kind of narrative text from FDA MAUDE's `text_type_code`.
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
        /// Opaque medical device report key from FDA MAUDE's `mdr_report_key`.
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
        /// Date the event occurred, or the supplied text if it cannot be parsed from FDA MAUDE's `date_of_event`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub event_date: Option<ReportDate>,
        /// Date the report was received, or the supplied text if it cannot be parsed from FDA MAUDE's `date_received`.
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
        /// Reported date, or the supplied text if it cannot be parsed from FDA MAUDE's `date_report`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported: Option<ReportDate>,
        /// Date reported to the FDA, or the supplied text if it cannot be parsed from FDA MAUDE's `date_report_to_fda`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported_to_fda: Option<ReportDate>,
        /// Reported number of devices in the event as text from FDA MAUDE's `number_devices_in_event`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported_device_count: Option<Box<str>>,
        /// Reported number of patients in the event as text from FDA MAUDE's `number_patients_in_event`.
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
