//! Partial coordinate bounds and spans on a stated sequence.
use crate::{Accession, CoordinateError};

/// A possible interbase boundary with at least one stated limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "BoundFields", into = "BoundFields")
)]
pub struct Bound {
    min: Option<u32>,
    max: Option<u32>,
}

impl Bound {
    /// Keep partial uncertainty while refusing empty or reversed limits.
    pub fn new(min: Option<u32>, max: Option<u32>) -> Result<Self, CoordinateError> {
        if min.is_none() && max.is_none() {
            return Err(CoordinateError::EmptyBound);
        }
        if min.zip(max).is_some_and(|(a, b)| a > b) {
            return Err(CoordinateError::ReversedBound);
        }
        Ok(Self { min, max })
    }

    /// Lowest possible boundary, if supplied.
    pub const fn min(self) -> Option<u32> {
        self.min
    }

    /// Highest possible boundary, if supplied.
    pub const fn max(self) -> Option<u32> {
        self.max
    }
}

/// A zero-based interbase span with uncertain boundaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "UncertainSpanFields"))]
pub struct UncertainSpan0 {
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    start: Option<Bound>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    end: Option<Bound>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "std::ops::Not::not"))]
    start_approximate: bool,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "std::ops::Not::not"))]
    end_approximate: bool,
}

impl UncertainSpan0 {
    /// Convert one-based inclusive source bounds without collapsing uncertainty.
    pub fn from_inclusive(
        start: Option<Bound>,
        end: Option<Bound>,
    ) -> Result<Self, CoordinateError> {
        if [
            start.and_then(Bound::min),
            start.and_then(Bound::max),
            end.and_then(Bound::min),
            end.and_then(Bound::max),
        ]
        .contains(&Some(0))
        {
            return Err(CoordinateError::ZeroPosition);
        }
        if start
            .and_then(Bound::min)
            .zip(end.and_then(Bound::max))
            .is_some_and(|(a, b)| a > b)
        {
            return Err(CoordinateError::ReversedBounds);
        }
        let preceding = |bound: Option<u32>| {
            bound
                .map(|value| value.checked_sub(1).ok_or(CoordinateError::ZeroPosition))
                .transpose()
        };
        let start = start
            .map(|bound| Bound::new(preceding(bound.min())?, preceding(bound.max())?))
            .transpose()?;
        Self::new(start, end)
    }

    /// Refuse an empty span or one whose start must follow its end.
    pub fn new(start: Option<Bound>, end: Option<Bound>) -> Result<Self, CoordinateError> {
        if start.is_none() && end.is_none() {
            return Err(CoordinateError::EmptySpan);
        }
        if start
            .and_then(Bound::min)
            .zip(end.and_then(Bound::max))
            .is_some_and(|(a, b)| a > b)
        {
            return Err(CoordinateError::ReversedBounds);
        }
        Ok(Self {
            start,
            end,
            start_approximate: false,
            end_approximate: false,
        })
    }

    /// Mark exact point boundaries as approximate while refusing unknown, one-sided or ranged ends.
    pub fn with_approximate(
        mut self,
        start_approximate: bool,
        end_approximate: bool,
    ) -> Result<Self, CoordinateError> {
        let is_point = |bound: Option<Bound>| {
            bound.is_some_and(|b| matches!((b.min(), b.max()), (Some(a), Some(c)) if a == c))
        };
        if (start_approximate && !is_point(self.start)) || (end_approximate && !is_point(self.end))
        {
            return Err(CoordinateError::ApproximateNotPoint);
        }
        self.start_approximate = start_approximate;
        self.end_approximate = end_approximate;
        Ok(self)
    }

    /// Start boundary range, when known.
    pub const fn start(self) -> Option<Bound> {
        self.start
    }

    /// End boundary range, when known.
    pub const fn end(self) -> Option<Bound> {
        self.end
    }

    /// Whether the stated single-point start boundary is marked uncertain.
    pub const fn start_approximate(self) -> bool {
        self.start_approximate
    }

    /// Whether the stated single-point end boundary is marked uncertain.
    pub const fn end_approximate(self) -> bool {
        self.end_approximate
    }
}

crate::serde_object::object_record! {
    frozen
    /// A partial span on its source sequence accession.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct UncertainLocation {
        /// Versioned source sequence.
        pub sequence: Accession,
        /// Zero-based interbase span.
        pub span: UncertainSpan0,
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct BoundFields {
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    min: Option<u32>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    max: Option<u32>,
}

#[cfg(feature = "serde")]
impl From<Bound> for BoundFields {
    fn from(bound: Bound) -> Self {
        Self {
            min: bound.min,
            max: bound.max,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<BoundFields> for Bound {
    type Error = CoordinateError;

    fn try_from(fields: BoundFields) -> Result<Self, Self::Error> {
        Self::new(fields.min, fields.max)
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
struct UncertainSpanFields {
    #[cfg_attr(feature = "serde", serde(default))]
    start: Option<Bound>,
    #[cfg_attr(feature = "serde", serde(default))]
    end: Option<Bound>,
    #[cfg_attr(feature = "serde", serde(default))]
    start_approximate: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    end_approximate: bool,
}

#[cfg(feature = "serde")]
impl TryFrom<UncertainSpanFields> for UncertainSpan0 {
    type Error = CoordinateError;

    fn try_from(fields: UncertainSpanFields) -> Result<Self, Self::Error> {
        Self::new(fields.start, fields.end)?
            .with_approximate(fields.start_approximate, fields.end_approximate)
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(Bound, BoundFields);

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(UncertainSpan0, UncertainSpanFields);
