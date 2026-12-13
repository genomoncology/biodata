use super::{StudyBlobSha, StudyId, StudyProfileId, StudySampleListId};
use crate::Text;
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// Molecular profile reference with exact study membership.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudyProfile {
        /// Identifier assigned to the molecular profile by cBioPortal.
        pub molecular_profile_id: StudyProfileId,
        /// Identifier of the cBioPortal study that owns the profile.
        pub study_id: StudyId,
        /// Extensible source alteration-type label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub molecular_alteration_type: Option<Text>,
        /// Label for the kind of values in the molecular profile.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub datatype: Option<Text>,
        /// Source profile name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Box<str>>,
        /// Text describing the measurements included in this molecular profile.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Assay type named for a generic assay profile.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub generic_assay_type: Option<Text>,
        /// Whether the profile is marked as holding patient-level data in cBioPortal.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub patient_level: Option<bool>,
        /// Whether cBioPortal shows the molecular profile on the analysis tab.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub show_profile_in_analysis_tab: Option<bool>,
    }
}
crate::serde_object::object_record! {
    /// Sample-list metadata without a representation for member sample IDs.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudySampleList {
        /// Identifier assigned to this sample list by cBioPortal.
        pub sample_list_id: StudySampleListId,
        /// Identifier of the study that owns the sample list.
        pub study_id: StudyId,
        /// Category that cBioPortal assigned to the sample list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub category: Option<Text>,
        /// Name used to display the sample list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Box<str>>,
        /// Text explaining which samples the list covers.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Number of samples reported for the list from cBioPortal's `sampleCount`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub sample_count: Option<u64>,
    }
}
crate::wire_enum! {
    /// GitHub's type of entry in a repository contents response.
    StudyFileKind {
        /// Repository file; size counts blob bytes, including any LFS pointer.
        File => "file",
        /// Repository directory; no data download is implied.
        Directory => "dir"
    }
}
crate::serde_object::object_record! {
    /// Publisher file reference; repository blob bytes never mean data-content bytes.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudyFile {
        /// Name of the file or directory in GitHub.
        pub name: Text,
        /// Path of the entry relative to the repository root.
        pub path: Text,
        /// Publisher browser link.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub html_url: Text,
        /// URL for downloading the file contents, when present.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub download_url: Option<Text>,
        /// Repository blob or tree revision, not a data-content checksum.
        pub sha: StudyBlobSha,
        /// GitHub size in repository blob bytes; LFS content size is unknown.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub repository_blob_size: u64,
        /// Whether the GitHub contents entry is a file, directory or other reported kind.
        pub kind: StudyFileKind,
    }
}
