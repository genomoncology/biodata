//! What citation indexes and archives state about a paper on a list of papers: how one paper
//! cites another, the passages that carry the citation, and the paper's open-access standing.
use super::CitationIntent;
use crate::{License, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
use std::fmt;

crate::serde_object::object_record! {
    /// How a citation index classifies one paper citing another.
    #[derive(Clone, Debug, PartialEq, Eq, Default)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CitationClassification {
        /// Reasons the index gives for the citation, in its order; absent means it reported none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub intents: Option<Box<[CitationIntent]>>,
        /// Reasons the index gives that are not a listed intent, as it spells them, in its order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub unlisted_intents: Box<[Text]>,
        /// Whether the index marks the citation as influential; absent is not false.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub influential: Option<bool>,
    }
}

/// A passage of a citing paper that carries a citation, unchanged as a citation index supplies it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct CitationContext(Box<str>);

impl CitationContext {
    /// Borrow the passage as supplied.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl From<&str> for CitationContext {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}
impl From<String> for CitationContext {
    fn from(value: String) -> Self {
        Self(value.into_boxed_str())
    }
}
impl fmt::Display for CitationContext {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for CitationContext {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "CitationContext".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A passage of a citing paper that carries a citation, unchanged as a citation index supplies it."
        })
    }
}

crate::serde_object::object_record! {
    /// What an archive states about a paper's access: its open-access flag and the license it names.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleAccess {
        /// Whether the archive counts the paper as open access; archives define this differently,
        /// and it is not a license.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub open_access: Option<bool>,
        /// License the archive states for the paper, even when it does not count it as open access.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub license: Option<License>,
    }
}
