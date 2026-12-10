//! Gene-disease curations as ClinGen and GenCC publish them, with no inferred validity.
use crate::{MondoId, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One published ClinGen gene-disease validity record.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinGenValidity {
        /// Disease named in ClinGen's record, in its words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disease: Option<Text>,
        /// MONDO identifier of the disease in ClinGen's record.
        pub mondo_id: MondoId,
        /// Inheritance pattern ClinGen states for the gene-disease pair.
        pub mode_of_inheritance: Text,
        /// ClinGen's validity classification, such as Definitive, with nothing inferred.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Text>,
        /// Date of the classification, spelled as ClinGen spells it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification_date: Option<Text>,
        /// ClinGen expert panel that made the classification.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub expert_panel: Option<Text>,
        /// Link to ClinGen's curation report.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub report_url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One GenCC submission from one submitter; no clinical validity is inferred.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GenccSubmission {
        /// GenCC's identifier for the submission.
        pub id: Text,
        /// GenCC's version of the submission.
        pub version: Text,
        /// Identifier of the disease, usually MONDO, as GenCC gives it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disease_id: Option<Text>,
        /// Disease title GenCC gives.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disease: Option<Text>,
        /// GenCC's identifier for the classification.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification_id: Option<Text>,
        /// Classification title GenCC gives, such as Strong, with nothing inferred.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Text>,
        /// GenCC's identifier for the inheritance pattern.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub mode_of_inheritance_id: Option<Text>,
        /// Inheritance pattern title GenCC gives.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub mode_of_inheritance: Option<Text>,
        /// GenCC's identifier for the submitter.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submitter_id: Option<Text>,
        /// Submitter title GenCC gives, such as the submitting laboratory or panel.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submitter: Option<Text>,
        /// Evaluation date from GenCC's `submitted_as_date`, spelled as GenCC spells it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub evaluated_date: Option<Text>,
        /// Submission date from GenCC's `submitted_run_date`, spelled as GenCC spells it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submitted_date: Option<Text>,
    }
}
