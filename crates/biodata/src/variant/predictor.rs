//! Source-owned measurements and component provenance, without score interpretation.
use crate::{Attribution, FiniteNumber, Text, VariantRef};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One unmodified source score, never a locally blended assessment.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PredictorScore {
        /// Source gene qualifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene: Option<crate::SourceGeneRef>,
        /// Source transcript qualifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub transcript: Option<crate::TranscriptId>,
        /// UniProt entry or isoform that the source scored, which numbers a protein change. Absent when the source states none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub protein: Option<crate::UniProtIsoform>,
        /// Exact source-qualified subject.
        pub subject: VariantRef,
        /// Published component field path.
        pub method: Text,
        /// Source number, including zero.
        pub score: FiniteNumber,
        /// Source label without code expansion or interpretation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// Source-owned record and dataset release.
        pub attribution: Attribution,
    }
}

crate::serde_object::object_record! {
    /// The values a source gives under one context field path, kept unchanged and unaligned.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PredictorContext {
        /// The source's field path.
        pub field: Text,
        /// Every value under the field, in the source's array order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub values: Box<[Text]>,
    }
}
crate::source_text_value::publisher_text!(
    VariantComponentNote(Text),
    "A caveat an aggregator such as MyVariant states about one component's snapshot, as it words \
     it apart from surrounding whitespace."
);
