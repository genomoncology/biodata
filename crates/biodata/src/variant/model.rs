//! Source-qualified variant identity without disclosure policy.
use crate::{Allele, Build, Expression, ReferenceAssembly, SourceGeneRef, Text, VariantId};

crate::serde_object::object_record! {
    /// One source's own expression, assembly and optional source-stated allele.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct Representation {
        /// Source asserting this form.
        pub source: Text,
        /// Published notation kept unchanged.
        pub expression: Expression,
        /// Assembly stated by the source.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub build: Option<Build>,
        /// Assembly as the source names it, kept even when it is not a `Build`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub assembly: Option<ReferenceAssembly>,
        /// Source-supplied allele, without local equivalence inference.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub allele: Option<Allele>,
    }
}

crate::serde_object::object_record! {
    /// Variant entity with source-stated identities, forms and genes.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct Variant {
        /// All source identifiers, without inferred aliases.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub ids: Box<[VariantId]>,
        /// Every source-qualified representation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub representations: Box<[Representation]>,
        /// Genes stated by the sources.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub genes: Box<[SourceGeneRef]>,
        /// Published notations that are not a checked `Expression`, kept as the sources wrote
        /// them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub unchecked_representations: Box<[UncheckedRepresentation]>,
    }
}

crate::serde_object::object_record! {
    /// One source's published notation that did not pass the `Expression` check.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct UncheckedRepresentation {
        /// Source asserting this form.
        pub source: Text,
        /// Published notation kept as written and never checked.
        pub notation: UncheckedNotation,
        /// Assembly as the source names it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub assembly: Option<ReferenceAssembly>,
    }
}

/// A published sequence notation kept exactly as the source wrote it. It was not checked:
/// it is not an `Expression` and carries no syntax, reference or edit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct UncheckedNotation(Box<str>);
impl UncheckedNotation {
    /// Borrow the notation as the source wrote it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl From<&str> for UncheckedNotation {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}
impl From<String> for UncheckedNotation {
    fn from(value: String) -> Self {
        Self(value.into_boxed_str())
    }
}
impl std::fmt::Display for UncheckedNotation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for UncheckedNotation {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "UncheckedNotation".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A published sequence notation kept exactly as the source wrote it; it was not checked and is not an Expression."
        })
    }
}
