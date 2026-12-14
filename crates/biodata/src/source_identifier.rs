use crate::Text;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

crate::serde_object::object_record! {
    custom
    /// Identifier paired with its issuing authority. The unknown namespace means no authority was stated.
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(rename = "SourceIdentifier_{T}", extend("x-identifier" = true)))]
    #[cfg_attr(
        feature = "serde",
        serde(bound(
            serialize = "T: serde::Serialize + crate::safe_integer::SafeInteger",
            deserialize = "T: serde::Deserialize<'de> + crate::safe_integer::SafeInteger"
        ))
    )]
    pub struct SourceIdentifier<T: crate::safe_integer::SafeInteger> {
        /// Issuing authority as written. The literal unknown represents an unstated authority.
        pub namespace: SourceIdentifierNamespace,
        /// Identifier as supplied, preserving its scalar type and precision; a numeric
        /// identifier stays within the safe integer range.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub id: T,
    }
}

impl<T> SourceIdentifier<T> {
    /// Store an identifier with its stated authority without rewriting it.
    pub fn new(namespace: Text, id: T) -> Self {
        Self {
            namespace: namespace.into(),
            id,
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Display for SourceIdentifier<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.namespace.as_deref() {
            Some(namespace) => write!(f, "{namespace}:{}", self.id),
            None => write!(f, "unknown:{}", self.id),
        }
    }
}

/// A source-stated authority or an explicit unknown authority, represented by the string unknown.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Text"))]
pub enum SourceIdentifierNamespace {
    /// The complete authority spelling supplied for this identifier.
    Stated(Text),
    /// The source supplied no authority; serialize unknown rather than omit the property.
    Unknown,
}
impl SourceIdentifierNamespace {
    /// Borrow the name of the issuing authority, when stated.
    pub fn as_deref(&self) -> Option<&str> {
        match self {
            Self::Stated(value) => Some(value.as_str()),
            Self::Unknown => None,
        }
    }
}
impl From<Text> for SourceIdentifierNamespace {
    fn from(value: Text) -> Self {
        if value.as_str() == "unknown" {
            Self::Unknown
        } else {
            Self::Stated(value)
        }
    }
}
impl From<Option<Text>> for SourceIdentifierNamespace {
    fn from(value: Option<Text>) -> Self {
        value.map_or(Self::Unknown, Self::from)
    }
}

#[cfg(feature = "serde")]
impl Serialize for SourceIdentifierNamespace {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_deref().unwrap_or("unknown"))
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for SourceIdentifierNamespace {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Text::deserialize(deserializer).map(Self::from)
    }
}
