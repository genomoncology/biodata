use crate::iscn::Arm;
use crate::{Chromosome, Error, text_value};
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::str::FromStr;

crate::checked_id!(
    UniProtAcc,
    UniProtAccInvalid,
    uniprot,
    "^([OPQ][0-9][A-Z0-9]{3}[0-9]|[A-NR-Z][0-9]([A-Z][A-Z0-9]{2}[0-9]){1,2})$",
    " A whole UniProt base accession, without an isoform suffix."
);

/// A whole nuclear chromosome arm, such as `5q` or `Xp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChromosomeArm {
    chromosome: Chromosome,
    arm: Arm,
}

impl ChromosomeArm {
    /// Construct a whole arm from a nuclear reference chromosome (1–22, X, Y) and arm.
    pub fn new(chromosome: Chromosome, arm: Arm) -> Result<Self, Error> {
        if (1..=24).contains(&chromosome.number()) {
            Ok(Self { chromosome, arm })
        } else {
            Err(Error::ChromosomeArmInvalid)
        }
    }

    /// Parse a canonical whole chromosome arm such as `5q` or `Xp`.
    pub fn parse(value: &str) -> Result<Self, Error> {
        let (chromosome, arm) = if let Some(prefix) = value.strip_suffix('p') {
            (prefix, Arm::P)
        } else if let Some(prefix) = value.strip_suffix('q') {
            (prefix, Arm::Q)
        } else {
            return Err(Error::ChromosomeArmInvalid);
        };
        let chromosome = Chromosome::parse(chromosome).map_err(|_| Error::ChromosomeArmInvalid)?;
        Self::new(chromosome, arm)
    }

    /// The nuclear reference chromosome (1–22, X, Y).
    pub const fn chromosome(self) -> Chromosome {
        self.chromosome
    }

    /// The short (`p`) or long (`q`) arm.
    pub const fn arm(self) -> Arm {
        self.arm
    }

    /// Whether `band` lies on this chromosome arm.
    pub fn contains(self, band: &Cytoband) -> bool {
        band.arm == self
    }
}

impl FromStr for ChromosomeArm {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

impl fmt::Display for ChromosomeArm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.chromosome, self.arm)
    }
}

text_value!(
    ChromosomeArm,
    "ChromosomeArm",
    "^([1-9]|1[0-9]|2[0-2]|X|Y)[pq]$",
    "A whole nuclear chromosome arm, such as 5q or Xp."
);

/// A single nuclear cytogenetic band, without a range or location descriptor.
#[derive(Clone, Debug)]
pub struct Cytoband {
    text: Box<str>,
    arm: ChromosomeArm,
    band_start: u8,
}

impl Cytoband {
    /// Check the complete spelling without normalization.
    pub fn new(value: &str) -> Result<Self, Error> {
        let arm_index = value.find(['p', 'q']).ok_or(Error::CytobandInvalid)?;
        let band_start = arm_index + 1;
        let arm_text = value.get(..band_start).ok_or(Error::CytobandInvalid)?;
        let arm = ChromosomeArm::parse(arm_text).map_err(|_| Error::CytobandInvalid)?;
        let band = value.get(band_start..).ok_or(Error::CytobandInvalid)?;
        if !valid_band(band) {
            return Err(Error::CytobandInvalid);
        }
        let band_start = u8::try_from(band_start).map_err(|_| Error::CytobandInvalid)?;
        Ok(Self {
            text: value.into(),
            arm,
            band_start,
        })
    }

    /// Borrow the unchanged source identifier.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The nuclear reference chromosome (1–22, X, Y).
    pub const fn chromosome(&self) -> Chromosome {
        self.arm.chromosome()
    }

    /// The short (`p`) or long (`q`) arm.
    pub const fn arm(&self) -> Arm {
        self.arm.arm()
    }

    /// The whole chromosome arm this band lies on.
    pub const fn chromosome_arm(&self) -> ChromosomeArm {
        self.arm
    }

    /// The band's digits after the arm, exactly as written.
    pub fn band(&self) -> &str {
        self.text.get(usize::from(self.band_start)..).unwrap_or("")
    }

    /// Whether `other` is this band or a sub-band inside it.
    ///
    /// Sub-band digits compare one by one as text, so `.31` lies inside `.3`, and `.05` is not
    /// `.5`.
    pub fn contains(&self, other: &Self) -> bool {
        if self.arm != other.arm {
            return false;
        }
        let (outer_major, outer_minor) = split_band(self.band());
        let (inner_major, inner_minor) = split_band(other.band());
        outer_major == inner_major
            && match (outer_minor, inner_minor) {
                (None, _) => true,
                (Some(_), None) => false,
                (Some(outer), Some(inner)) => inner.starts_with(outer),
            }
    }
}

impl PartialEq for Cytoband {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for Cytoband {}

impl Hash for Cytoband {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.text.hash(state);
    }
}

impl PartialOrd for Cytoband {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Cytoband {
    fn cmp(&self, other: &Self) -> Ordering {
        self.text.cmp(&other.text)
    }
}

impl FromStr for Cytoband {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl fmt::Display for Cytoband {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

text_value!(
    Cytoband,
    "Cytoband",
    "^([1-9]|1[0-9]|2[0-2]|X|Y)[pq][1-9][0-9](\\.[0-9]+)?$",
    " A single nuclear cytogenetic band, without a range or location descriptor."
);

fn uniprot(value: &str) -> bool {
    let bytes = value.as_bytes();
    let Some((&first, rest)) = bytes.split_first() else {
        return false;
    };
    if !rest.first().is_some_and(u8::is_ascii_digit) {
        return false;
    }
    if matches!(first, b'O' | b'P' | b'Q') {
        return bytes.len() == 6
            && bytes.get(2..5).is_some_and(|part| {
                part.iter().all(u8::is_ascii_alphanumeric)
                    && part.iter().all(|ch| !ch.is_ascii_lowercase())
            })
            && bytes.last().is_some_and(u8::is_ascii_digit);
    }
    first.is_ascii_uppercase()
        && !matches!(first, b'O' | b'P' | b'Q')
        && matches!(bytes.len(), 6 | 10)
        && bytes.get(2..).is_some_and(|tail| {
            tail.chunks_exact(4).all(|part| match part {
                [a, b, c, d] => {
                    a.is_ascii_uppercase()
                        && [b, c]
                            .iter()
                            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
                        && d.is_ascii_digit()
                }
                _ => false,
            })
        })
}

fn split_band(band: &str) -> (&str, Option<&str>) {
    band.split_once('.')
        .map_or((band, None), |(major, minor)| (major, Some(minor)))
}

fn valid_band(band: &str) -> bool {
    let (major, minor) = split_band(band);
    major.len() == 2
        && !major.starts_with('0')
        && major.bytes().all(|ch| ch.is_ascii_digit())
        && minor
            .is_none_or(|minor| !minor.is_empty() && minor.bytes().all(|ch| ch.is_ascii_digit()))
}
