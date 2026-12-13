/// An adverse-event date at its stated precision, or source text that could not be parsed.
/// Adverse-event records hold the general publisher date value.
pub type ReportDate = crate::PublisherDate;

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
