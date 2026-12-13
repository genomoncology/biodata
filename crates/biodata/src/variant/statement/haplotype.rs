use crate::{ClinVarAlleleId, ClinVarVariationId, Error, Text, VcvId};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

crate::serde_object::object_record! {
    /// One variant or allele listed by ClinVar as a member of a haplotype.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinvarHaplotypeMember {
        /// ClinVar Variation ID for this member, in decimal digits.
        pub id: ClinVarVariationId,
        /// ClinVar Allele ID for this member, in decimal digits.
        pub allele_id: ClinVarAlleleId,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
enum ClinvarHaplotypeKind {
    Haplotype,
}

crate::serde_object::object_record! {
    custom
    /// A group of variants that ClinVar records as a haplotype, with its stated members.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(inline))]
    pub struct ClinvarHaplotype {
        /// Record kind identifying a ClinVar haplotype.
        kind: ClinvarHaplotypeKind,
        /// ClinVar Variation ID for the haplotype record, in decimal digits.
        pub id: ClinVarVariationId,
        /// ClinVar variation accession beginning with VCV, without the version suffix.
        pub accession: VcvId,
        /// Version suffix published for the ClinVar accession.
        pub version: Text,
        /// Reported chromosome count as text from ClinVar's `NumberOfChromosomes`.
        pub number_of_chromosomes: Text,
        /// All listed haplotype members in the order supplied by ClinVar.
        pub members: Box<[ClinvarHaplotypeMember]>,
    }
}
impl ClinvarHaplotype {
    /// Preserve source grouping and identities without interpreting their biology.
    pub fn new(
        id: ClinVarVariationId,
        accession: VcvId,
        version: Text,
        number_of_chromosomes: Text,
        members: Box<[ClinvarHaplotypeMember]>,
    ) -> Result<Self, Error> {
        let value = Self {
            kind: ClinvarHaplotypeKind::Haplotype,
            id,
            accession,
            version,
            number_of_chromosomes,
            members,
        };
        value.check()?;
        Ok(value)
    }
    pub(super) fn check(&self) -> Result<(), Error> {
        if self.accession.version().is_some() || self.members.is_empty() {
            return Err(Error::VariantRefInvalid);
        }
        format!("{}.{}", self.accession, self.version)
            .parse::<VcvId>()
            .map_err(|_| Error::VariantRefInvalid)?;
        Ok(())
    }
}
