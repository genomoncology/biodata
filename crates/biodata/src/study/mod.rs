//! Neutral study records preserve source metadata without I/O or clinical inference.
mod id;
use crate::{Pmid, Text};
pub use id::*;
mod rows;
pub use rows::*;
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// Compact source study identity; source codes and counts retain their own scope.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudyHeader {
        /// Exact case-sensitive source identity.
        pub study_id: StudyId,
        /// Title of the study in cBioPortal.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// cBioPortal namespace only; no ontology inference.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub cancer_type_id: Option<CbioportalCancerTypeId>,
        /// Total number of samples from cBioPortal's `allSampleCount`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub all_sample_count: Option<u64>,
        /// PubMed identifiers in the order supplied by cBioPortal, including any repetitions.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub pmids: Option<Box<[Pmid]>>,
        /// Citation text for a publication associated with the study.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub citation: Option<Box<str>>,
        /// Reference genome label on the study card, separate from assembly-qualified coordinates.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reference_genome: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Source-specific study card metadata; no inferred denominator or gene aggregate.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Study {
        /// Compact study identity and publication references.
        pub header: StudyHeader,
        /// Text describing the purpose and contents of the study.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Number of sequenced samples from cBioPortal's `sequencedSampleCount`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub sequenced_sample_count: Option<u64>,
        /// Number of samples reported for copy-number analysis from cBioPortal's `cnaSampleCount`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub cna_sample_count: Option<u64>,
        /// Count from cBioPortal's `structuralVariantCount`. The field does not establish whether the count is of variants or samples.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub structural_variant_count: Option<u64>,
        /// Count from cBioPortal's `treatmentCount` in the publisher's units. The count is not converted to a number of patients or samples.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub treatment_count: Option<u64>,
        /// Number of patients when reported by cBioPortal's `patientCount`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub patient_count: Option<u64>,
        /// Independent resource-scoped counts, never summed into study totals.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub resource_counts: Box<[StudyResourceCount]>,
        /// Date and time when the study was imported. cBioPortal's value does not specify a timezone.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub import_date: Option<StudyImportTime>,
        /// Access group names or codes recorded on the study card. These do not grant data reuse rights.
        pub groups: Box<str>,
        /// Whether the study card grants read access in cBioPortal. Read access does not establish reuse rights.
        pub read_permission: bool,
        /// Whether the study card marks the study as publicly accessible in cBioPortal.
        pub public_study: bool,
    }
}
crate::serde_object::object_record! {
    /// Counts and display metadata attached to one resource within a study.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudyResourceCount {
        /// cBioPortal identifier for the resource within the study.
        pub resource_id: StudyResourceId,
        /// Label used to display the resource in cBioPortal.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub display_name: Option<Box<str>>,
        /// Text explaining what the study resource contains.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Category assigned to the resource by cBioPortal, independent of the units of its counts.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub resource_type: Option<Text>,
        /// Source priority setting as text, with its original spelling.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub priority: Option<Text>,
        /// Whether cBioPortal opens this resource by default.
        pub open_by_default: bool,
        /// Exact resource study scope.
        pub cancer_study_identifier: StudyId,
        /// Number of samples counted within this resource alone.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub sample_count: Option<u64>,
        /// Number of patients counted within this resource alone.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub patient_count: Option<u64>,
    }
}
mod sections;
pub use sections::*;
