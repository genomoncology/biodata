//! Owned VCF site values without input framing or float conversion.
use crate::{Contig, Position1, Sequence};

/// One VCF alternate in source order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alternate {
    /// Literal bases.
    Sequence(Sequence),
    /// Spanning deletion marker.
    Star,
    /// Angle-bracket symbolic allele.
    Symbolic(Box<str>),
    /// Breakend notation retained verbatim.
    Breakend(Box<str>),
    /// Missing alternate marker.
    Missing,
}

/// A VCF site's typed fields, independent of the raw source line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    /// Source CHROM spelling.
    chromosome: Contig,
    /// One-based POS.
    position: Position1,
    /// Source ID, absent for the dot marker.
    id: Option<Box<str>>,
    /// Padded source REF.
    reference: Sequence,
    /// Source ALTs in order.
    alternates: Box<[Alternate]>,
}

/// A VCF site field violates its value contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteError {
    /// REF must hold at least one base.
    EmptyReference,
    /// ALT does not name a supported VCF value.
    InvalidAlternate,
}
impl SiteError {
    /// Stable refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::EmptyReference => "vcf.reference.empty",
            Self::InvalidAlternate => "vcf.alternate.invalid",
        }
    }
}
impl std::fmt::Display for SiteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}
impl std::error::Error for SiteError {}
impl Alternate {
    /// Parse one VCF ALT field without changing its spelling.
    pub fn parse(text: &str) -> Result<Self, SiteError> {
        match text {
            "." => Ok(Self::Missing),
            "*" => Ok(Self::Star),
            _ if text.starts_with('<') && text.ends_with('>') && text.len() > 2 => {
                Ok(Self::Symbolic(text.into()))
            }
            _ if text.contains('[') || text.contains(']') => Ok(Self::Breakend(text.into())),
            _ => text
                .parse::<Sequence>()
                .ok()
                .filter(|sequence| !sequence.is_empty())
                .map(Self::Sequence)
                .ok_or(SiteError::InvalidAlternate),
        }
    }
    fn is_valid(&self) -> bool {
        match self {
            Self::Sequence(sequence) => !sequence.is_empty(),
            Self::Star | Self::Missing => true,
            Self::Symbolic(text) => matches!(Self::parse(text), Ok(Self::Symbolic(_))),
            Self::Breakend(text) => matches!(Self::parse(text), Ok(Self::Breakend(_))),
        }
    }
}
impl Site {
    /// Construct a site with a padded REF and ordered ALT values.
    pub fn new(
        chromosome: Contig,
        position: Position1,
        id: Option<Box<str>>,
        reference: Sequence,
        alternates: impl Into<Box<[Alternate]>>,
    ) -> Result<Self, SiteError> {
        if reference.is_empty() {
            return Err(SiteError::EmptyReference);
        }
        let alternates = alternates.into();
        if !alternates.iter().all(Alternate::is_valid) {
            return Err(SiteError::InvalidAlternate);
        }
        Ok(Self {
            chromosome,
            position,
            id,
            reference,
            alternates,
        })
    }
    /// Source CHROM spelling.
    pub fn chromosome(&self) -> &Contig {
        &self.chromosome
    }
    /// One-based POS.
    pub fn position(&self) -> Position1 {
        self.position
    }
    /// Source ID, absent for the dot marker.
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }
    /// Padded REF bases.
    pub fn reference(&self) -> &Sequence {
        &self.reference
    }
    /// Ordered source ALTs.
    pub fn alternates(&self) -> &[Alternate] {
        &self.alternates
    }
}

impl std::fmt::Display for Alternate {
    /// The ALT spelling, as VCF writes it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sequence(sequence) => sequence.fmt(f),
            Self::Star => f.write_str("*"),
            Self::Symbolic(text) | Self::Breakend(text) => f.write_str(text),
            Self::Missing => f.write_str("."),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Alternate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Alternate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <String as serde::Deserialize>::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Site {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut site = serializer.serialize_struct("Site", 4 + usize::from(self.id.is_some()))?;
        site.serialize_field("chromosome", &self.chromosome)?;
        site.serialize_field("position", &self.position)?;
        if let Some(id) = &self.id {
            site.serialize_field("id", id)?;
        } else {
            site.skip_field("id")?;
        }
        site.serialize_field("reference", &self.reference)?;
        site.serialize_field("alternates", &self.alternates)?;
        site.end()
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteFields {
    chromosome: Contig,
    position: Position1,
    #[serde(default)]
    id: Option<Box<str>>,
    reference: Sequence,
    alternates: Box<[Alternate]>,
}
#[cfg(feature = "serde")]
impl TryFrom<SiteFields> for Site {
    type Error = SiteError;
    fn try_from(value: SiteFields) -> Result<Self, Self::Error> {
        Self::new(
            value.chromosome,
            value.position,
            value.id,
            value.reference,
            value.alternates,
        )
    }
}
#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(Site, SiteFields);

#[cfg(feature = "schema")]
impl schemars::JsonSchema for Alternate {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "VcfAlternate".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
          "description": "One VCF ALT value as VCF spells it: bases, *, ., an angle-bracket symbolic allele or a breakend.",
          "minLength": 1,
          "type": "string"
        })
    }
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for Site {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "VcfSite".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let _ = generator.subschema_for::<Contig>();
        let _ = generator.subschema_for::<Position1>();
        let _ = generator.subschema_for::<Sequence>();
        let _ = generator.subschema_for::<Alternate>();
        schemars::json_schema!({
          "description": "A VCF site's chromosome, one-based position, optional ID, padded reference and ordered alternates.",
          "additionalProperties": false,
          "properties": {
            "alternates": {
              "description": "ALT values in VCF order.",
              "items": {
                "$ref": "#/$defs/VcfAlternate"
              },
              "type": "array"
            },
            "chromosome": {
              "$ref": "#/$defs/Contig",
              "description": "CHROM exactly as spelled."
            },
            "id": {
              "description": "VCF ID, omitted for the dot marker.",
              "type": [
                "string",
                "null"
              ]
            },
            "position": {
              "$ref": "#/$defs/Position1",
              "description": "One-based POS."
            },
            "reference": {
              "$ref": "#/$defs/Sequence",
              "description": "Padded REF bases, never empty."
            }
          },
          "required": [
            "chromosome",
            "position",
            "reference",
            "alternates"
          ],
          "type": "object"
        })
    }
}
