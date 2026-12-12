//! OncoKB's gene-level statements: its gene type, highest levels, prose and transcripts, and the
//! narrative text of its replies.
use crate::{SourceText, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::canonical_enum! {
    /// OncoKB's stated gene classification.
    OncokbGeneType, SourceUnknown {
        /// OncoKB states both roles.
        OncogeneAndTsg => "ONCOGENE_AND_TSG",
        /// OncoKB states an oncogene.
        Oncogene => "ONCOGENE",
        /// OncoKB states a tumor suppressor.
        Tsg => "TSG",
        /// OncoKB states insufficient evidence.
        InsufficientEvidence => "INSUFFICIENT_EVIDENCE",
        /// OncoKB states neither role.
        Neither => "NEITHER",
    }
}
crate::serde_object::object_record! {
    /// OncoKB's short gene annotation: its gene type and highest levels.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct OncokbCard {
        /// OncoKB's gene classification in its own spelling, including one it adds later.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene_type: Option<SourceText>,
        /// Coded classification, given only for the five spellings OncoKB publishes today.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene_type_code: Option<OncokbGeneType>,
        /// Highest therapeutic sensitivity level OncoKB states for the gene, such as LEVEL_1.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub highest_sensitive_level: Option<Text>,
        /// Highest resistance level OncoKB states for the gene, such as LEVEL_R1.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub highest_resistance_level: Option<Text>,
        /// OncoKB data release the annotation comes from, when the release was confirmed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// The transcript OncoKB uses for a gene on one genome build.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct OncokbTranscript {
        /// Ensembl isoform OncoKB names, kept apart from HGNC's MANE transcript.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub isoform: Option<Text>,
        /// RefSeq transcript OncoKB names.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub refseq: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// OncoKB's whole gene summary and background, and its transcript on each build.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Oncokb {
        /// OncoKB data release the text comes from, when the release was confirmed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// OncoKB's whole gene summary.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub summary: Option<Text>,
        /// OncoKB's whole gene background prose.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub background: Option<Text>,
        /// Transcripts OncoKB names on GRCh37.
        pub grch37: OncokbTranscript,
        /// Transcripts OncoKB names on GRCh38.
        pub grch38: OncokbTranscript,
    }
}
crate::source_text_value::publisher_text!(
    OncokbText(Box<str>),
    "All or part of a narrative text field in an OncoKB reply, without trimming or rewriting."
);
