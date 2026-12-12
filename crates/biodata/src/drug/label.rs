//! What a drug label states about its own layout: its headings and its recent major changes.
use crate::Text;
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One heading as the drug label prints it, numbering included.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugLabelHeading {
        /// The heading exactly as the label gives it, such as `6.2 Postmarketing Experience`, or the field name the publisher files the text under.
        pub heading: Text,
    }
}
crate::serde_object::object_record! {
    /// The label's own list of what changed lately and of the sections it holds.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugLabelOutline {
        /// Lines of the label's Recent Major Changes section, as published, in label order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub recent_major_changes: Box<[Text]>,
        /// Section headings from the label, as published, in label order; a search of the label may keep only the sections that matched.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub sections: Box<[Text]>,
    }
}
crate::serde_object::object_record! {
    /// Where a passage sits in a drug label: the subsection heading above it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugLabelPassage {
        /// The subsection heading above the passage, as the label's contents name it, such as `6.2 Postmarketing Experience`; absent when the label names none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub heading: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// The column headings and caption of the label table a matching row sits in, as the label
    /// gives them.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugLabelTableContext {
        /// Column headings from the same table, when preserved by the source.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub table_header: Option<Box<str>>,
        /// Caption from the same table, when preserved by the source.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub table_caption: Option<Box<str>>,
    }
}
crate::source_text_value::publisher_text!(
    DrugLabelWording(Box<str>),
    "Wording from a drug label section as the label prints it, whitespace included: a slice of \
     the section's text, or the words around a match with an ellipsis where a reader clipped them."
);
