//! Every integer BioData publishes stays within JavaScript's safe range, so a JSON reader in
//! any language reads the same number. Schemas state the bound and readers refuse a larger
//! value; exact decimal digits travel as text instead.
use std::num::NonZeroU64;

/// The largest integer every JSON reader holds exactly: 2^53 - 1.
pub const MAX: u64 = 9_007_199_254_740_991;

/// Stable refusal code for an integer outside the safe range.
pub const REFUSAL: &str = "integer.safe_range.exceeded";

/// A value whose integers all lie within `MAX` in magnitude.
pub trait SafeInteger {
    /// Whether every integer the value holds is within the safe range.
    fn is_safe(&self) -> bool;
}
impl SafeInteger for u64 {
    fn is_safe(&self) -> bool {
        *self <= MAX
    }
}
impl SafeInteger for i64 {
    fn is_safe(&self) -> bool {
        self.unsigned_abs() <= MAX
    }
}
impl SafeInteger for NonZeroU64 {
    fn is_safe(&self) -> bool {
        self.get() <= MAX
    }
}
impl SafeInteger for crate::Text {
    fn is_safe(&self) -> bool {
        true
    }
}
impl SafeInteger for String {
    fn is_safe(&self) -> bool {
        true
    }
}
impl SafeInteger for Box<str> {
    fn is_safe(&self) -> bool {
        true
    }
}
impl<T: SafeInteger> SafeInteger for Option<T> {
    fn is_safe(&self) -> bool {
        self.as_ref().is_none_or(T::is_safe)
    }
}
impl<T: SafeInteger> SafeInteger for Box<[T]> {
    fn is_safe(&self) -> bool {
        self.iter().all(T::is_safe)
    }
}

/// Read a value and refuse any integer outside the safe range.
#[cfg(feature = "serde")]
pub(crate) fn deserialize<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de> + SafeInteger,
{
    let value = T::deserialize(deserializer)?;
    if value.is_safe() {
        Ok(value)
    } else {
        Err(serde::de::Error::custom(REFUSAL))
    }
}
