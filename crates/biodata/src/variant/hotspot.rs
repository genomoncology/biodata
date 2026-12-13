//! Cancer Hotspots residue counts, without allele frequency or clinical reading.
use crate::{GeneSymbol, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// Tumor counts Cancer Hotspots reports for one gene, transcript and residue.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct HotspotRecord {
        /// Gene as Cancer Hotspots states it.
        pub gene: GeneSymbol,
        /// Transcript as Cancer Hotspots spells it, with no accession version inferred.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub transcript: Option<Text>,
        /// Residue label as Cancer Hotspots spells it; no genomic allele is inferred from it.
        pub residue: Text,
        /// Number of tumors Cancer Hotspots reports with a change at this residue.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub tumor_count: Option<u64>,
        /// Alternate amino acids Cancer Hotspots reports at this residue, with their counts.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub alternates: Box<[HotspotAlternate]>,
    }
}

crate::serde_object::object_record! {
    /// One alternate amino acid and the count Cancer Hotspots reports for it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct HotspotAlternate {
        /// Alternate amino acid as Cancer Hotspots spells it.
        pub amino_acid: Text,
        /// Count Cancer Hotspots reports, with no frequency derived from it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: Option<u64>,
    }
}
