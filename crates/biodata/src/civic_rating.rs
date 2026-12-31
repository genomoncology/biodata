//! Checked CIViC evidence star rating (1 to 5).
use std::fmt;

/// CIViC curator star rating for an evidence item, from 1 to 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u8", into = "u8"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schema",
    schemars(with = "u8", extend("minimum" = 1, "maximum" = 5))
)]
pub struct CivicRating(u8);

impl CivicRating {
    /// Lowest valid CIViC star rating.
    pub const MIN: u8 = 1;
    /// Highest valid CIViC star rating.
    pub const MAX: u8 = 5;

    /// Check that a CIViC star rating lies in `1..=5`.
    pub const fn new(value: u8) -> Result<Self, crate::Error> {
        if matches!(value, Self::MIN..=Self::MAX) {
            Ok(Self(value))
        } else {
            Err(crate::Error::CivicRatingRange)
        }
    }

    /// Return the checked star rating in `1..=5`.
    pub const fn get(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for CivicRating {
    type Error = crate::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<CivicRating> for u8 {
    fn from(value: CivicRating) -> Self {
        value.get()
    }
}

impl fmt::Display for CivicRating {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
