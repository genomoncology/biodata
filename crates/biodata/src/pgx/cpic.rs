use crate::{ClinPgxAccession, Curie, EnsemblGeneId, GeneSymbol, HgncId, NcbiGeneId, Pmid};
#[cfg(feature = "serde")]
use serde::Serialize;
use std::collections::BTreeMap;
crate::serde_object::object_record! {
    /// CPIC gene symbol, database cross-references and the lookup method associated with the gene.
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
        /// Method CPIC uses to look up the gene result for prescribing guidance.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub lookupmethod: Option<Box<str>>,
        /// Integer revision of this CPIC record.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub version: Option<i64>,
    }
}
crate::serde_object::object_record! {
    /// CPIC record linking a gene to a drug, with related guidance and evidence classifications.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxPair {
        /// Numeric identifier for the gene-drug pair.
        pub pairid: crate::SourceIdentifier<i64>,
        /// Drug identifier in prefix:local form.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugid: Option<Curie>,
        /// Name of the drug to which the record applies.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugname: Option<Box<str>>,
        /// Gene symbol supplied by CPIC.
        pub genesymbol: GeneSymbol,
        /// Title of the CPIC prescribing guideline covering the record.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelinename: Option<Box<str>>,
        /// Web address of the published CPIC prescribing guideline.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelineurl: Option<Box<str>>,
        /// CPIC's gene-drug actionability category for the pair.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub cpiclevel: Option<Box<str>>,
        /// ClinPGx evidence level associated with the gene-drug pair.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub clinpgxlevel: Option<Box<str>>,
        /// CPIC's assessment of whether pharmacogenetic testing is appropriate for this pair.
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
    /// CPIC prescribing recommendation matched by a gene-keyed lookup.
    /// ```compile_fail
    /// fn interpret(value: biodata::PgxRecommendation) -> biodata::Statement { value }
    /// ```
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxRecommendation {
        /// Numeric recommendation identifier.
        pub recommendationid: crate::SourceIdentifier<i64>,
        /// Gene result CPIC matches to select this recommendation, keyed by gene: a phenotype such as Poor Metabolizer, an activity score, or an allele status.
        pub lookupkey: BTreeMap<super::PgxGeneKey, Box<str>>,
        /// Name of the drug to which the record applies.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugname: Option<Box<str>>,
        /// Title of the CPIC prescribing guideline covering the record.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelinename: Option<Box<str>>,
        /// Web address of the published CPIC prescribing guideline.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelineurl: Option<Box<str>>,
        /// Implication text keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub implications: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// CPIC prescribing guidance for the drug and matched gene results.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugrecommendation: Option<Box<str>>,
        /// Strength category assigned to the prescribing recommendation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub classification: Option<Box<str>>,
        /// Phenotype labels keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub phenotypes: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Activity score values for the gene results used by the recommendation, keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub activityscore: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Population to which the recommendation applies.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub population: Option<Box<str>>,
        /// Comments supplied by CPIC.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub comments: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// CPIC recommendation for a specific drug, with its lookup values and recommendation details.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxDrugRecommendation {
        /// Numeric recommendation row identifier.
        pub id: crate::SourceIdentifier<i64>,
        /// Numeric guideline identifier.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub guidelineid: Option<crate::SourceIdentifier<i64>>,
        /// Drug identifier in prefix:local form.
        pub drugid: Curie,
        /// Implication text keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub implications: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// CPIC prescribing guidance for the drug and matched gene results.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub drugrecommendation: Option<Box<str>>,
        /// Strength category assigned to the prescribing recommendation.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub classification: Option<Box<str>>,
        /// Phenotype labels keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub phenotypes: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Activity score values for the gene results used by the recommendation, keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub activityscore: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Allele status text keyed by gene.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub allelestatus: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
        /// Gene result CPIC matches to select this recommendation, keyed by gene: a phenotype such as Poor Metabolizer, an activity score, or an allele status.
        pub lookupkey: BTreeMap<super::PgxGeneKey, Box<str>>,
        /// Population to which the recommendation applies.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub population: Option<Box<str>>,
        /// Comments supplied by CPIC.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub comments: Option<Box<str>>,
        /// Integer revision of this CPIC record.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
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
    /// Gene listed for a CPIC guideline, with a link when supplied.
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
    /// CPIC guideline name, URL and the drugs and genes it covers.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxGuidelineReference {
        /// Title of the CPIC prescribing guideline covering the record.
        pub guideline_name: Box<str>,
        /// Web address of the published CPIC prescribing guideline.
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
    /// CPIC lookup result describing a diplotype, its allele functions and the resulting gene-level activity or phenotype.
    /// ```compile_fail
    /// fn interpret(value: biodata::PgxDiplotypeResult) -> biodata::Statement { value }
    /// ```
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxDiplotypeResult {
        /// Gene symbol supplied by CPIC.
        pub genesymbol: GeneSymbol,
        /// Pair of alleles used for the CPIC lookup.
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
        /// Combined activity score for the two alleles, stored as text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub totalactivityscore: Option<Box<str>>,
        /// Description of the diplotype result.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Box<str>>,
        /// Allele counts grouped by gene and allele label.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub diplotypekey: Option<BTreeMap<super::PgxGeneKey, BTreeMap<Box<str>, u32>>>,
        /// Gene-level result associated with the diplotype, such as a metabolizer phenotype.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub generesult: Option<Box<str>>,
        /// Electronic health record priority text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub ehrpriority: Option<Box<str>>,
        /// Consultation text supplied by CPIC.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub consultationtext: Option<Box<str>>,
        /// Gene result CPIC uses to look up recommendations for this diplotype, keyed by gene: a phenotype such as Poor Metabolizer, an activity score, or an allele status.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub lookupkey: Option<BTreeMap<super::PgxGeneKey, Box<str>>>,
    }
}
crate::serde_object::object_record! {
    /// One drug in CPIC's drug list: the name CPIC files its gene-drug pairs under, and its ClinPGx accession.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PgxDrugIdentity {
        /// Drug name as CPIC's drug list states it.
        pub name: Box<str>,
        /// ClinPGx accession CPIC records for the drug.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub clinpgxid: Option<ClinPgxAccession>,
    }
}

/// A phenotype as CPIC words it for one gene, such as `Poor Metabolizer`; wording CPIC adds
/// later is kept as text, never refused.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PgxPhenotype(Box<str>);
impl PgxPhenotype {
    /// Borrow the phenotype as CPIC wrote it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl From<&str> for PgxPhenotype {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}
impl From<String> for PgxPhenotype {
    fn from(value: String) -> Self {
        Self(value.into_boxed_str())
    }
}
impl From<Box<str>> for PgxPhenotype {
    fn from(value: Box<str>) -> Self {
        Self(value)
    }
}
impl std::fmt::Display for PgxPhenotype {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for PgxPhenotype {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "PgxPhenotype".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A phenotype as CPIC words it for one gene, such as Poor Metabolizer; wording CPIC adds later is kept as text."
        })
    }
}
