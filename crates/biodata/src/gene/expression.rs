//! Human Protein Atlas RNA expression and subcellular location for one gene.
use crate::{Error, FiniteNumber, Text, WithUnit};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// One tissue's RNA abundance from the Human Protein Atlas, in normalized transcripts per million.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TissueNtpm {
        /// Tissue name exactly as the atlas gives it.
        pub tissue: Text,
        /// Finite nonnegative abundance in nTPM.
        pub ntpm: WithUnit<RnaAbundance, RnaUnit>,
    }
}
crate::serde_object::object_record! {
    /// One cancer's RNA abundance from the Human Protein Atlas, in protein-coding transcripts per million.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CancerPtpm {
        /// Cancer tissue name exactly as the atlas gives it.
        pub tissue: Text,
        /// Finite nonnegative abundance in pTPM.
        pub ptpm: WithUnit<RnaAbundance, RnaUnit>,
    }
}
crate::serde_object::object_record! {
    /// A gene's Human Protein Atlas expression and subcellular location annotations.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GeneExpression {
        /// The atlas's RNA tissue specificity category, such as "Tissue enhanced".
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub rna_tissue_specificity: Option<Text>,
        /// The atlas's RNA tissue distribution category, such as "Detected in many".
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub rna_tissue_distribution: Option<Text>,
        /// Abundance in each tissue the atlas lists for this gene, in nTPM.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub rna_tissue_ntpm: Box<[TissueNtpm]>,
        /// The atlas's RNA cancer specificity category.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub rna_cancer_specificity: Option<Text>,
        /// Abundance in each cancer the atlas lists for this gene, in pTPM.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub rna_cancer_ptpm: Box<[CancerPtpm]>,
        /// Main subcellular locations the atlas assigns to the protein.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub subcellular_main: Box<[Text]>,
        /// Additional subcellular locations the atlas assigns to the protein.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub subcellular_additional: Box<[Text]>,
    }
}

/// A finite nonnegative RNA abundance expressed in the field's stated unit.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schema",
    schemars(with = "f64", extend("minimum" = 0))
)]
pub struct RnaAbundance(FiniteNumber);
impl TryFrom<f64> for RnaAbundance {
    type Error = Error;
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        if value < 0.0 {
            return Err(Error::NumberNonFinite);
        }
        FiniteNumber::try_from(value)
            .map(Self)
            .map_err(|_| Error::NumberNonFinite)
    }
}
impl From<RnaAbundance> for f64 {
    fn from(value: RnaAbundance) -> Self {
        value.0.into()
    }
}

crate::wire_enum! {
    /// RNA abundance units the Human Protein Atlas publishes.
    RnaUnit {
        /// Normalized transcripts per million.
        Ntpm => "nTPM",
        /// Protein-coding transcripts per million.
        Ptpm => "pTPM",
    }
}
