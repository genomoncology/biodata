//! Numbered exon or intron in transcript order.
use crate::Position1;

/// An exon or intron in a source transcript annotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schema",
    schemars(transform = crate::schema_compat::closed_string_enum)
)]
pub enum RegionKind {
    /// Exon in transcript order.
    Exon,
    /// Intron in transcript order.
    Intron,
}

/// A numbered exon or intron with its stated total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "RegionFields"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(!try_from, deny_unknown_fields))]
pub struct Region {
    /// Whether the numbered region is an exon or an intron.
    kind: RegionKind,
    /// One-based position of the region in the stated series.
    number: Position1,
    /// Total number of exons or introns in the stated series.
    total: Position1,
    /// Bases along the transcript from the exon's or intron's start to the nearest changed base; an exon's own first base is 0, an intron's is 1 (as in `c.100+1`, so 0 is invalid in an intron), and an insertion counts from its neighbor farther from the start. A duplication or a repeat counts from the bases that its name gives, placed as far 3' as HGVS puts it. An insertion's neighbor that lies outside the region isn't counted, and that field is left out.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    bases_to_start: Option<u32>,
    /// Bases along the transcript from the nearest changed base to the exon's or intron's end; an exon's own last base is 0, an intron's is 1 (as in `c.101-1`, so 0 is invalid in an intron), and an insertion counts from its neighbor farther from the end. A duplication or a repeat counts from the bases that its name gives, placed as far 3' as HGVS puts it. An insertion's neighbor that lies outside the region isn't counted, and that field is left out.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    bases_to_end: Option<u32>,
}

impl Region {
    /// Refuse an ordinal beyond its source-stated total.
    pub fn new(kind: RegionKind, number: Position1, total: Position1) -> Option<Self> {
        (number <= total).then_some(Self {
            kind,
            number,
            total,
            bases_to_start: None,
            bases_to_end: None,
        })
    }

    /// Set optional distances to the region's start and end along the transcript.
    ///
    /// An exon's own first and last base are 0; an intron's are 1, so 0 is refused for an intron.
    /// An insertion counts from its neighbor farther from that end. A duplication or a repeat
    /// counts from the bases that its name gives, placed as far 3' as HGVS puts it. An insertion's
    /// neighbor that lies outside the region isn't counted, and that field is left out.
    pub const fn with_distances(
        mut self,
        bases_to_start: Option<u32>,
        bases_to_end: Option<u32>,
    ) -> Option<Self> {
        if matches!(self.kind, RegionKind::Intron)
            && (matches!(bases_to_start, Some(0)) || matches!(bases_to_end, Some(0)))
        {
            return None;
        }
        self.bases_to_start = bases_to_start;
        self.bases_to_end = bases_to_end;
        Some(self)
    }

    /// Exon or intron.
    pub const fn kind(self) -> RegionKind {
        self.kind
    }

    /// One-based ordinal.
    pub const fn number(self) -> Position1 {
        self.number
    }

    /// One-based total.
    pub const fn total(self) -> Position1 {
        self.total
    }

    /// Bases along the transcript from the exon's or intron's start to the nearest changed base.
    pub const fn bases_to_start(self) -> Option<u32> {
        self.bases_to_start
    }

    /// Bases along the transcript from the nearest changed base to the exon's or intron's end.
    pub const fn bases_to_end(self) -> Option<u32> {
        self.bases_to_end
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
struct RegionFields {
    kind: RegionKind,
    number: Position1,
    total: Position1,
    bases_to_start: Option<u32>,
    bases_to_end: Option<u32>,
}

#[cfg(feature = "serde")]
impl TryFrom<RegionFields> for Region {
    type Error = &'static str;

    fn try_from(fields: RegionFields) -> Result<Self, Self::Error> {
        Self::new(fields.kind, fields.number, fields.total)
            .ok_or("transcript.region.number")?
            .with_distances(fields.bases_to_start, fields.bases_to_end)
            .ok_or("transcript.region.distance")
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(Region, RegionFields);
