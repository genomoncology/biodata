//! What literature services state when they find papers: citation intents, variant candidates
//! and matching sentences.
use crate::{Error, License, Text, text_value};
#[cfg(feature = "serde")]
use serde::Serialize;
use std::{fmt, str::FromStr};

/// LitVar's identifier for one variant record: `litvar@` and the record's own key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LitVarId(Box<str>);
impl LitVarId {
    /// Borrow the identifier as LitVar writes it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl FromStr for LitVarId {
    type Err = Error;
    fn from_str(value: &str) -> Result<Self, Error> {
        let key = value
            .strip_prefix("litvar@")
            .ok_or(Error::ArticleIdInvalid)?;
        if key.is_empty()
            || key.trim_end() != key
            || value.chars().any(crate::text_control::unsafe_control)
            || value.chars().count() > Text::MAX_CHARS
        {
            return Err(Error::ArticleIdInvalid);
        }
        Ok(Self(value.into()))
    }
}
impl fmt::Display for LitVarId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
text_value!(
    LitVarId,
    "LitVarId",
    r"^litvar@(?![\s\S]*[\x00-\x1f\x7f-\x9f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069])[\s\S]*\S$",
    "LitVar's identifier for one variant record: litvar@ and the record's own key."
);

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
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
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
