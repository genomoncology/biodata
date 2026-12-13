//! A curated cancer knowledge base's annotation of one variant, in neutral names.
//!
//! These are shapes only. A knowledge base's own content is licensed by its publisher, so no
//! value from one appears in this crate or its tests.
use super::{Curie, Statement, Term};
use crate::{DiseaseConcept, GeneSymbol, Pmid, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// A knowledge base's entry for one variant: the gene and alteration it resolved, its data release and its curation flags.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CuratedVariant {
        /// Gene the knowledge base resolved, without a genomic or protein conversion.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub hugo_symbol: Option<GeneSymbol>,
        /// Protein alteration the knowledge base resolved, as it spells it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub alteration: Option<Text>,
        /// Data release the annotation comes from.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub data_version: Option<Text>,
        /// Release date as the knowledge base spells it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub last_update: Option<Text>,
        /// Whether the knowledge base curates this exact variant; never a clinical conclusion.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub variant_exist: Option<bool>,
        /// Whether the knowledge base curates the gene.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene_exist: Option<bool>,
        /// Whether the knowledge base lists the variant as investigated with unknown significance.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub vus: Option<bool>,
        /// Whether the knowledge base marks the variant as a hotspot; no actionability follows from it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub hotspot: Option<bool>,
        /// Whether the knowledge base curates the alternate allele.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub allele_exist: Option<bool>,
    }
}

crate::serde_object::object_record! {
    custom
    /// A therapeutic, diagnostic or prognostic implication a knowledge base states for an alteration group in a tumor type.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CuratedImplication {
        /// Evidence level the knowledge base assigns, without a clinical reading.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub level: Option<Term>,
        /// Tumor type the implication applies to, as the knowledge base names it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub tumor_type: Option<DiseaseConcept>,
        /// Drugs the implication names, in the knowledge base's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub drugs: Box<[DrugConcept]>,
        /// Alteration names the implication covers, which may name a group rather than one variant.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub alterations: Box<[Text]>,
        /// The implication as a common statement, absent while its alteration group has no common subject.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub statement: Option<Box<Statement>>,
        /// True when the alteration group fits no common subject, so no statement is given.
        #[cfg_attr(feature = "serde", serde(default = "unmapped"))]
        pub statement_unmapped: bool,
        /// PubMed identifiers the implication cites.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub citations: Box<[Pmid]>,
        /// Citations given as text and a link rather than a PubMed identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub abstracts: Box<[TextCitation]>,
        /// The knowledge base's description, untrimmed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Tumor types the knowledge base excludes from the implication.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub excluded_tumor_types: Box<[DiseaseConcept]>,
        /// Approved indication labels the knowledge base lists.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub approved_indications: Box<[Text]>,
        /// FDA level label the knowledge base assigns, separate from its evidence level.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub fda_level: Option<Term>,
    }
}

impl Default for CuratedImplication {
    fn default() -> Self {
        Self {
            level: None,
            tumor_type: None,
            drugs: Box::default(),
            alterations: Box::default(),
            statement: None,
            statement_unmapped: unmapped(),
            citations: Box::default(),
            abstracts: Box::default(),
            description: None,
            excluded_tumor_types: Box::default(),
            approved_indications: Box::default(),
            fda_level: None,
        }
    }
}

fn unmapped() -> bool {
    true
}

crate::serde_object::object_record! {
    /// A citation given as text and a link rather than a PubMed identifier, such as a meeting abstract.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TextCitation {
        /// Whole citation text, untrimmed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub text: Option<Box<str>>,
        /// Link to the cited work.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub link: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// A drug whose label and identifier are supplied independently.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugConcept {
        /// Drug identifier the source states, such as an NCI Thesaurus code.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub id: Option<Curie>,
        /// Drug name as the source gives it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}
