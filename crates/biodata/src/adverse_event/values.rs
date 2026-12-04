use crate::PartialDate;

/// An adverse-event date at its stated precision, or source text that could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "kind", content = "value", rename_all = "snake_case")
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum ReportDate {
    /// Checked calendar date.
    Date(PartialDate),
    /// Unchanged text, including a present empty value.
    SourceText(Box<str>),
}

impl ReportDate {
    /// Read a compact decimal date of width 4 (year), 6 (month) or 8 (day).
    /// An unsupported width or invalid date keeps the exact source text.
    pub fn from_compact(text: Box<str>, width: usize) -> Self {
        match checked_compact(&text, width) {
            Some(date) => Self::Date(date),
            None => Self::SourceText(text),
        }
    }

    /// Read an E2B date in format 102 (day), 610 (month) or 602 (year).
    /// A missing or unrecognized format keeps the exact source text.
    pub fn from_e2b(text: Box<str>, format: Option<&str>) -> Self {
        match format {
            Some("102") => Self::from_compact(text, 8),
            Some("610") => Self::from_compact(text, 6),
            Some("602") => Self::from_compact(text, 4),
            _ => Self::SourceText(text),
        }
    }

    /// Recover the original spelling for a date read by either constructor.
    /// Checked dates use compact digits at their stated precision.
    pub fn to_source_text(&self) -> Box<str> {
        match self {
            Self::Date(date) => date.to_string().replace('-', "").into(),
            Self::SourceText(text) => text.clone(),
        }
    }
}

fn checked_compact(text: &str, width: usize) -> Option<PartialDate> {
    if !matches!(width, 4 | 6 | 8)
        || text.len() != width
        || !text.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let year = text.get(..4)?.parse().ok()?;
    let month = text.get(4..6).map(str::parse).transpose().ok()?;
    let day = text.get(6..8).map(str::parse).transpose().ok()?;
    PartialDate::new(year, month, day).ok()
}

crate::wire_enum! { described
    /// Meaning of an individual FAERS seriousness flag.
    FaersSeriousnessStatus {
        /// Code 1 records the outcome.
        Recorded => "recorded",
        /// Code 2 leaves the outcome unrecorded.
        NotRecorded => "not_recorded",
        /// Any other code, including an empty string.
        Unrecognized => "unrecognized",
    }
}

/// A FAERS seriousness flag with its original code and meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct FaersSeriousnessFlag {
    /// Meaning assigned to the code, including an unrecognized status.
    status: FaersSeriousnessStatus,
    /// Original FAERS flag string, including an empty or unrecognized string.
    code: Box<str>,
}

impl FaersSeriousnessFlag {
    /// Meaning of the published code.
    pub fn status(&self) -> FaersSeriousnessStatus {
        self.status
    }

    /// Unchanged published code.
    pub fn code(&self) -> &str {
        &self.code
    }
}

impl From<Box<str>> for FaersSeriousnessFlag {
    fn from(code: Box<str>) -> Self {
        let status = match code.as_ref() {
            "1" => FaersSeriousnessStatus::Recorded,
            "2" => FaersSeriousnessStatus::NotRecorded,
            _ => FaersSeriousnessStatus::Unrecognized,
        };
        Self { status, code }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for FaersSeriousnessFlag {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Fields {
            status: FaersSeriousnessStatus,
            code: Box<str>,
        }
        let fields = crate::serde_object::deserialize::<Fields, D>(deserializer)?;
        let flag = Self::from(fields.code);
        if flag.status != fields.status {
            return Err(serde::de::Error::custom(
                "FAERS seriousness status does not match its code",
            ));
        }
        Ok(flag)
    }
}
