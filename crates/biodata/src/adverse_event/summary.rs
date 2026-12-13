//! Report identity lines and count buckets that FDA publishes beside its full reports.
use super::{FaersSerious, ReportId};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One report's identity line as FDA FAERS or FDA MAUDE publishes it: the report identifier,
    /// version, seriousness, event type and first receipt date, without the report's rows.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AdverseEventReportSummary {
        /// Opaque report identifier from FDA FAERS's `safetyreportid` or FDA MAUDE's `mdr_report_key`.
        pub id: ReportId,
        /// FDA FAERS only: report version as text from `safetyreportversion`; a present empty value stays present.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Box<str>>,
        /// FDA FAERS only: the report-level `serious` code and its published meaning.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub serious: Option<FaersSerious>,
        /// FDA MAUDE only: event type as text from `event_type`; a present empty value stays present.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub event_type: Option<Box<str>>,
        /// First receipt date as the unchanged text from FDA FAERS's `receivedate` or FDA MAUDE's `date_received`; a present empty value stays present.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub first_received: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// One reaction term and its report count from an FDA FAERS count reply; reports, not people.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersReactionCount {
        /// Exact MedDRA reaction term from the count reply's `term`, without normalization or inferred drug association.
        pub term: crate::Text,
        /// Number of matching reports that contain this term, from the count reply's `count`; not exposed people.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: u64,
    }
}
