//! The shape of a COSMIC record as an aggregator carries it; this crate holds no COSMIC data.
use crate::{CosmicId, FiniteNumber, GenomicInterval, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One COSMIC record as a carrying aggregator spells it, with no allele built or checked.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CosmicRecord {
        /// COSMIC's identifier for the record.
        pub cosmic_id: CosmicId,
        /// Reference spelling as carried, unchanged.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reference: Option<Text>,
        /// Alternate spelling as carried, unchanged.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub alternate: Option<Text>,
        /// Chromosome label as carried, unchanged.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub chromosome: Option<Text>,
        /// GRCh37 interval the carried one-based start and end describe, as zero-based half-open bounds.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub hg19: Option<GenomicInterval>,
        /// Nucleotide change text as carried, with no repair or normalization.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub mut_nt: Option<Text>,
        /// Frequency as carried; its unit and denominator are not inferred.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub mut_freq: Option<FiniteNumber>,
        /// Every tumor site label as carried, in the carried order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub tumor_site: Box<[Text]>,
    }
}
