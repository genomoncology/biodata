use crate::PartialDate;

/// A publisher's date: a checked calendar date when its text reads as one, otherwise the
/// publisher's text, kept unchanged and marked as not read.
///
/// A checked date serialises as a `PartialDate` string. Text that does not read serialises as
/// `{"kind": "source_text", "value": TEXT}`. Reading also accepts a checked date written as
/// `{"kind": "date", "value": DATE}`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PublisherDate {
    /// Checked calendar date.
    Date(PartialDate),
    /// Unchanged text that does not read as a date, including a present empty value.
    SourceText(Box<str>),
}

impl PublisherDate {
    /// Read ISO text (`YYYY`, `YYYY-MM` or `YYYY-MM-DD`); any other text is kept unchanged.
    pub fn from_text(text: &str) -> Self {
        match text.parse() {
            Ok(date) => Self::Date(date),
            Err(_) => Self::SourceText(text.into()),
        }
    }

    /// Keep a date a consumer read from the publisher's own format, or the text it could not read.
    pub fn read(text: &str, date: Option<PartialDate>) -> Self {
        date.map_or_else(|| Self::SourceText(text.into()), Self::Date)
    }

    /// Read a compact decimal date of width 4 (year), 6 (month) or 8 (day).
    /// An unsupported width or invalid date keeps the exact source text.
    pub fn from_compact(text: Box<str>, width: usize) -> Self {
        match checked_compact(&text, width) {
            Some(date) => Self::Date(date),
            None => Self::SourceText(text),
        }
    }

    /// Read ISO date text (`YYYY`, `YYYY-MM` or `YYYY-MM-DD`) or a calendar day followed by a
    /// checked clock time (`T`, `t` or a space) and optional time-zone offset, keeping the day as
    /// written and leaving out the time without converting time zones.
    /// Any other text is kept unchanged and marked as not read.
    pub fn from_date_or_timestamp(text: &str) -> Self {
        match crate::source_timestamp::checked_date_or_timestamp(text) {
            Some(date) => Self::Date(date),
            None => Self::SourceText(text.into()),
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

    /// The checked date, for sorting, filtering and comparing; `None` for text that did not read.
    pub fn date(&self) -> Option<PartialDate> {
        match self {
            Self::Date(date) => Some(*date),
            Self::SourceText(_) => None,
        }
    }

    /// The publisher's text when it did not read as a date.
    pub fn source_text(&self) -> Option<&str> {
        match self {
            Self::Date(_) => None,
            Self::SourceText(text) => Some(text),
        }
    }

    /// Recover the original spelling for a date read by a compact or E2B constructor.
    /// Checked dates use compact digits at their stated precision.
    pub fn to_source_text(&self) -> Box<str> {
        match self {
            Self::Date(date) => date.to_string().replace('-', "").into(),
            Self::SourceText(text) => text.clone(),
        }
    }
}

/// Reading never fails: text that is not an ISO date is kept, so `"2024".parse()` still works
/// where a field held a `PartialDate`.
impl std::str::FromStr for PublisherDate {
    type Err = std::convert::Infallible;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self::from_text(text))
    }
}

impl From<PartialDate> for PublisherDate {
    fn from(date: PartialDate) -> Self {
        Self::Date(date)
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

#[cfg(feature = "serde")]
impl serde::Serialize for PublisherDate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        match self {
            Self::Date(date) => date.serialize(serializer),
            Self::SourceText(text) => {
                let mut state = serializer.serialize_struct("PublisherDate", 2)?;
                state.serialize_field("kind", "source_text")?;
                state.serialize_field("value", text)?;
                state.end()
            }
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for PublisherDate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(untagged)]
        enum Wire {
            Date(Box<str>),
            Tagged(Tagged),
        }
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", content = "value", rename_all = "snake_case")]
        enum Tagged {
            Date(PartialDate),
            SourceText(Box<str>),
        }
        match Wire::deserialize(deserializer)? {
            Wire::Date(text) => text.parse().map(Self::Date).map_err(|_| {
                serde::de::Error::custom(
                    "a publisher date string must be a checked date; keep other text as {\"kind\":\"source_text\",\"value\":TEXT}",
                )
            }),
            Wire::Tagged(Tagged::Date(date)) => Ok(Self::Date(date)),
            Wire::Tagged(Tagged::SourceText(text)) => Ok(Self::SourceText(text)),
        }
    }
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for PublisherDate {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "PublisherDate".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let date = generator.subschema_for::<PartialDate>();
        schemars::json_schema!({
          "description": "A publisher's date: a checked calendar date when its text reads as one, otherwise the publisher's text, kept unchanged and marked as not read.",
          "anyOf": [
            date,
            {
              "description": "Unchanged text that does not read as a date, including a present empty value.",
              "type": "object",
              "properties": {
                "kind": {"type": "string", "const": "source_text"},
                "value": {"type": "string"}
              },
              "required": ["kind", "value"],
              "additionalProperties": false
            }
          ]
        })
    }
}
