//! gnomAD allele counts as published, for a whole sequencing dataset or one native group.
use super::{PopulationDataType, PopulationFrequency, PopulationSex};
use crate::{Build, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// gnomAD allele counts for one sequencing dataset, or one native group within it, with the checked frequency when its release is known.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GnomadCounts {
        /// Frequency checked against a release that the same reply states alongside matching totals.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub frequency: Option<PopulationFrequency>,
        /// Sequencing sample set the counts come from: exomes, genomes or joint.
        pub data_type: PopulationDataType,
        /// Whole gnomAD group key, including its sex suffix when present, such as `afr_XX`.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub group_id: Option<Text>,
        /// Ancestry code read from the group key by gnomAD's documented grammar, such as `afr`.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub ancestry_group: Option<Text>,
        /// Sex stratum read from the group key's suffix by gnomAD's documented grammar.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub sex: Option<PopulationSex>,
        /// Number of observed copies of the allele, including a reported zero.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub ac: Option<u64>,
        /// Total number of allele copies examined at this site.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub an: Option<u64>,
        /// Total homozygotes gnomAD published, never calculated from other counts.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub homozygote_count: Option<u64>,
        /// Total hemizygotes gnomAD published for this dataset or group.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub hemizygote_count: Option<u64>,
        /// Quality filter labels gnomAD applied, never turned into a classification; an empty list was supplied empty.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub filters: Option<Box<[Text]>>,
    }
}

crate::serde_object::object_record! {
    /// One gnomAD allele's exome and genome counts in one dataset. Joint totals, which gnomAD publishes without a release, are a separate `GnomadCounts`.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GnomadPopulation {
        /// gnomAD variant key of the allele, such as `1-55051215-G-GA`.
        pub variant: Text,
        /// gnomAD dataset the counts were read from, such as `gnomad_r4`.
        pub dataset: Text,
        /// Reference genome assembly of the dataset.
        pub build: Build,
        /// Release that both the exome and the genome totals in the same reply state.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub dataset_version: Option<Text>,
        /// Exome counts; absent when gnomAD returns null for exomes.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub exome: Option<Box<GnomadCounts>>,
        /// Genome counts; absent when gnomAD returns null for genomes.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub genome: Option<Box<GnomadCounts>>,
    }
}
