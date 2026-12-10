//! ClinGen dosage, actionability and region curations as the publisher states them.
use crate::{Pmid, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// A gene's row in ClinGen's gene dosage summary: both assessments and their date.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinGenDosage {
        /// Haploinsufficiency (copy loss) assessment in ClinGen's words, when a dosage row exists.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub haploinsufficiency: Option<Text>,
        /// Triplosensitivity (copy gain) assessment in ClinGen's words, when a dosage row exists.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub triplosensitivity: Option<Text>,
        /// Date ClinGen gives for the dosage assessment, spelled as ClinGen spells it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dosage_date: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Evidence from ClinGen's detailed gene dosage file for one direction, copy loss or gain.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinGenGeneDosage {
        /// Dosage score ClinGen published, when evaluated; zero means no evidence.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub score: Option<u32>,
        /// PubMed identifiers of the supporting papers, in ClinGen's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub pmids: Box<[Pmid]>,
    }
}
crate::serde_object::object_record! {
    /// One gene-condition row from a ClinGen actionability score summary.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinGenActionabilityRow {
        /// Condition named by the working group, in its own words.
        pub disease: Text,
        /// Curation status as published, including retractions.
        pub status: Text,
        /// Published status of the early rule-out stage.
        pub early_rule_out: Text,
        /// Link to the working group's evidence summary report.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub report_url: Text,
        /// The outcome and intervention, when the working group scored one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub pair: Option<ClinGenActionabilityPair>,
    }
}
crate::serde_object::object_record! {
    /// A published outcome-intervention pair and its working group scores.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinGenActionabilityPair {
        /// Health outcome the working group scored.
        pub outcome: Text,
        /// Intervention the working group scored for that outcome.
        pub intervention: Text,
        /// Severity score as published.
        pub severity: Text,
        /// Likelihood score and evidence grade as published.
        pub likelihood: Text,
        /// Score for how burdensome or risky the intervention is, as published.
        pub nature_of_intervention: Text,
        /// Effectiveness score and evidence grade as published.
        pub effectiveness: Text,
        /// Total score and evidence grades as published.
        pub overall: Text,
    }
}
crate::serde_object::object_record! {
    /// One ClinGen region dosage curation (an ISCA region) from the GRCh38 region file.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinGenRegion {
        /// ClinGen ISCA region identifier, such as ISCA-37400.
        pub id: Text,
        /// Region name in ClinGen's words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Chromosome band ClinGen gives for the region, such as 16p11.2.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub cytoband: Option<Text>,
        /// GRCh38 location as published, such as chr16:29638676-30188531.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub location: Option<Text>,
        /// Haploinsufficiency (copy loss) assessment.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub haploinsufficiency: Option<ClinGenRegionDosage>,
        /// Triplosensitivity (copy gain) assessment.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub triplosensitivity: Option<ClinGenRegionDosage>,
        /// Date ClinGen last evaluated the region, spelled as ClinGen spells it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub date: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One ClinGen region dosage assessment.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinGenRegionDosage {
        /// ClinGen score: 0 no evidence, 1 little, 2 some, 3 sufficient evidence for dosage pathogenicity, 30 autosomal recessive, 40 dosage sensitivity unlikely.
        pub score: u32,
        /// ClinGen's wording of what the score means.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Text>,
        /// PubMed identifiers of the supporting papers, in ClinGen's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub pmids: Box<[Pmid]>,
        /// Disease the assessment names, usually a MONDO identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disease_id: Option<Text>,
    }
}
