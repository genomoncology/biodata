//! What an article's full-text record states in its body: its title and identifiers, its
//! sections, tables and paragraphs, and the entries of its reference list.
use crate::{Doi, Markdown, Pmid, SourceIdentifier, SourceText, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// The title and identifiers an article's own full-text record states in its front matter.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleFrontMatter {
        /// The article's title as its full-text record gives it.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub title: Option<Text>,
        /// Each article identifier in record order, with the identifier type the record names.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub identifiers: Box<[SourceIdentifier<Text>]>,
    }
}

crate::serde_object::object_record! {
    /// One entry of an article's reference list, with the identifiers the entry itself states.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleReference {
        /// The article's own label for the entry, which its in-text citations point to.
        pub id: Text,
        /// PubMed identifier the entry states for the cited work.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub pmid: Option<Pmid>,
        /// Digital Object Identifier the entry states for the cited work.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub doi: Option<Doi>,
    }
}

crate::serde_object::object_record! {
    /// One paragraph of an article's body, with the reference list entries it cites.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleParagraph {
        /// The paragraph's words with their inline markup written as Markdown; empty when the
        /// paragraph holds no text.
        pub markdown: SourceText,
        /// Labels of the reference list entries the paragraph cites, in the order it first cites
        /// them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub references: Box<[Text]>,
    }
}

crate::serde_object::object_record! {
    /// One block of an article's body in reading order: a paragraph, list, figure caption,
    /// section title or table row.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleBodyBlock {
        /// The block's words without markup, as a search reads them.
        pub plain: SourceText,
        /// The block's words with their markup written as Markdown; a table row is one Markdown
        /// table line.
        pub markdown: SourceText,
        /// Labels of the reference list entries the block cites, in the order it first cites them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub references: Box<[Text]>,
        /// The paragraphs the block holds, nested list paragraphs included.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub paragraphs: Box<[ArticleParagraph]>,
    }
}

crate::canonical_enum! {
    /// Whether a part of an article's body is one of its sections or one of its tables.
    ArticleBodyPartKind, SourceUnknown {
        /// A section of the body.
        Section => "section",
        /// A table with its caption and rows.
        Table => "table",
    }
}

crate::serde_object::object_record! {
    /// A section or table of an article's body as an outline lists it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleBodyPart {
        /// The section's title or the table's label, as the article writes it.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub title: Option<Text>,
        /// Whether the part is a section or a table.
        pub kind: ArticleBodyPartKind,
    }
}

crate::serde_object::object_record! {
    /// What a reader needs to place text from an article's body: the headings above it and, for a
    /// table, its caption and column headings.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleBodyContext {
        /// Titles of the sections that hold the text, outermost first.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub heading_path: Box<[Text]>,
        /// A table's label, caption and column headings, written as Markdown.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub table_heading: Option<SourceText>,
    }
}

crate::serde_object::object_record! {
    /// A run of an article's body text with the titles of the sections that hold it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleBodyExcerpt {
        /// The body text with its markup written as Markdown.
        pub markdown: Markdown,
        /// Titles of the sections that hold the text, outermost first.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub heading_path: Box<[Text]>,
    }
}
