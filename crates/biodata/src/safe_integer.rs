//! Every integer BioData publishes stays within JavaScript's safe range, so a JSON reader in
//! any language reads the same number. Schemas state the bound and serializers and
//! deserializers enforce it. Exact decimal digits travel as text.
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

/// State the wire bounds on a field's schema, including any array items.
#[cfg(feature = "schema")]
pub(crate) fn bound_schema(schema: &mut schemars::Schema) {
    // MAX and its negative are both exactly representable as f64. Keep any
    // tighter bounds already present and write new bounds as JSON integers.
    let signed = match schema.get("format").and_then(|value| value.as_str()) {
        Some("int64") => Some(true),
        Some("uint64") => Some(false),
        _ => None,
    };
    if let Some(signed) = signed {
        if schema
            .get("maximum")
            .and_then(|value| value.as_f64())
            .is_none_or(|maximum| maximum > MAX as f64)
        {
            schema.insert("maximum".into(), MAX.into());
        }
        if signed
            && schema
                .get("minimum")
                .and_then(|value| value.as_f64())
                .is_none_or(|minimum| minimum < -(MAX as f64))
        {
            schema.insert("minimum".into(), (-(MAX as i64)).into());
        }
    }
    schemars::transform::transform_subschemas(&mut bound_schema, schema);
}

/// Write a value and refuse any integer outside the safe range.
#[cfg(feature = "serde")]
pub(crate) fn serialize<S, T>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
    T: serde::Serialize + SafeInteger,
{
    if value.is_safe() {
        value.serialize(serializer)
    } else {
        Err(serde::ser::Error::custom(REFUSAL))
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
