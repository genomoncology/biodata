//! Registry publication and posted-document metadata, without interpretation.
use crate::{License, Pmid, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// An unchanged registry reference in source order.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialReference {
        /// Registry-supplied PubMed identity, when present.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub pmid: Option<Pmid>,
        /// Registry category for why the citation is attached to the study.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<TrialReferenceKind>,
        /// Reference category outside the listed kinds, kept as the registry wrote it while kind
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_kind: Option<Box<str>>,
        /// Complete bibliographic citation as supplied by the registry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub citation: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// A posted source document; a URL never comes from caller-supplied filename text.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialDocument {
        /// Exact advertised portable source filename.
        pub filename: Text,
        /// Fixed registry CDN URL for this manifest entry.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Text,
        /// Abbreviation for the kind of document attached to the study.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<Box<str>>,
        /// Document title displayed by the trial registry, when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub label: Option<Box<str>>,
        /// Source document date.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub date: Option<crate::PublisherDate>,
        /// Original upload timestamp, without guessing a timezone.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub uploaded: Option<crate::TrialUploadTime>,
        /// Source byte count, when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub size: Option<u64>,
        /// Source says this contains a protocol.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub has_protocol: Option<bool>,
        /// Source says this contains a statistical analysis plan.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub has_sap: Option<bool>,
        /// Source says this contains an informed consent form.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub has_icf: Option<bool>,
        /// No blanket reuse license is inferred from registry availability.
        pub license: License,
    }
}

crate::wire_enum! {
    /// ClinicalTrials.gov's classification of a study citation, such as background or results.
    TrialReferenceKind {
        /// Registry background reference.
        Background => "BACKGROUND",
        /// Registry result reference.
        Result => "RESULT",
        /// Registry derived reference.
        Derived => "DERIVED",
    }
}

crate::serde_object::object_record! {
    /// What a posted trial document prints on its cover, read from the document itself rather
    /// than the registry's manifest; it sits beside the `TrialDocument` it was read from.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialDocumentCover {
        /// Protocol or plan version printed on the PDF cover, as printed; absent when the cover
        /// states none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Box<str>>,
    }
}
