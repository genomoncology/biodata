//! What literature services state when they find papers: citation intents, variant candidates
//! and matching sentences.
use crate::{License, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::canonical_enum! {
    /// Reason a provider reports for one paper citing another.
    CitationIntent, SourceUnknown {
        /// Cites background information.
        Background => "background",
        /// Cites a reported result.
        Result => "result",
        /// Cites a method.
        Methodology => "methodology",
    }
}

crate::serde_object::object_record! {
    /// A variant a literature service offers for a search term, without a clinical ranking.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct LitVarCandidate {
        /// Reference SNP identifier the service links to the variant.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub rsid: Option<Text>,
        /// Gene symbols the service links to the variant.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub gene: Box<[Text]>,
        /// The service's name for the variant.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub name: Option<Text>,
        /// Number of publications the service links to the variant.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub count: Option<u64>,
    }
}

crate::serde_object::object_record! {
    /// A sentence a search service found resembling a query, without a claim of relevance.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleSentence {
        /// License the paper's own record states for its text.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub license: Option<License>,
        /// The paper section the sentence comes from.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub section: Option<Text>,
        /// The sentence text.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub text: Option<Text>,
    }
}
