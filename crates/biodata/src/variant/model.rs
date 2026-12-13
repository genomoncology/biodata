//! Source-qualified variant identity without disclosure policy.
use crate::{Allele, Build, Expression, ReferenceAssembly, SourceGeneRef, Text, VariantId};

/// One source's own expression, assembly and optional source-stated allele. A build never
/// disagrees with a GRCh37, GRCh38 or NCBI36 assembly the source states.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Representation {
    /// Source asserting this form.
    pub source: Text,
    /// Published notation kept unchanged.
    pub expression: Expression,
    /// Build the caller placed this form on; it matches a GRCh37 or GRCh38 stated assembly.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    build: Option<Build>,
    /// Assembly as the source names it, kept even when it is not a `Build`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    assembly: Option<ReferenceAssembly>,
    /// Source-supplied allele, without local equivalence inference.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub allele: Option<Allele>,
}

impl Representation {
    /// Refuse a build that disagrees with a known assembly the source states. An unknown
    /// stated assembly allows any build and never implies one.
    pub fn new(
        source: Text,
        expression: Expression,
        build: Option<Build>,
        assembly: Option<ReferenceAssembly>,
        allele: Option<Allele>,
    ) -> Result<Self, RepresentationError> {
        let assembly = Self::checked_assembly(build, assembly)?;
        Ok(Self {
            source,
            expression,
            build,
            assembly,
            allele,
        })
    }

    /// Build the caller placed this form on.
    pub fn build(&self) -> Option<Build> {
        self.build
    }

    /// Assembly as the source names it.
    pub fn assembly(&self) -> Option<&ReferenceAssembly> {
        self.assembly.as_ref()
    }

    /// Change the build and stated assembly together if they agree.
    pub fn set_placement(
        &mut self,
        build: Option<Build>,
        assembly: Option<ReferenceAssembly>,
    ) -> Result<(), RepresentationError> {
        let assembly = Self::checked_assembly(build, assembly)?;
        self.build = build;
        self.assembly = assembly;
        Ok(())
    }

    fn checked_assembly(
        build: Option<Build>,
        assembly: Option<ReferenceAssembly>,
    ) -> Result<Option<ReferenceAssembly>, RepresentationError> {
        let assembly = assembly.map(|assembly| match assembly {
            ReferenceAssembly::Unknown(text) => ReferenceAssembly::from(text.into_string()),
            known => known,
        });
        let stated = match assembly {
            Some(ReferenceAssembly::GRCh37) => Some(Build::GRCh37),
            Some(ReferenceAssembly::GRCh38) => Some(Build::GRCh38),
            Some(ReferenceAssembly::Ncbi36) => None,
            Some(ReferenceAssembly::Unknown(_)) | None => return Ok(assembly),
        };
        match build {
            Some(build) if Some(build) != stated => Err(RepresentationError),
            _ => Ok(assembly),
        }
    }
}

/// A representation's build disagreed with the assembly its source states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepresentationError;
impl RepresentationError {
    /// Stable refusal code.
    pub const fn code(self) -> &'static str {
        "representation.build.mismatch"
    }
}
impl std::fmt::Display for RepresentationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}
impl std::error::Error for RepresentationError {}

#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct RepresentationFields {
    source: Text,
    expression: Expression,
    build: Option<Build>,
    #[serde(default)]
    assembly: Option<ReferenceAssembly>,
    allele: Option<Allele>,
}

#[cfg(feature = "serde")]
impl TryFrom<RepresentationFields> for Representation {
    type Error = RepresentationError;
    fn try_from(fields: RepresentationFields) -> Result<Self, Self::Error> {
        Self::new(
            fields.source,
            fields.expression,
            fields.build,
            fields.assembly,
            fields.allele,
        )
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(Representation, RepresentationFields);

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
