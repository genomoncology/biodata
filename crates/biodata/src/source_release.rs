//! A publisher's database release, which any source can state.
use crate::{PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// A publisher's database release number and date, apart from record data and retrieval time.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct SourceRelease {
        /// Publisher's database release number, such as 50.0.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// Date the publisher released that database version.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub updated: Option<PublisherDate>,
    }
}

/// A release date or month exactly as the publisher writes it, such as `2026-11-30` or
/// `November 2026`; an unfamiliar form is kept as text, never refused or reformatted.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SourceReleaseDate(Box<str>);
impl SourceReleaseDate {
    /// Borrow the date as the publisher wrote it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl From<&str> for SourceReleaseDate {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}
impl From<String> for SourceReleaseDate {
    fn from(value: String) -> Self {
        Self(value.into_boxed_str())
    }
}
impl From<Box<str>> for SourceReleaseDate {
    fn from(value: Box<str>) -> Self {
        Self(value)
    }
}
impl std::fmt::Display for SourceReleaseDate {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for SourceReleaseDate {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "SourceReleaseDate".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A release date or month exactly as the publisher writes it; an unfamiliar form is kept as text."
        })
    }
}

/// A release version a publisher or registry states, such as `2026-11` or `v4.1`, kept as written
/// apart from surrounding whitespace.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SourceReleaseVersion(Text);
impl SourceReleaseVersion {
    /// Borrow the version as written.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
    /// The version as checked text.
    pub fn text(&self) -> &Text {
        &self.0
    }
}
impl From<Text> for SourceReleaseVersion {
    fn from(value: Text) -> Self {
        Self(value)
    }
}
impl std::fmt::Display for SourceReleaseVersion {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for SourceReleaseVersion {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "SourceReleaseVersion".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = <Text as schemars::JsonSchema>::json_schema(generator);
        schema.insert(
            "description".into(),
            "A release version a publisher or registry states, kept as written apart from surrounding whitespace."
                .into(),
        );
        schema
    }
}
