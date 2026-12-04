use crate::{Attribution, InterProId, Text, UncertainSpan0, UniProtIsoform};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// InterPro integrated entry matched to a protein. The entry may describe a domain, family or another class.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinDomainMatch {
        /// Integrated entry accession, distinct from member signatures.
        pub id: InterProId,
        /// Name assigned to the integrated entry by InterPro.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Literal source entry type, including family, site and repeat.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub entry_type: Option<Text>,
        /// UniProt accession and isoform that the match applies to.
        pub protein: UniProtIsoform,
        /// Number of amino acid residues in the matched protein, when provided.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub protein_length: Option<u32>,
        /// Taxonomy identifier of the matched protein's organism, when provided.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub taxon: Option<u32>,
        /// Location groups for the match, in InterPro's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub locations: Box<[ProteinDomainLocation]>,
        /// Source member signatures remain distinct from integrated entries.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub member_signatures: Box<[ProteinMemberSignature]>,
        /// Source record and release facts.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// One location group from InterPro, including any separated fragments.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinDomainLocation {
        /// All fragments belonging to this location, with gaps between them preserved.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub fragments: Box<[ProteinDomainFragment]>,
    }
}
crate::serde_object::object_record! {
    /// One matched protein segment expressed in BioData coordinates.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinDomainFragment {
        /// Converted interbase span with uncertainty retained.
        pub span: UncertainSpan0,
        /// Literal discontinuity status supplied by InterPro.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dc_status: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A member database signature, not an integrated IPR entry.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct ProteinMemberSignature {
        /// Name of the InterPro member database that owns this signature.
        pub namespace: Text,
        /// Accession assigned to the signature by the member database.
        pub id: Text,
        /// Name assigned to the signature by the member database.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
    }
}
