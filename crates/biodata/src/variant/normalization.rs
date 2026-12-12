//! A normalization service's statements about one HGVS description, as the service returns them.
use crate::SourceText;
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// What one normalization service, such as Mutalyzer or VariantValidator, states about an
    /// HGVS description: its normalized and corrected forms, mapping and version rows, and the
    /// transcripts the change fits. Nothing here is edited or chosen locally.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct HgvsNormalization {
        /// Source normalized description, without local edits.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub normalized: Option<SourceText>,
        /// Source corrected description, without local edits.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub corrected: Option<SourceText>,
        /// Mapping rows in native service order, labeled by their provider field.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub mappings: Box<[HgvsNormalizationField]>,
        /// Version fields exactly as returned; absent when the service states none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub version: Box<[HgvsNormalizationField]>,
        /// The description these statements resolve when it is not the one asked about: a
        /// transcript where VariantValidator found the given reference base.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub hgvs: Option<SourceText>,
        /// After the service reports a reference mismatch, the same change on the gene's other
        /// RefSeq transcripts where VariantValidator found the given reference base.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub fits: Box<[HgvsTranscriptFit]>,
    }
}
crate::serde_object::object_record! {
    /// One row of a normalization service's mapping or version output: the provider's field name
    /// or assembly label and its unchanged text.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct HgvsNormalizationField {
        /// Native field path or assembly label.
        pub field: SourceText,
        /// Unchanged source text, often an HGVS description.
        pub value: SourceText,
    }
}
crate::serde_object::object_record! {
    /// One transcript where VariantValidator found the given reference base, with its genomic
    /// description of the same change.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct HgvsTranscriptFit {
        /// VariantValidator's transcript description of the change.
        pub hgvs: SourceText,
        /// VariantValidator's genomic description on the requested assembly; transcripts with the
        /// same genomic description are one allele.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub genomic: Option<SourceText>,
    }
}

/// The body of one message a normalization service returns about an HGVS description, such as a
/// warning or error, unchanged with its whitespace; the service's category and code for the
/// message are held beside it by the consumer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct HgvsNormalizationMessage(Box<str>);
impl HgvsNormalizationMessage {
    /// Borrow the message as the service wrote it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl From<&str> for HgvsNormalizationMessage {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}
impl From<String> for HgvsNormalizationMessage {
    fn from(value: String) -> Self {
        Self(value.into_boxed_str())
    }
}
impl From<Box<str>> for HgvsNormalizationMessage {
    fn from(value: Box<str>) -> Self {
        Self(value)
    }
}
impl std::fmt::Display for HgvsNormalizationMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for HgvsNormalizationMessage {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "HgvsNormalizationMessage".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "The body of one message a normalization service returns about an HGVS description, unchanged with its whitespace."
        })
    }
}
