use crate::ClinPgxAccession;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// Source-native PgxObjectReference fields; no clinical interpretation.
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
        /// Display name supplied by the source.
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
    /// Source-native PgxCrossReference fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxCrossReference {
        /// Published record identifier.
        pub id: crate::Identifier<i64>,
        /// Resource name as text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub resource: Option<Box<str>>,
        /// Identifier within the named resource from ClinPGx's `resourceId`.
        #[cfg_attr(feature = "serde", serde(rename = "resourceId"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub resource_id: Option<Box<str>>,
        /// Source URL.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub _url: Option<Box<str>>,
        /// Display name supplied by the source.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Native location diplotype reference; its numeric ID is not a ClinPGx accession.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxDiplotypeReference {
        /// Published record identifier.
        pub id: crate::Identifier<i64>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxLocation fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxLocation {
        /// Published record identifier.
        pub id: crate::Identifier<i64>,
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
        /// Reported copy number as text from ClinPGx's `copyNumber`.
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
        /// Integer position supplied with the location from ClinPGx's `gpPosition`.
        #[cfg_attr(feature = "serde", serde(rename = "gpPosition"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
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
        /// Reported integer position on the RefSeq reference from ClinPGx's `refSeqPosition`.
        #[cfg_attr(feature = "serde", serde(rename = "refSeqPosition"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub ref_seq_position: Option<i64>,
        /// dbSNP identifier as reported.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub rsid: Option<Box<str>>,
        /// Flag associated with the location's gene from ClinPGx's `tagGene`.
        #[cfg_attr(feature = "serde", serde(rename = "tagGene"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub tag_gene: Option<bool>,
        /// Source category as text from ClinPGx's `type`.
        #[cfg_attr(feature = "serde", serde(rename = "type"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<Box<str>>,
        /// Linked variant reference.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub variant: Option<PgxObjectReference>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxEvidenceTerm fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxEvidenceTerm {
        /// Published record identifier.
        pub id: crate::Identifier<i64>,
        /// Resource name as text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub resource: Option<Box<str>>,
        /// Evidence term label.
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
    /// Source-native PgxAnnotationHeader fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAnnotationHeader {
        /// Published record identifier.
        pub id: crate::Identifier<i64>,
        /// ClinPGx accession for the annotation from ClinPGx's `accessionId`.
        #[cfg_attr(feature = "serde", serde(rename = "accessionId"))]
        pub accession_id: ClinPgxAccession,
        /// Reported level of evidence from ClinPGx's `levelOfEvidence`.
        #[cfg_attr(feature = "serde", serde(rename = "levelOfEvidence"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub level_of_evidence: Option<PgxEvidenceTerm>,
        /// Reported annotation location.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub location: Option<PgxLocation>,
        /// Display name supplied by the source.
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
        /// Annotation type labels.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub types: Box<[Box<str>]>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxAnnotationReference fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAnnotationReference {
        /// Source object class label from ClinPGx's `objCls`.
        #[cfg_attr(feature = "serde", serde(rename = "objCls"))]
        pub obj_cls: Box<str>,
        /// Published record identifier.
        pub id: ClinPgxAccession,
        /// Display name supplied by the source.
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
