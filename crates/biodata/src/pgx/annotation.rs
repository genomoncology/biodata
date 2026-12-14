use crate::ClinPgxAccession;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// ClinPGx reference to a related record, identified by its accession and optional object class, name or symbol.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxObjectReference {
        /// Source object class label from ClinPGx's `objCls`.
        #[cfg_attr(feature = "serde", serde(rename = "objCls"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub obj_cls: Option<Box<str>>,
        /// Published record identifier.
        pub id: ClinPgxAccession,
        /// Name of the related ClinPGx record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Box<str>>,
        /// Gene symbol supplied by the source.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub symbol: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Reference to a record in an external resource, with the resource name and target identifier when supplied.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxCrossReference {
        /// Published record identifier.
        pub id: crate::SourceIdentifier<i64>,
        /// Name of the registry or database that owns the linked record.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub resource: Option<Box<str>>,
        /// Identifier within the named resource from ClinPGx's `resourceId`.
        #[cfg_attr(feature = "serde", serde(rename = "resourceId"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub resource_id: Option<Box<str>>,
        /// Web address supplied for the external cross-reference.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub _url: Option<Box<str>>,
        /// Label supplied for the external record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Numeric identifier for a diplotype attached to a ClinPGx location.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxDiplotypeReference {
        /// Published record identifier.
        pub id: crate::SourceIdentifier<i64>,
    }
}
crate::serde_object::object_record! {
    /// The locus and related objects that ClinPGx attaches to an annotation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxLocation {
        /// Published record identifier.
        pub id: crate::SourceIdentifier<i64>,
        /// Version text for the reference assembly from ClinPGx's `buildVersion`.
        #[cfg_attr(feature = "serde", serde(rename = "buildVersion"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub build_version: Option<Box<str>>,
        /// Source chromosome identifier from ClinPGx's `chromosomeId`.
        #[cfg_attr(feature = "serde", serde(rename = "chromosomeId"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub chromosome_id: Option<Box<str>>,
        /// Source chromosome name from ClinPGx's `chromosomeName`.
        #[cfg_attr(feature = "serde", serde(rename = "chromosomeName"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub chromosome_name: Option<Box<str>>,
        /// Number of copies given for the location, with its original spelling from ClinPGx's `copyNumber`.
        #[cfg_attr(feature = "serde", serde(rename = "copyNumber"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub copy_number: Option<Box<str>>,
        /// Diplotype references for this location.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub diplotypes: Box<[PgxDiplotypeReference]>,
        /// Display label for the location from ClinPGx's `displayName`.
        #[cfg_attr(feature = "serde", serde(rename = "displayName"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub display_name: Option<Box<str>>,
        /// Gene references for this location.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub genes: Box<[PgxObjectReference]>,
        /// Genomic position of the location on the chromosome in `chromosomeName`, for the assembly in `buildVersion` (GRCh38 in current records), from ClinPGx's `gpPosition`. ClinPGx does not state the base; in a sampled record it matched the one-based HGVS position.
        #[cfg_attr(feature = "serde", serde(rename = "gpPosition"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub gp_position: Option<i64>,
        /// Haplotype references for this location.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub haplotypes: Box<[PgxObjectReference]>,
        /// Other objects linked to this location from ClinPGx's `linkedObjects`.
        #[cfg_attr(feature = "serde", serde(rename = "linkedObjects"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub linked_objects: Box<[PgxObjectReference]>,
        /// Cross-reference to a RefSeq record from ClinPGx's `refSeqCrossReference`.
        #[cfg_attr(feature = "serde", serde(rename = "refSeqCrossReference"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ref_seq_cross_reference: Option<PgxCrossReference>,
        /// Position of the location on the RefSeq chromosome sequence in `refSeqCrossReference`, such as NC_000007.14 for GRCh38 chromosome 7, from ClinPGx's `refSeqPosition`. ClinPGx does not state the base; in a sampled record it equalled `gpPosition` and matched the one-based HGVS position.
        #[cfg_attr(feature = "serde", serde(rename = "refSeqPosition"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub ref_seq_position: Option<i64>,
        /// dbSNP identifier as reported.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub rsid: Option<Box<str>>,
        /// True or false value ClinPGx attaches to the location as `tagGene`; ClinPGx does not document what it marks.
        #[cfg_attr(feature = "serde", serde(rename = "tagGene"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub tag_gene: Option<bool>,
        /// Source category as text from ClinPGx's `type`.
        #[cfg_attr(feature = "serde", serde(rename = "type"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<Box<str>>,
        /// ClinPGx record for the variant at this location.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub variant: Option<PgxObjectReference>,
    }
}
crate::serde_object::object_record! {
    /// The term and optional qualifiers that ClinPGx uses for an evidence level.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxEvidenceTerm {
        /// Published record identifier.
        pub id: crate::SourceIdentifier<i64>,
        /// Name of the registry or database that owns the linked record.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub resource: Option<Box<str>>,
        /// Label used to display this evidence rating.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub term: Option<Box<str>>,
        /// Identifier for the evidence term from ClinPGx's `termId`.
        #[cfg_attr(feature = "serde", serde(rename = "termId"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub term_id: Option<Box<str>>,
        /// List of raw synonym values.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub synonyms: Option<Box<[PgxUnobserved]>>,
        /// Source flag for the validity of the term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub valid: Option<bool>,
    }
}
crate::serde_object::object_record! {
    /// The short ClinPGx clinical annotation record returned in a list.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAnnotationHeader {
        /// Published record identifier.
        pub id: crate::SourceIdentifier<i64>,
        /// ClinPGx accession for the annotation from ClinPGx's `accessionId`.
        #[cfg_attr(feature = "serde", serde(rename = "accessionId"))]
        pub accession_id: ClinPgxAccession,
        /// Evidence rating assigned to the annotation from ClinPGx's `levelOfEvidence`.
        #[cfg_attr(feature = "serde", serde(rename = "levelOfEvidence"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub level_of_evidence: Option<PgxEvidenceTerm>,
        /// The locus and related sequence records covered by the annotation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub location: Option<PgxLocation>,
        /// Title of the listed clinical annotation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Box<str>>,
        /// References to related chemicals from ClinPGx's `relatedChemicals`.
        #[cfg_attr(feature = "serde", serde(rename = "relatedChemicals"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub related_chemicals: Box<[PgxObjectReference]>,
        /// Text describing how the related chemicals are grouped from ClinPGx's `relatedChemicalsLogic`.
        #[cfg_attr(feature = "serde", serde(rename = "relatedChemicalsLogic"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub related_chemicals_logic: Option<Box<str>>,
        /// References to related guidelines from ClinPGx's `relatedGuidelines`.
        #[cfg_attr(feature = "serde", serde(rename = "relatedGuidelines"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub related_guidelines: Box<[PgxObjectReference]>,
        /// References to related drug labels from ClinPGx's `relatedLabels`.
        #[cfg_attr(feature = "serde", serde(rename = "relatedLabels"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub related_labels: Box<[PgxObjectReference]>,
        /// Categories of clinical claims covered by the annotation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub types: Box<[Box<str>]>,
    }
}
crate::serde_object::object_record! {
    /// Reference to a ClinPGx annotation without its full evidence and location details.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAnnotationReference {
        /// Source object class label from ClinPGx's `objCls`.
        #[cfg_attr(feature = "serde", serde(rename = "objCls"))]
        pub obj_cls: Box<str>,
        /// Published record identifier.
        pub id: ClinPgxAccession,
        /// Title of the annotation being referenced.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Box<str>>,
        /// List of raw cross-reference values from ClinPGx's `crossReferences`.
        #[cfg_attr(feature = "serde", serde(rename = "crossReferences"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub cross_references: Box<[PgxUnobserved]>,
    }
}
/// No element shape was captured for these empty arrays. Populated values require new source proof.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum PgxUnobserved {}
