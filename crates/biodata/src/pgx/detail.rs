use super::annotation::{PgxEvidenceTerm, PgxLocation, PgxObjectReference};
use crate::ClinPgxAccession;
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// An allele and phenotype entry within a ClinPGx clinical annotation.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAllelePhenotype {
        /// Published record identifier.
        pub id: crate::SourceIdentifier<i64>,
        /// Name of the allele in this annotation entry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub allele: Option<Box<str>>,
        /// Flag indicating that the evidence is limited from ClinPGx's `limitedEvidence`.
        #[cfg_attr(feature = "serde", serde(rename = "limitedEvidence"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub limited_evidence: Option<bool>,
        /// Trait or outcome linked to the named allele.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub phenotype: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// One change recorded in the history of a ClinPGx annotation.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAnnotationHistory {
        /// Published record identifier.
        pub id: crate::SourceIdentifier<i64>,
        /// Date of the history entry as text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub date: Option<Box<str>>,
        /// Source category as text from ClinPGx's `type`.
        #[cfg_attr(feature = "serde", serde(rename = "type"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<Box<str>>,
        /// Integer revision number attached to this history entry.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub version: Option<i64>,
        /// Text describing the history entry.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// The full ClinPGx clinical annotation, including its evidence rating, related records and edit history.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAnnotationDetail {
        /// Published record identifier.
        pub id: crate::SourceIdentifier<i64>,
        /// ClinPGx accession for the annotation from ClinPGx's `accessionId`.
        #[cfg_attr(feature = "serde", serde(rename = "accessionId"))]
        pub accession_id: ClinPgxAccession,
        /// Entries pairing alleles with their associated traits or outcomes from ClinPGx's `allelePhenotypes`.
        #[cfg_attr(feature = "serde", serde(rename = "allelePhenotypes"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub allele_phenotypes: Box<[PgxAllelePhenotype]>,
        /// Numeric IDs of variant annotations marked as conflicting from ClinPGx's `conflictingVariantAnnotationIds`.
        #[cfg_attr(feature = "serde", serde(rename = "conflictingVariantAnnotationIds"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub conflicting_variant_annotation_ids: Box<[crate::SourceIdentifier<i64>]>,
        /// Dated changes recorded for the annotation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub history: Box<[PgxAnnotationHistory]>,
        /// Evidence rating assigned to the clinical annotation from ClinPGx's `levelOfEvidence`.
        #[cfg_attr(feature = "serde", serde(rename = "levelOfEvidence"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub level_of_evidence: Option<PgxEvidenceTerm>,
        /// The locus and related sequence records covered by the annotation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub location: Option<PgxLocation>,
        /// Title of the full ClinPGx clinical annotation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Box<str>>,
        /// Source object class label from ClinPGx's `objCls`.
        #[cfg_attr(feature = "serde", serde(rename = "objCls"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub obj_cls: Option<Box<str>>,
        /// Flag indicating an override of the evidence level from ClinPGx's `overrideLevel`.
        #[cfg_attr(feature = "serde", serde(rename = "overrideLevel"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub override_level: Option<bool>,
        /// True when ClinPGx tags the annotation as pediatric. ClinPGx's Pediatric view highlights annotations based on pediatric studies or that may be relevant to children.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub pediatric: Option<bool>,
        /// References to related alleles from ClinPGx's `relatedAlleles`.
        #[cfg_attr(feature = "serde", serde(rename = "relatedAlleles"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub related_alleles: Box<[PgxObjectReference]>,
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
        /// References to related diseases from ClinPGx's `relatedDiseases`.
        #[cfg_attr(feature = "serde", serde(rename = "relatedDiseases"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub related_diseases: Box<[PgxObjectReference]>,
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
        /// Numeric score that ClinPGx assigns to the annotation's evidence.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub score: Option<crate::FiniteNumber>,
        /// Text describing the score from ClinPGx's `scoreDetails`.
        #[cfg_attr(feature = "serde", serde(rename = "scoreDetails"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub score_details: Option<Box<str>>,
        /// Categories of clinical claims covered by the annotation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub types: Box<[Box<str>]>,
        /// Text describing the evidence level override from ClinPGx's `overrideLevelDescription`.
        #[cfg_attr(feature = "serde", serde(rename = "overrideLevelDescription"))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub override_level_description: Option<Box<str>>,
    }
}
