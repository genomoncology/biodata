//! Free source text keeps whitespace and empty values exactly as supplied.
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Unchanged free source text, including empty values and surrounding whitespace.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transparent))]
pub struct SourceText(Box<str>);

impl SourceText {
    /// Borrow the unchanged source value.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn into_string(self) -> String {
        self.0.into_string()
    }
}
impl From<String> for SourceText {
    fn from(value: String) -> Self {
        Self(value.into_boxed_str())
    }
}
impl From<&str> for SourceText {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}
impl std::fmt::Display for SourceText {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Declare a named publisher text value whose JSON is the bare string it holds, so a field that
/// held the string keeps its JSON when it holds the value. `Box<str>` keeps the text exactly as
/// supplied, empty or not; `Text` holds checked, trimmed, nonempty text. The description is both
/// the type's documentation and its schema description.
macro_rules! publisher_text {
    ($name:ident(Box<str>), $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(transparent))]
        pub struct $name(Box<str>);
        impl $name {
            /// Borrow the text as supplied.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.into())
            }
        }
        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value.into_boxed_str())
            }
        }
        impl From<Box<str>> for $name {
            fn from(value: Box<str>) -> Self {
                Self(value)
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
        #[cfg(feature = "schema")]
        impl schemars::JsonSchema for $name {
            fn schema_name() -> std::borrow::Cow<'static, str> {
                stringify!($name).into()
            }
            fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
                schemars::json_schema!({ "type": "string", "description": $description })
            }
        }
    };
    ($name:ident(Text), $description:literal $(, format = $format:literal)?) => {
        #[doc = $description]
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(transparent))]
        pub struct $name(crate::Text);
        impl $name {
            /// Borrow the text as supplied, apart from surrounding whitespace.
            pub fn as_str(&self) -> &str {
                self.0.as_str()
            }
            /// The value as checked text.
            pub fn text(&self) -> &crate::Text {
                &self.0
            }
        }
        impl From<crate::Text> for $name {
            fn from(value: crate::Text) -> Self {
                Self(value)
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
        #[cfg(feature = "schema")]
        impl schemars::JsonSchema for $name {
            fn schema_name() -> std::borrow::Cow<'static, str> {
                stringify!($name).into()
            }
            fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
                let mut schema = <crate::Text as schemars::JsonSchema>::json_schema(generator);
                schema.insert("description".into(), $description.into());
                $(schema.insert("format".into(), $format.into());)?
                schema
            }
        }
    };
}
pub(crate) use publisher_text;

publisher_text!(
    DocumentText(Box<str>),
    "Text read from a published document such as a PDF, verbatim and in document order: the \
     whole text or a passage of it."
);
