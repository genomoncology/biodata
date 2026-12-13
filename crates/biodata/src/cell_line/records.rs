use super::CellosaurusAccession;
use crate::{HgncId, PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
use std::num::NonZeroU32;
crate::serde_object::object_record! {
    /// Cross-reference to an external database record. The database and accession identify the record together.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct CellLineXref {
        /// Name of the database that owns the accession.
        pub namespace: Text,
        /// Accession within that database, with any internal prefix.
        pub id: Text,
        /// Label for the linked database entry, when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub label: Option<Text>,
        /// Web address of the linked entry, when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
        /// Category assigned to the cross-reference by Cellosaurus.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub category: Option<Text>,
        /// Internationalized Resource Identifier of the linked entry, when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub iri: Option<Text>,
        /// Qualifier for a discontinued entry, such as probable discontinuation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub discontinued: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Entry dates and entry version are independent of dataset release and retrieval time.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineEntryDates {
        /// Source entry creation date.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub created: Option<PublisherDate>,
        /// Source entry update date.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub updated: Option<PublisherDate>,
        /// Source entry version, never a dataset release.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub version: Option<NonZeroU32>,
    }
}
crate::serde_object::object_record! {
    /// One source cell identity with complete independently scoped species and disease collections.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineIdentity {
        /// Primary source accession.
        pub accession: CellosaurusAccession,
        /// Recommended display name, never a join key.
        pub name: Text,
        /// Category of cell line assigned by Cellosaurus.
        pub category: Text,
        /// Taxonomy references for the organisms from which the cell line was derived.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub species: Box<[CellLineXref]>,
        /// References to diseases associated with the cell line. Each database's accession is retained separately.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub diseases: Box<[CellLineXref]>,
        /// Age at sampling as written, including any unit specified by Cellosaurus.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub age: Option<Text>,
        /// Sex label recorded for the cell line's donor or source.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub sex: Option<super::CellLineSex>,
    }
}
crate::serde_object::object_record! {
    /// Cellosaurus warning text with the category to which it applies.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineWarning {
        /// Category of the warning, such as a problematic cell line.
        pub scope: Text,
        /// Complete source text including historical and stock qualifications.
        pub text: Text,
    }
}
crate::serde_object::object_record! {
    /// One name under which the line is listed or known.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineName {
        /// Kind of name, such as the primary identifier or a synonym.
        pub kind: Text,
        /// Name as written in Cellosaurus, with its spelling and punctuation.
        pub value: Text,
    }
}
crate::serde_object::object_record! {
    /// Gene named in a variation entry, with a Cellosaurus-supplied HGNC identifier when available.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineGene {
        /// Complete original source gene cross-reference.
        pub reference: CellLineXref,
        /// Present only if this source member explicitly carries the HGNC identifier.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub hgnc: Option<HgncId>,
    }
}
crate::serde_object::object_record! {
    /// Publication reference as written in the Cellosaurus record.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineReference {
        /// Database and identifier in the Cellosaurus resource notation, such as PubMed=9305600.
        pub resource_internal_ref: Text,
    }
}
crate::serde_object::object_record! {
    /// Source for a variation entry, with the publication, institution or database details kept separately.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineProvenance {
        /// Publication cited as the source of the variation entry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub reference: Option<CellLineReference>,
        /// Name of the institution credited for the variation entry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub institution: Option<Text>,
        /// Value attached to the institution in the provenance entry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub value: Option<Text>,
        /// Database entry credited as the source of the variation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub xref: Option<CellLineXref>,
    }
}
crate::serde_object::object_record! {
    /// One Cellosaurus variation description with its qualifiers and supporting references.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineVariation {
        /// Category of the variation reported by Cellosaurus.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub variation_type: Option<Text>,
        /// Mutation category attached to the variation entry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub mutation_type: Option<Text>,
        /// Full description of the mutation, including any coordinates as written.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Text>,
        /// Additional text attached to the variation entry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub note: Option<Text>,
        /// Reported zygosity of the variation, when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub zygosity: Option<Text>,
        /// All genes named in the variation, including both genes of a fusion when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub genes: Box<[CellLineGene]>,
        /// Linked database entries for the variation, in the order listed by Cellosaurus.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub references: Box<[CellLineXref]>,
        /// Sources credited for the variation, in the order listed by Cellosaurus.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub provenance: Box<[CellLineProvenance]>,
    }
}
