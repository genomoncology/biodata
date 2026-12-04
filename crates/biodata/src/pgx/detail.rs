use super::annotation::{PgxEvidenceTerm, PgxLocation, PgxObjectReference};
use crate::ClinPgxAccession;
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// Source-native PgxAllelePhenotype fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAllelePhenotype {
        /// Published record identifier.
        pub id: crate::Identifier<i64>,
        /// Reported allele label.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub allele: Option<Box<str>>,
        /// Flag indicating that the evidence is limited from ClinPGx's `limitedEvidence`.
        #[cfg_attr(feature = "serde", serde(rename = "limitedEvidence"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub limited_evidence: Option<bool>,
        /// Reported phenotype text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub phenotype: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxAnnotationHistory fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAnnotationHistory {
        /// Published record identifier.
        pub id: crate::Identifier<i64>,
        /// Date of the history entry as text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub date: Option<Box<str>>,
        /// Source category as text from ClinPGx's `type`.
        #[cfg_attr(feature = "serde", serde(rename = "type"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub kind: Option<Box<str>>,
        /// Reported integer version.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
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
    /// Source-native PgxAnnotationDetail fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxAnnotationDetail {
        /// Published record identifier.
        pub id: crate::Identifier<i64>,
        /// ClinPGx accession for the annotation from ClinPGx's `accessionId`.
        #[cfg_attr(feature = "serde", serde(rename = "accessionId"))]
        pub accession_id: ClinPgxAccession,
        /// Reported allele and phenotype rows from ClinPGx's `allelePhenotypes`.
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
        pub conflicting_variant_annotation_ids: Box<[crate::Identifier<i64>]>,
        /// Annotation history entries.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub history: Box<[PgxAnnotationHistory]>,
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
        /// Source object class label from ClinPGx's `objCls`.
        #[cfg_attr(feature = "serde", serde(rename = "objCls"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub obj_cls: Option<Box<str>>,
        /// Flag indicating an override of the evidence level from ClinPGx's `overrideLevel`.
        #[cfg_attr(feature = "serde", serde(rename = "overrideLevel"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub override_level: Option<bool>,
        /// Pediatric flag as reported.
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
        /// Reported finite numeric score.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub score: Option<crate::FiniteNumber>,
        /// Text describing the score from ClinPGx's `scoreDetails`.
        #[cfg_attr(feature = "serde", serde(rename = "scoreDetails"))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub score_details: Option<Box<str>>,
        /// Annotation type labels.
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
