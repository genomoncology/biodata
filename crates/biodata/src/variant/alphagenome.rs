//! AlphaGenome's native track, gene and score values, without ranking or clinical reading.
//!
//! A vocabulary number AlphaGenome sends outside its published list is kept in an `unlisted_*`
//! field while the typed field stays empty, so a new publisher value never drops a row.
mod vocabulary;
use crate::{FiniteNumber, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
pub use vocabulary::{
    AlphaGenomeBiosampleType, AlphaGenomeDataType, AlphaGenomeEndedness, AlphaGenomeNonfiniteKind,
    AlphaGenomeOntologyType, AlphaGenomeStrand,
};

crate::serde_object::object_record! {
    /// An ontology term as AlphaGenome identifies it: its vocabulary and numeric identifier.
    ///
    /// A term whose vocabulary number is outside AlphaGenome's published list is kept on the
    /// track as `unlisted_ontology_namespace` and `unlisted_ontology_id`, so this identifier
    /// always names its vocabulary.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct AlphaGenomeOntology {
        /// AlphaGenome's ontology vocabulary.
        pub namespace: AlphaGenomeOntologyType,
        /// AlphaGenome's numeric identifier within the vocabulary.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub id: i64,
    }
}

crate::serde_object::object_record! {
    /// The biosample AlphaGenome names for a track.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AlphaGenomeBiosample {
        /// AlphaGenome's biosample category; empty when AlphaGenome sends a number outside its list.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type", default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<AlphaGenomeBiosampleType>,
        /// AlphaGenome's biosample category number when it is outside the published list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub unlisted_type: Option<i64>,
        /// AlphaGenome's biosample name.
        pub name: Box<str>,
        /// AlphaGenome's developmental stage text, when it gives one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub stage: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// AlphaGenome's description of one output track.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AlphaGenomeTrack {
        /// AlphaGenome's track name.
        pub name: Box<str>,
        /// AlphaGenome's track strand; empty when AlphaGenome sends a number outside its list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub strand: Option<AlphaGenomeStrand>,
        /// AlphaGenome's track strand number when it is outside the published list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub unlisted_strand: Option<i64>,
        /// The ontology term AlphaGenome gives for the track, when it gives one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ontology_term: Option<AlphaGenomeOntology>,
        /// AlphaGenome's ontology vocabulary number when it is outside the published list;
        /// `ontology_term` is then empty and `unlisted_ontology_id` holds the term's identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub unlisted_ontology_namespace: Option<i64>,
        /// AlphaGenome's numeric term identifier when its vocabulary number is outside the list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub unlisted_ontology_id: Option<i64>,
        /// The biosample AlphaGenome gives for the track, when it gives one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub biosample: Option<AlphaGenomeBiosample>,
        /// AlphaGenome's assay text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub assay: Option<Box<str>>,
        /// AlphaGenome's histone mark code.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub histone_mark_code: Option<Box<str>>,
        /// AlphaGenome's transcription factor code.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub transcription_factor_code: Option<Box<str>>,
        /// AlphaGenome's GTEx tissue name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gtex_tissue: Option<Box<str>>,
        /// The data source AlphaGenome names for the track.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub data_source: Option<Box<str>>,
        /// AlphaGenome's sequencing endedness; empty when absent or outside the published list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub endedness: Option<AlphaGenomeEndedness>,
        /// AlphaGenome's endedness number when it is outside the published list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub unlisted_endedness: Option<i64>,
        /// Whether AlphaGenome marks the sample as genetically modified.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub genetically_modified: Option<bool>,
        /// AlphaGenome's nonzero mean for the track, with no unit assigned.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub nonzero_mean: Option<FiniteNumber>,
    }
}

crate::serde_object::object_record! {
    /// AlphaGenome's description of the gene for one row of a score tensor.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AlphaGenomeGene {
        /// AlphaGenome's gene identifier as sent.
        pub gene_id: Text,
        /// AlphaGenome's gene name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Box<str>>,
        /// AlphaGenome's gene strand; empty when absent or outside the published list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub strand: Option<AlphaGenomeStrand>,
        /// AlphaGenome's gene strand number when it is outside the published list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub unlisted_strand: Option<i64>,
        /// AlphaGenome's gene type text.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type", default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<Box<str>>,
        /// AlphaGenome's splice junction start, when it gives one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub junction_start: Option<i64>,
        /// AlphaGenome's splice junction end, when it gives one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub junction_end: Option<i64>,
    }
}

crate::serde_object::object_record! {
    /// One AlphaGenome score with its place in the tensor and the track and gene it belongs to.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AlphaGenomeValue {
        /// Place in AlphaGenome's row-major tensor: plane, row and track.
        pub tensor_index: [u32; 3],
        /// The score exactly as AlphaGenome's scalar states it.
        pub value: AlphaGenomeScalar,
        /// AlphaGenome's description of the track.
        pub track: AlphaGenomeTrack,
        /// AlphaGenome's description of the gene; absent on a row that is not about one gene.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene: Option<AlphaGenomeGene>,
    }
}

/// One AlphaGenome scalar: a finite JSON number, or the named kind of a nonfinite value.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum AlphaGenomeScalar {
    /// A finite number.
    Finite(FiniteNumber),
    /// A nonfinite value, with no unit, payload or missing-value meaning given to it.
    Nonfinite {
        /// Which nonfinite value AlphaGenome sent.
        kind: AlphaGenomeNonfiniteKind,
    },
}

impl AlphaGenomeScalar {
    /// Keep a 32-bit float as sent; a nonfinite value is named and never turned into null.
    pub fn from_float32(value: f32) -> Result<Self, crate::Error> {
        let kind = if value.is_nan() {
            Some(AlphaGenomeNonfiniteKind::Nan)
        } else if value == f32::INFINITY {
            Some(AlphaGenomeNonfiniteKind::PositiveInfinity)
        } else if value == f32::NEG_INFINITY {
            Some(AlphaGenomeNonfiniteKind::NegativeInfinity)
        } else {
            None
        };
        match kind {
            Some(kind) => Ok(Self::Nonfinite { kind }),
            None => FiniteNumber::try_from(f64::from(value))
                .map(Self::Finite)
                .map_err(|_| crate::Error::NumberNonFinite),
        }
    }
}
