//! Gene-disease curations as ClinGen and GenCC publish them, with no inferred validity.
use crate::{Curie, MondoId, PublisherDate, Term, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

fn clingen_sop(value: &str) -> bool {
    value.strip_prefix("SOP").is_some_and(|digits| {
        !digits.is_empty()
            && !digits.starts_with('0')
            && digits.bytes().all(|byte| byte.is_ascii_digit())
    })
}

crate::checked_id!(
    ClinGenSop,
    ClinGenSopInvalid,
    clingen_sop,
    "^SOP[1-9][0-9]*$",
    "ClinGen gene-disease clinical validity standard operating procedure version, such as SOP10."
);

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
        /// Inheritance pattern ClinGen states for the gene-disease pair, with its HPO code when known.
        pub mode_of_inheritance: Term,
        /// ClinGen standard operating procedure version used for the curation, such as SOP10.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub sop: Option<ClinGenSop>,
        /// ClinGen's validity classification, such as Definitive, with its code when known and nothing inferred.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Term>,
        /// Date of the classification. The day. A time in the file is left out.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification_date: Option<PublisherDate>,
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
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// Identifier of the disease, usually MONDO, as GenCC gives it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disease_id: Option<Curie>,
        /// Disease title GenCC gives.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disease: Option<Text>,
        /// Classification GenCC gives, such as Strong, with its GenCC code when known and nothing inferred.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Term>,
        /// Inheritance pattern GenCC gives, with its HPO code when known.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub mode_of_inheritance: Option<Term>,
        /// GenCC's identifier for the submitter.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submitter_id: Option<Curie>,
        /// Submitter title GenCC gives, such as the submitting laboratory or panel.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submitter: Option<Text>,
        /// Evaluation date from GenCC's `submitted_as_date`. The day. A time in the file is left out.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub evaluated_date: Option<PublisherDate>,
        /// Submission date from GenCC's `submitted_run_date`. The day. A time in the file is left out.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submitted_date: Option<PublisherDate>,
        /// Link to the submitter's public curation report from GenCC's `submitted_as_public_report_url`.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub report_url: Option<Text>,
    }
}
