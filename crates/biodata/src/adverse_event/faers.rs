use super::ReportId;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// Independent overlapping report-level flags; no CTCAE or reaction-outcome conversion.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersSeriousness {
        /// Native death string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub death: Option<Box<str>>,
        /// Native lifethreatening string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub lifethreatening: Option<Box<str>>,
        /// Native hospitalization string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub hospitalization: Option<Box<str>>,
        /// Native disabling string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disabling: Option<Box<str>>,
        /// Native congenitalanomali string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub congenitalanomali: Option<Box<str>>,
        /// Native other string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub other: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Native patient age and independently supplied sex and weight fields.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersPatient {
        /// Native numeric age with the exact publisher unit code, when stated.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub age: Option<crate::WithUnit<crate::FiniteNumber, super::FaersAgeUnit>>,
        /// Native sex string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub sex: Option<Box<str>>,
        /// Native weight string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub weight: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Source reporter fields; qualification may be absent.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersReporter {
        /// Native qualification string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub qualification: Option<Box<str>>,
        /// Native country string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub country: Option<Box<str>>,
    }
}
/// Only the seven reviewed harmonized identifier collections; no administered-product inference.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
// Preserve Some([]) in retained native snapshots; consumer pages disclose counts and rows.
pub struct FaersIdentifiers {
    /// Ordered native unii strings; missing differs from empty.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub unii: Option<Box<[Box<str>]>>,
    /// Ordered native rxcui strings; missing differs from empty.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub rxcui: Option<Box<[Box<str>]>>,
    /// Ordered native product_ndc strings; missing differs from empty.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub product_ndc: Option<Box<[Box<str>]>>,
    /// Ordered native package_ndc strings; missing differs from empty.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub package_ndc: Option<Box<[Box<str>]>>,
    /// Ordered native spl_id strings; missing differs from empty.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub spl_id: Option<Box<[Box<str>]>>,
    /// Ordered native spl_set_id strings; missing differs from empty.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub spl_set_id: Option<Box<[Box<str>]>>,
    /// Ordered native application_number strings; missing differs from empty.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub application_number: Option<Box<[Box<str>]>>,
}
crate::serde_object::object_record! {
    /// One independent native drug row; no join to a reaction row.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersDrug {
        /// Source product name, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_name: Option<Box<str>>,
        /// Source role, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub role: Option<Box<str>>,
        /// Source indication, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub indication: Option<Box<str>>,
        /// Source administration route, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub administration_route: Option<Box<str>>,
        /// Source authorization number, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub authorization_number: Option<Box<str>>,
        /// Source batch number, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub batch_number: Option<Box<str>>,
        /// Source cumulative dose, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub cumulative_dose: Option<Box<str>>,
        /// Source cumulative dose unit, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub cumulative_dose_unit: Option<Box<str>>,
        /// Source dose form, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dose_form: Option<Box<str>>,
        /// Source dosage text, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dosage_text: Option<Box<str>>,
        /// Source end date, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub end_date: Option<Box<str>>,
        /// Source end date format, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub end_date_format: Option<Box<str>>,
        /// Source dose interval definition, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dose_interval_definition: Option<Box<str>>,
        /// Source dose interval unit number, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dose_interval_unit_number: Option<Box<str>>,
        /// Source readministration result, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub readministration_result: Option<Box<str>>,
        /// Source separate dose count, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub separate_dose_count: Option<Box<str>>,
        /// Source start date, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub start_date: Option<Box<str>>,
        /// Source start date format, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub start_date_format: Option<Box<str>>,
        /// Source structured dose, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub structured_dose: Option<Box<str>>,
        /// Source structured dose unit, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub structured_dose_unit: Option<Box<str>>,
        /// Source treatment duration, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub treatment_duration: Option<Box<str>>,
        /// Source treatment duration unit, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub treatment_duration_unit: Option<Box<str>>,
        /// Source action taken, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub action_taken: Option<Box<str>>,
        /// Source additional information, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub additional_information: Option<Box<str>>,
        /// Reviewed harmonized collections owned by this drug row.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub identifiers: Option<FaersIdentifiers>,
    }
}
crate::serde_object::object_record! {
    /// Native reaction term with separate vocabulary version and outcome.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersReaction {
        /// Native label without an invented CURIE.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub term: Option<crate::Concept>,
        /// Native vocabulary_version string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub vocabulary_version: Option<Box<str>>,
        /// Native outcome string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub outcome: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Neutral kept FAERS facts with independent ordered drug and reaction arrays.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersReport {
        /// Opaque published report identifier.
        pub report_id: ReportId,
        /// Source report version, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub report_version: Option<Box<str>>,
        /// Date first received, preserving the precision supplied by the publisher.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub received: Option<crate::PartialDate>,
        /// Native date text, including values without an unambiguous date.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub received_text: Option<Box<str>>,
        /// Source received format, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub received_format: Option<Box<str>>,
        /// Source receipt date, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub receipt_date: Option<Box<str>>,
        /// Source receipt date format, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub receipt_date_format: Option<Box<str>>,
        /// Source transmission date, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub transmission_date: Option<Box<str>>,
        /// Source transmission date format, retaining present empty text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub transmission_date_format: Option<Box<str>>,
        /// Native serious string, including a present empty value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub serious: Option<Box<str>>,
        /// Independent report-level native flags.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub seriousness: Option<FaersSeriousness>,
        /// Native patient fields.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub patient: Option<FaersPatient>,
        /// Native primary-source reporter fields.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reporter: Option<FaersReporter>,
        /// Complete ordered source drug array.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub drugs: Box<[FaersDrug]>,
        /// Complete ordered source reaction array.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub reactions: Box<[FaersReaction]>,
    }
}
