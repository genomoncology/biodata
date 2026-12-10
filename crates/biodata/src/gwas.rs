//! Checked GWAS Catalog identities and exact source probabilities.
use crate::{Text, text_value};
use std::{fmt, str::FromStr};

/// Exact Catalog study accession; case and leading zeros survive.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GwasStudyId(Text);
impl FromStr for GwasStudyId {
    type Err = crate::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let digits = value
            .strip_prefix("GCST")
            .ok_or(crate::Error::GwasValueInvalid)?;
        if digits.len() < 6
            || !digits.bytes().all(|b| b.is_ascii_digit())
            || !digits.bytes().any(|b| b != b'0')
        {
            return Err(crate::Error::GwasValueInvalid);
        }
        Ok(Self(
            Text::new(value).map_err(|_| crate::Error::GwasValueInvalid)?,
        ))
    }
}
impl fmt::Display for GwasStudyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
text_value!(
    GwasStudyId,
    "GwasStudyId",
    "^GCST(?=[0-9]{6,}$)[0-9]*[1-9][0-9]*$",
    "Exact Catalog study accession; case and leading zeros survive."
);

/// A positive Catalog association ID qualified by resource kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GwasAssociationId(std::num::NonZeroU64);
impl GwasAssociationId {
    /// Store the positive integer assigned to the association by the GWAS Catalog.
    pub fn from_nonzero(value: std::num::NonZeroU64) -> Self {
        Self(value)
    }
    /// Construct an association identifier from a number greater than zero.
    pub fn new(value: u64) -> Result<Self, crate::Error> {
        std::num::NonZeroU64::new(value)
            .map(Self)
            .ok_or(crate::Error::GwasValueInvalid)
    }
    /// Return the positive integer assigned by the GWAS Catalog.
    pub fn get(self) -> u64 {
        self.0.get()
    }
}
impl FromStr for GwasAssociationId {
    type Err = crate::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let digits = value
            .strip_prefix("association:")
            .ok_or(crate::Error::GwasValueInvalid)?;
        if digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(crate::Error::GwasValueInvalid);
        }
        Ok(Self(
            std::num::NonZeroU64::new(digits.parse().map_err(|_| crate::Error::GwasValueInvalid)?)
                .ok_or(crate::Error::GwasValueInvalid)?,
        ))
    }
}
impl fmt::Display for GwasAssociationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "association:{}", self.get())
    }
}
text_value!(
    GwasAssociationId,
    "GwasAssociationId",
    format!("^association:{}$", crate::schema_pattern::decimal(u64::MAX)),
    "A positive Catalog association ID qualified by resource kind."
);

/// An ontology term identifier for a trait, retaining the namespace supplied by the catalog.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GwasTraitId(Text);
impl GwasTraitId {
    /// Return the namespace preceding the colon in the trait identifier.
    pub fn namespace(&self) -> &str {
        self.0
            .as_str()
            .split_once(['_', ':'])
            .map_or("", |(namespace, _)| namespace)
    }
}
impl FromStr for GwasTraitId {
    type Err = crate::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (namespace, local) = value
            .split_once(['_', ':'])
            .ok_or(crate::Error::GwasValueInvalid)?;
        if namespace.is_empty()
            || local.is_empty()
            || !namespace.bytes().all(|b| b.is_ascii_alphanumeric())
            || !local
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err(crate::Error::GwasValueInvalid);
        }
        Ok(Self(
            Text::new(value).map_err(|_| crate::Error::GwasValueInvalid)?,
        ))
    }
}
impl fmt::Display for GwasTraitId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
text_value!(
    GwasTraitId,
    "GwasTraitId",
    "^[A-Za-z0-9]+[_:][A-Za-z0-9_-]+$",
    "Native ontology identifier; namespaces are preserved without an EFO restriction."
);

mod probability;
pub use probability::ScientificPValue;
mod records;
pub use records::{
    GwasAncestry, GwasAssociation, GwasCatalogAllele, GwasCatalogAlleleKind, GwasCountry,
    GwasEffectAllele, GwasLocus, GwasReportedGene, GwasStudy, GwasStudySample, GwasTrait,
};
