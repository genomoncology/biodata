//! What an article's publisher or archive states about its figures, files and copies.
use crate::{Markdown, SourceText, Text};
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
        /// The file's address as the archive's file list gives it, when a reader matched the
        /// file to that list; it is not fetched to state it.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub url: Option<SupplementUrl>,
    }
}

crate::source_text_value::publisher_text!(
    SupplementUrl(Text),
    "The address of a supplementary file as an archive's file list gives it, apart from \
     surrounding whitespace.",
    format = "uri"
);

crate::source_text_value::publisher_text!(
    SupplementCellText(Box<str>),
    "All or part of one cell's text in a supplementary file, as the file holds it."
);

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

crate::serde_object::object_record! {
    /// One sheet of a supplementary spreadsheet.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct SupplementSheet {
        /// The sheet's name in the workbook, or the reader's name for a text file's only sheet.
        pub name: Text,
        /// The sheet's last one-based row number, counting empty rows between filled ones.
        pub rows: u32,
    }
}

crate::serde_object::object_record! {
    /// One row of a supplementary spreadsheet, its cells in column order.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct SupplementSheetRow {
        /// Name of the sheet holding the row, when the row is given apart from its sheet.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub sheet: Option<Text>,
        /// The row's one-based number in its sheet.
        pub row: u32,
        /// The row's cells as the file holds them, empty cells before filled columns included;
        /// a reader that shows the row in pieces may leave them out.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub cells: Box<[SourceText]>,
    }
}
