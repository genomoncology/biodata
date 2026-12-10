use super::{ReportDate, ReportId};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One device entry with its identifiers and details about use, removal and evaluation.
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
        /// Trade or proprietary name of the device.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub brand_name: Option<Box<str>>,
        /// Common name of the device as recorded by the reporter.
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
        /// Manufacturer's model designation for the device.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub model_number: Option<Box<str>>,
        /// Catalog number for ordering or identifying the device.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub catalog_number: Option<Box<str>>,
        /// Device identifier portion of the Unique Device Identifier, from FDA MAUDE's `udi_di`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub udi_di: Option<Box<str>>,
        /// Public Unique Device Identifier text from FDA MAUDE's `udi_public`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub udi_public: Option<Box<str>>,
        /// Lot or batch number of the device.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub lot_number: Option<Box<str>>,
        /// Reporter's code for who operated the device.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device_operator: Option<Box<str>>,
        /// Reported flag for whether the device was implanted.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub implant_flag: Option<Box<str>>,
        /// Reported implant date or year from FDA MAUDE's `implant_date_year`. If parsing fails, this holds the supplied text.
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
        /// Reported removal date or year from FDA MAUDE's `date_removed_year`. If parsing fails, this holds the supplied text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub removed: Option<ReportDate>,
        /// Device age as supplied, including any unit written in the text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device_age_text: Option<Box<str>>,
        /// Reported device expiration date from FDA MAUDE's `expiration_date_of_device`. If parsing fails, this holds the supplied text.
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
        /// Date the device record was received from FDA MAUDE's `date_received`. If parsing fails, this holds the supplied text.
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
        /// Indicates whether the reporter identified it as a combination product.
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
    /// Complete narrative entry with the narrative kind and patient sequence when supplied.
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
        /// Narrative supplied for this event, including an empty string.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub text: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Report-level MAUDE facts and reported counts without the device and narrative entries, so a summary can hold them alone.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct MaudeReportHead {
        /// Opaque medical device report key from FDA MAUDE's `mdr_report_key`.
        pub report_id: ReportId,
        /// Number assigned to the medical device report by its submitter.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub report_number: Option<Box<str>>,
        /// Reporter's event category, such as injury or malfunction.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub event_type: Option<Box<str>>,
        /// Date the event occurred from FDA MAUDE's `date_of_event`. If parsing fails, this holds the supplied text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub event_date: Option<ReportDate>,
        /// Date the report was received from FDA MAUDE's `date_received`. If parsing fails, this holds the supplied text.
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
        /// Reported date from FDA MAUDE's `date_report`. If parsing fails, this holds the supplied text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported: Option<ReportDate>,
        /// Date reported to the FDA from FDA MAUDE's `date_report_to_fda`. If parsing fails, this holds the supplied text.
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
    }
}
crate::serde_object::object_record! {
    /// One medical device event report with separate reported counts and lists of device and narrative entries.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct MaudeReport {
        /// Report-level facts: identity, event type, dates and reported counts.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub head: MaudeReportHead,
        /// Device entries in the order the report supplied them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub devices: Box<[MaudeDevice]>,
        /// Narrative entries in the order supplied. The list can be empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub narrative: Box<[MaudeNarrative]>,
    }
}
