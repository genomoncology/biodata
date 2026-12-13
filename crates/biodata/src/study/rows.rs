//! cBioPortal rows keep cBioPortal's field names in snake case, as consumers already publish them.
use super::{StudyId, StudyProfileId};
use crate::{Chromosome, NcbiGeneId, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// A sample identity and type, without patient or clinical attributes.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudySample {
        /// cBioPortal sample ID within its study.
        pub sample_id: Text,
        /// Kind of sample cBioPortal records, such as Primary Solid Tumor; null when not supplied.
        pub sample_type: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A mutation observed in one sample, without clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudyMutation {
        /// cBioPortal sample ID within its study.
        pub sample_id: Text,
        /// Amino-acid change as cBioPortal writes it, such as V600E, without normalization.
        pub protein_change: Option<Text>,
        /// cBioPortal's mutation class, such as Missense_Mutation.
        pub mutation_type: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A mutation's genomic allele in one sample, with cBioPortal's one-based inclusive positions.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudyMutationAllele {
        /// cBioPortal sample ID within its study.
        pub sample_id: Text,
        /// Primary chromosome read from cBioPortal's chromosome spelling.
        pub chromosome: Option<Chromosome>,
        /// First affected position, one-based and inclusive.
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub start_position: Option<u64>,
        /// Last affected position, one-based and inclusive.
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub end_position: Option<u64>,
        /// Plus-strand reference bases.
        pub reference_allele: Option<Text>,
        /// Plus-strand alternate bases.
        pub variant_allele: Option<Text>,
        /// Genome assembly cBioPortal names, such as GRCh37; absence never means a default.
        pub ncbi_build: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A fusion or rearrangement observed in one sample.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudyStructuralVariant {
        /// cBioPortal sample ID within its study.
        pub sample_id: Text,
        /// Gene symbol cBioPortal gives at the first breakend.
        pub site1_hugo_symbol: Option<Text>,
        /// Gene symbol cBioPortal gives at the second breakend.
        pub site2_hugo_symbol: Option<Text>,
        /// cBioPortal's kind of rearrangement, such as FUSION or DELETION.
        pub variant_class: Option<Text>,
        /// cBioPortal's free-text summary of the rearrangement, such as EML4-ALK fusion.
        pub event_info: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// cBioPortal's own sample counts for one gene's amplification and deep-deletion calls in one
    /// discrete copy-number (GISTIC) profile; a consumer counts nothing itself.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct StudyCopyNumberCounts {
        /// cBioPortal study that owns the profile.
        pub study_id: StudyId,
        /// Discrete copy-number profile the counts come from.
        pub molecular_profile_id: StudyProfileId,
        /// NCBI Gene identifier cBioPortal counted.
        pub entrez_gene_id: NcbiGeneId,
        /// cBioPortal's `numberOfSamples`: samples in the profile.
        pub number_of_samples: u32,
        /// cBioPortal's `numberOfSamplesWithAlterationInGene` for call 2, high-level amplification;
        /// 0 when cBioPortal omits it, as it does when no sample has the call.
        pub amplified: u32,
        /// cBioPortal's `numberOfSamplesWithAlterationInGene` for call -2, deep (homozygous) deletion;
        /// 0 when cBioPortal omits it, as it does when no sample has the call.
        pub deep_deleted: u32,
    }
}
