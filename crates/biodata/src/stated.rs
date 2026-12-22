//! A part that a source may leave out.

/// What a source states about one part, or that it does not state it.
///
/// The part is always written, as `"not_stated"` or `{"stated": ...}`. A document that leaves
/// the part out is refused, and there is no default, so nothing fills a silence in.
/// Frozen: a source either states a part or does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "Stated_{T}"))]
pub enum Stated<T> {
    /// The source says nothing about this part.
    NotStated,
    /// The source states this.
    Stated(T),
}

impl<T> Stated<T> {
    /// What the source states, if it states anything.
    pub fn stated(&self) -> Option<&T> {
        match self {
            Self::NotStated => None,
            Self::Stated(value) => Some(value),
        }
    }
}
