use crate::{ClinPgxAccession, Curie, EnsemblGeneId, GeneSymbol, HgncId, NcbiGeneId, Pmid};
#[cfg(feature = "serde")]
use serde::Serialize;
use std::collections::BTreeMap;
crate::serde_object::object_record! {
    /// Source-native PgxGeneIdentity fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxGeneIdentity {
        /// Gene symbol supplied by CPIC.
        pub symbol: GeneSymbol,
        /// HGNC gene identifier.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub hgncid: Option<HgncId>,
        /// Numeric NCBI Gene identifier.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub ncbiid: Option<NcbiGeneId>,
        /// Ensembl gene accession.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub ensemblid: Option<EnsemblGeneId>,
        /// ClinPGx accession.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub clinpgxid: Option<ClinPgxAccession>,
        /// Lookup method label.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub lookupmethod: Option<Box<str>>,
        /// Reported integer version.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub version: Option<i64>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxPair fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxPair {
        /// Numeric identifier for the gene-drug pair.
        pub pairid: crate::Identifier<i64>,
        /// Drug identifier in prefix:local form.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugid: Option<Curie>,
        /// Reported drug name.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugname: Option<Box<str>>,
        /// Gene symbol supplied by CPIC.
        pub genesymbol: GeneSymbol,
        /// Name of the guideline.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelinename: Option<Box<str>>,
        /// URL of the guideline.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelineurl: Option<Box<str>>,
        /// Reported CPIC level.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub cpiclevel: Option<Box<str>>,
        /// Reported ClinPGx level.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub clinpgxlevel: Option<Box<str>>,
        /// Reported pharmacogenetic testing text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub pgxtesting: Option<Box<str>>,
        /// PubMed identifiers cited for the pair.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub pmids: Option<Box<[Pmid]>>,
        /// Source text indicating use in a recommendation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub usedforrecommendation: Option<Box<str>>,
        /// Flag indicating whether the pair is provisional.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub provisional: Option<bool>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxRecommendation fields; no clinical interpretation.
    /// ```compile_fail
    /// fn interpret(value: biodata::PgxRecommendation) -> biodata::Statement { value }
    /// ```
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxRecommendation {
        /// Numeric recommendation identifier.
        pub recommendationid: crate::Identifier<i64>,
        /// Lookup keys as text, keyed by gene.
        pub lookupkey: BTreeMap<super::PgxGeneKey, Box<str>>,
        /// Reported drug name.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugname: Option<Box<str>>,
        /// Name of the guideline.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelinename: Option<Box<str>>,
        /// URL of the guideline.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelineurl: Option<Box<str>>,
        /// Implication text keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub implications: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Drug recommendation text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugrecommendation: Option<Box<str>>,
        /// Reported recommendation classification.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub classification: Option<Box<str>>,
        /// Phenotype labels keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub phenotypes: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Reported activity scores as text, keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub activityscore: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Reported population text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub population: Option<Box<str>>,
        /// Comments supplied by CPIC.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub comments: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxDrugRecommendation fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxDrugRecommendation {
        /// Numeric recommendation row identifier.
        pub id: crate::Identifier<i64>,
        /// Numeric guideline identifier.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelineid: Option<crate::Identifier<i64>>,
        /// Drug identifier in prefix:local form.
        pub drugid: Curie,
        /// Implication text keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub implications: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Drug recommendation text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugrecommendation: Option<Box<str>>,
        /// Reported recommendation classification.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub classification: Option<Box<str>>,
        /// Phenotype labels keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub phenotypes: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Reported activity scores as text, keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub activityscore: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Allele status text keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub allelestatus: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Lookup keys as text, keyed by gene.
        pub lookupkey: BTreeMap<super::PgxGeneKey, Box<str>>,
        /// Reported population text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub population: Option<Box<str>>,
        /// Comments supplied by CPIC.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub comments: Option<Box<str>>,
        /// Reported integer version.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub version: Option<i64>,
        /// Flag indicating whether dosing information is available.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub dosinginformation: Option<bool>,
        /// Flag indicating whether an alternate drug is available.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub alternatedrugavailable: Option<bool>,
        /// Flag indicating whether other prescribing guidance is available.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub otherprescribingguidance: Option<bool>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxGuidelineGene fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxGuidelineGene {
        /// URL for the gene's guideline entry.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub url: Option<Box<str>>,
        /// Gene symbol supplied by CPIC.
        pub symbol: GeneSymbol,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxGuidelineReference fields; no clinical interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxGuidelineReference {
        /// Name of the guideline.
        pub guideline_name: Box<str>,
        /// URL of the guideline.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guideline_url: Option<Box<str>>,
        /// Drug names listed for the guideline.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub drugs: Box<[Box<str>]>,
        /// Gene entries listed for the guideline.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub genes: Box<[PgxGuidelineGene]>,
    }
}
crate::serde_object::object_record! {
    /// Source-native PgxDiplotypeResult fields; no clinical interpretation.
    /// ```compile_fail
    /// fn interpret(value: biodata::PgxDiplotypeResult) -> biodata::Statement { value }
    /// ```
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxDiplotypeResult {
        /// Gene symbol supplied by CPIC.
        pub genesymbol: GeneSymbol,
        /// Reported diplotype text.
        pub diplotype: Box<str>,
        /// Function label for the first allele.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub function1: Option<Box<str>>,
        /// Function label for the second allele.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub function2: Option<Box<str>>,
        /// Activity value for the first allele as text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub activityvalue1: Option<Box<str>>,
        /// Activity value for the second allele as text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub activityvalue2: Option<Box<str>>,
        /// Reported total activity score as text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub totalactivityscore: Option<Box<str>>,
        /// Description of the diplotype result.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Box<str>>,
        /// Allele counts grouped by gene and allele label.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub diplotypekey: Option<BTreeMap<super::PgxGeneKey, BTreeMap<Box<str>, u32>>>,
        /// Reported gene result text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub generesult: Option<Box<str>>,
        /// Electronic health record priority text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub ehrpriority: Option<Box<str>>,
        /// Consultation text supplied by CPIC.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub consultationtext: Option<Box<str>>,
        /// Lookup keys as text, keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub lookupkey: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
    }
}
