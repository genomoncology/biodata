use crate::{AminoAcids, PublisherDate, Text, UniProtIsoform};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// Entry and sequence revision details supplied by the protein database, independent of retrieval time.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinAudit {
        /// Version number of the published entry as a whole.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub entry_version: Option<u32>,
        /// Version number of the entry's amino acid sequence.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub sequence_version: Option<u32>,
        /// Date the protein entry was first made public, at the supplied precision.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub first_public: Option<PublisherDate>,
        /// Date the entry's annotations were last updated, at the supplied precision.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub last_annotation_update: Option<PublisherDate>,
        /// Date the amino acid sequence was last updated, at the supplied precision.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub last_sequence_update: Option<PublisherDate>,
        /// Release identifier supplied by the protein database.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub release: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A directly returned sequence with exact returned identity and audit facts.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinSequence {
        /// Exact returned accession; never replaced by the requested base entry.
        pub accession: UniProtIsoform,
        /// Source residues, never constructed from another entry.
        pub sequence: AminoAcids,
        /// Total number of amino acid residues in the sequence.
        pub length: u32,
        /// CRC-64 checksum of the sequence, with its original spelling.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub crc64: Option<Text>,
        /// MD5 digest of the sequence, with its original spelling.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub md5: Option<Text>,
        /// Entry and sequence release dates and version numbers for this record.
        pub audit: ProteinAudit,
    }
}
crate::serde_object::object_record! {
    /// One whole source function paragraph and its own evidence.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinFunction {
        /// Molecule label specifying which protein or isoform this comment applies to.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub molecule: Option<Text>,
        /// Complete text of the comment from the protein database.
        pub text: Text,
        /// All evidence references supplied for this text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub evidence: Box<[Text]>,
    }
}
crate::serde_object::object_record! {
    /// A source structure cross-reference link; no residue coverage claim.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct ProteinStructureRef {
        /// Database that owns the structure accession.
        pub namespace: Text,
        /// Identifier of the structure within the named database.
        pub id: Text,
        /// Publisher link; no structure file is retrieved.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub url: Option<Text>,
        /// Properties attached to the cross-reference, including method, resolution and chains when present.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub properties: Box<[ProteinStructureProperty]>,
    }
}
crate::serde_object::object_record! {
    /// One property attached to the protein structure cross-reference.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinStructureProperty {
        /// Name of the property, such as method or resolution.
        pub key: Text,
        /// Value written for the property, including any stated unit or range.
        pub value: Text,
    }
}
