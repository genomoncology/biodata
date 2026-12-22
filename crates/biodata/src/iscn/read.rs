//! Read the JSON that a chromosome, an arm and a band are written as.
use super::{Arm, Band, Chromosome, IscnCode};
use serde::{Deserialize, Deserializer, de::Error};

impl<'de> Deserialize<'de> for Chromosome {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum Fields {
            Autosome(u8),
            X,
            Y,
            Unknown,
        }
        match Fields::deserialize(deserializer)? {
            Fields::Autosome(number) if (1..=22).contains(&number) => Ok(Self::Autosome(number)),
            Fields::Autosome(_) => Err(D::Error::custom(IscnCode::ChromosomeInvalid.name())),
            Fields::X => Ok(Self::X),
            Fields::Y => Ok(Self::Y),
            Fields::Unknown => Ok(Self::Unknown),
        }
    }
}

impl<'de> Deserialize<'de> for Arm {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match String::deserialize(deserializer)?.as_str() {
            "p" => Ok(Self::P),
            "q" => Ok(Self::Q),
            _ => Err(D::Error::custom(IscnCode::BreakpointInvalid.name())),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BandFields {
    region: u8,
    band: Option<u8>,
    sub: Option<u8>,
}

impl TryFrom<BandFields> for Band {
    type Error = &'static str;

    fn try_from(fields: BandFields) -> Result<Self, Self::Error> {
        Self::new(fields.region, fields.band, fields.sub).ok_or(IscnCode::BreakpointInvalid.name())
    }
}
crate::serde_object::object_deserialize!(Band, BandFields);
