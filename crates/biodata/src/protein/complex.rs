use crate::{ComplexPortalId, Curie, Text, UniProtIsoform};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// Complex Portal record summary tied to the participant that matched the lookup.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinComplexHeader {
        /// Accession assigned to the complex by Complex Portal.
        pub id: ComplexPortalId,
        /// Name displayed for the complex in Complex Portal.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Source taxonomy identifier.
        pub taxon: u32,
        /// Flag for a predicted complex from Complex Portal's `predictedComplex`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub predicted: Option<bool>,
        /// Actual participants in this exact complex, never a complex search total.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub participant_total: u64,
        /// Identifier of the participant that matched the lookup.
        pub matched_participant: Text,
        /// Web address of the complex's record in Complex Portal.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Text,
    }
}
crate::serde_object::object_record! {
    /// Member listed in the complex, with the identifier and type supplied by Complex Portal.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinComplexMember {
        /// Identifier of the participating entity, which can name a protein or another kind of member.
        pub id: Text,
        /// Class of participating entity, such as a protein or small molecule.
        pub participant_type: Text,
        /// NCBI taxonomy number reported for the participant.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub taxon: Option<u32>,
        /// Literal supplied organism text, including non-taxonomic source sentinels.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub organism: Option<Text>,
        /// Label displayed for the participant in the complex.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Stoichiometry as written, such as the number of copies of the member in the complex.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub stoichiometry: Option<Text>,
        /// Source-supplied cross-references only.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub xrefs: Box<[Curie]>,
        /// Only an exact source-supplied protein identifier; never inferred from a name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub protein: Option<UniProtIsoform>,
    }
}
