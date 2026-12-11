//! What an article's publisher or archive states about its figures, files and copies.
use crate::{Markdown, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// A figure's label and caption, in document order.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FigureCaption {
        /// The figure's label, such as "Figure 1".
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub label: Option<Text>,
        /// The figure's caption.
        pub caption: Markdown,
    }
}

crate::canonical_enum! {
    /// Format of a supplementary file, from its declared media type or else its file suffix.
    SupplementFileKind, SourceUnknown {
        /// Excel workbook.
        Xlsx => "xlsx",
        /// Comma-separated text.
        Csv => "csv",
        /// Tab-separated text.
        Tsv => "tsv",
        /// Plain text lines.
        Txt => "txt",
        /// PDF document.
        Pdf => "pdf",
        /// Any other format.
        Other => "other",
    }
}

crate::serde_object::object_record! {
    /// A supplementary file an article declares and its archive holds.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct SupplementFile {
        /// Exact file name in the archive.
        pub name: Text,
        /// The file's format.
        pub kind: SupplementFileKind,
        /// The file's label, when the article gives one.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub label: Option<Text>,
        /// The file's caption, when the article gives one.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub caption: Option<Markdown>,
    }
}

crate::serde_object::object_record! {
    /// Which copy of an article a PubMed Central Open Access record holds.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PmcRecordVersion {
        /// The record's processing version, which orders PMC's reprocessing and is not a
        /// publication date.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub processing_version: Option<u32>,
        /// Whether the record holds the author's accepted manuscript.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub manuscript: Option<bool>,
    }
}
