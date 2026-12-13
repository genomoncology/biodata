use crate::{FiniteNumber, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One STRING functional association; a score is STRING's confidence (0 to 1), not a measured affinity.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinInteraction {
        /// STRING preferred name of the partner, usually its gene symbol.
        pub name: Text,
        /// Partner STRING protein identity, such as 9606.ENSP00000269305.
        pub string_id: Text,
        /// STRING combined confidence from all evidence channels, from 0 to 1.
        pub score: FiniteNumber,
        /// Channel scores that are above zero; an absent channel scored zero.
        pub evidence: InteractionEvidence,
    }
}
crate::serde_object::object_record! {
    /// STRING evidence channel scores (0 to 1); zero channels are omitted.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct InteractionEvidence {
        /// Score from experimental and biochemical data.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub experiments: Option<FiniteNumber>,
        /// Score from curated pathway and complex databases.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub databases: Option<FiniteNumber>,
        /// Score from co-mention in the literature.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub textmining: Option<FiniteNumber>,
        /// Score from co-expression across samples.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub coexpression: Option<FiniteNumber>,
        /// Score from conserved gene neighborhood on the genome.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub neighborhood: Option<FiniteNumber>,
        /// Score from gene fusion events.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub fusion: Option<FiniteNumber>,
        /// Score from phylogenetic co-occurrence across genomes.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub cooccurrence: Option<FiniteNumber>,
    }
}
crate::serde_object::object_record! {
    /// One ChEMBL single-protein target; its totals are ChEMBL's own counts, not rows a consumer read.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinChemblTarget {
        /// ChEMBL target ID, such as CHEMBL3105.
        pub id: Text,
        /// ChEMBL preferred target name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Species of the target as ChEMBL names it, such as Homo sapiens.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub organism: Option<Text>,
        /// Assays ChEMBL lists for this target.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub assay_count: u64,
        /// Activity records ChEMBL lists for this target.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub activity_count: u64,
    }
}
