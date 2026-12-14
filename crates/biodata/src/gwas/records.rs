//! GWAS Catalog association, study, locus and ancestry records, kept as the Catalog states them.
use super::{GwasAssociationId, GwasStudyId, GwasTraitId, ScientificPValue};
use crate::{FiniteNumber, Pmid, SourceIdentifierNamespace, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One Catalog association with its traits, effect alleles, p-value and effect sizes, without clinical inference.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasAssociation {
        /// Catalog association number, written `association:N`.
        pub id: GwasAssociationId,
        /// Accession of the Catalog study that reported the association.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub study: Option<Text>,
        /// Trait wording the study authors reported, unchanged.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub traits: Box<[Text]>,
        /// Ontology terms the Catalog mapped the reported traits to, with whole labels.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub ontology_traits: Box<[GwasTrait]>,
        /// Every effect allele the Catalog lists, each paired with its dbSNP rsID.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub alleles: Box<[GwasEffectAllele]>,
        /// Effect alleles the Catalog identifies by a chromosome position or an HLA allele name instead of an rsID.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub catalog_alleles: Box<[GwasCatalogAllele]>,
        /// True when the Catalog reports the statistics for a multi-SNP haplotype as a whole.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "std::ops::Not::not"))]
        pub multi_snp_haplotype: bool,
        /// True when the Catalog reports the statistics for an interaction between SNPs.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "std::ops::Not::not"))]
        pub snp_interaction: bool,
        /// Reported p-value as a floating-point number; absent when it underflows and only the exact value survives.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub p_value: Option<FiniteNumber>,
        /// Reported p-value as exact mantissa and exponent, including values below the floating-point range.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub exact_p_value: Option<ScientificPValue>,
        /// First author of the reporting publication, as the Catalog credits it.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub author: Option<Text>,
        /// Genes the Catalog mapped near the association; author-reported genes are in the loci.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub mapped_genes: Box<[Text]>,
        /// Catalog mapping locations, with no assumed assembly or coordinate conversion.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub locations: Box<[Text]>,
        /// Lower bound of the reported confidence interval for the effect size.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub ci_lower: Option<FiniteNumber>,
        /// Upper bound of the reported confidence interval for the effect size.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub ci_upper: Option<FiniteNumber>,
        /// Beta coefficient wording, including its units and direction.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub beta: Option<Text>,
        /// Odds ratio per copy of the effect allele.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub odds_ratio: Option<FiniteNumber>,
        /// Risk allele frequency wording, unchanged, so `NR` stays not reported.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub risk_frequency: Option<Text>,
        /// Confidence interval wording the Catalog gives for the effect size.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub interval: Option<Text>,
        /// PubMed ID of the reporting publication.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub publication: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// Catalog effect allele paired with the dbSNP rsID it belongs to.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasEffectAllele {
        /// dbSNP reference SNP that carries the allele, such as `rs7329174`.
        pub rs_id: Text,
        /// Effect allele bases or wording; absent when the Catalog names none.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub allele: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// Effect allele paired with a Catalog identifier outside dbSNP.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasCatalogAllele {
        /// Chromosome position or HLA allele name exactly as the Catalog writes it.
        pub identifier: Text,
        /// Whether the identifier is a position or an HLA allele name.
        pub kind: GwasCatalogAlleleKind,
        /// Effect allele bases or wording; absent when the Catalog names none.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub allele: Option<Text>,
    }
}

crate::wire_enum! {
    described
    /// Syntax of a Catalog allele identifier outside dbSNP.
    GwasCatalogAlleleKind {
        #[doc = "Catalog chromosome and position with no inferred assembly."] Position => "position",
        #[doc = "Named HLA allele."] HlaAllele => "hla_allele"
    }
}

crate::serde_object::object_record! {
    custom
    /// Ontology term the Catalog mapped a trait to.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct GwasTrait {
        /// Ontology that issued the term, such as `EFO`; `unknown` when the term's spelling states none.
        pub namespace: SourceIdentifierNamespace,
        /// Ontology term spelled as the Catalog writes it, such as `EFO_0000305`.
        pub id: Text,
        /// Whole trait wording the ontology gives the term.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub label: Option<Text>,
    }
}

impl GwasTrait {
    /// Keep the whole term and state only the ontology its checked spelling names.
    pub fn new(id: Text) -> Self {
        let namespace = id
            .as_str()
            .parse::<GwasTraitId>()
            .ok()
            .and_then(|value| Text::new(value.namespace()).ok())
            .into();
        Self {
            namespace,
            id,
            label: None,
        }
    }
}

crate::serde_object::object_record! {
    /// Gene the study authors reported at a locus, never inferred from names or position.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasReportedGene {
        /// Gene symbol the authors reported.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub name: Option<Text>,
        /// Ensembl gene accessions the Catalog attaches to the reported gene.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub ensembl_ids: Box<[Text]>,
        /// NCBI Entrez gene numbers the Catalog attaches to the reported gene.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub entrez_ids: Box<[Text]>,
    }
}

crate::serde_object::object_record! {
    /// One association locus with its risk-allele wording and author-reported genes.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasLocus {
        /// Catalog's whole description of the locus, such as `Single variant`.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub description: Option<Text>,
        /// Strongest risk alleles written as rsID and allele, such as `rs7329174-G`.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub strongest_risk_alleles: Box<[Text]>,
        /// Genes the study authors reported at this locus.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub author_reported_genes: Box<[GwasReportedGene]>,
        /// Catalog web address of this locus record.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub source_url: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// Catalog study record; its sample descriptions and ancestry summaries are kept separate, never reconciled.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasStudy {
        /// Catalog study accession, such as `GCST000035`.
        pub id: GwasStudyId,
        /// True when the Catalog lists the study as unpublished.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "std::ops::Not::not"))]
        pub unpublished: bool,
        /// PubMed ID of the study's publication.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub publication: Option<Pmid>,
        /// Disease or trait wording the study reported.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub reported_traits: Box<[Text]>,
        /// Every ontology term the Catalog mapped the study's traits to.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub ontology_traits: Box<[GwasTrait]>,
        /// Whole description of the discovery sample.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub initial_sample_description: Option<Text>,
        /// Whole description of the replication sample.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub replication_sample_description: Option<Text>,
        /// Sample sizes by ancestry that the Catalog lists for an unpublished study.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub samples: Box<[GwasStudySample]>,
        /// Catalog summaries of the discovery sample's ancestry.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub discovery_ancestries: Box<[Text]>,
        /// Catalog summaries of the replication sample's ancestry.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub replication_ancestries: Box<[Text]>,
        /// Genotyping methods the study used, such as `Genome-wide genotyping array`.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub genotyping_technologies: Box<[Text]>,
        /// Number of SNPs the Catalog lists for the study; absent differs from zero.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub snp_count: Option<u64>,
        /// Description of the genotyping platforms the study used.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub platforms: Option<Text>,
        /// Makers of the genotyping arrays the study used.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "crate::absent_or_empty"))]
        pub array_manufacturers: Option<Box<[Text]>>,
        /// Whether the Catalog marks the study as testing gene-environment interaction.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub gxe: Option<bool>,
        /// Whether the Catalog marks the study as testing gene-gene interaction.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub gxg: Option<bool>,
        /// Whether the Catalog marks the study's genotypes as imputed.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub imputed: Option<bool>,
        /// Whether the Catalog marks the study's samples as pooled.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub pooled: Option<bool>,
        /// Whether the Catalog marks the study as curated at a user's request.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub user_requested: Option<bool>,
        /// Whether the Catalog lists summary statistics for the study; grants no download or reuse permission.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub summary_statistics_available: Option<bool>,
        /// Web address of the study's summary statistics; not a local download.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub summary_statistics_url: Option<Text>,
        /// Web address of the terms that apply to the study's data, with no reuse grant inferred.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub license_url: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// An ancestry category and the sample size the Catalog lists for it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasStudySample {
        /// Catalog ancestry category, such as `European`.
        pub ancestry: Text,
        /// Number of individuals in that ancestry category.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: u64,
    }
}

crate::serde_object::object_record! {
    /// Country, area and region wording the Catalog gives for a sample's origin or recruitment.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasCountry {
        /// Country wording, including `NR` for not reported.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub country: Option<Text>,
        /// Major geographic area the Catalog assigns to the country.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub major_area: Option<Text>,
        /// Geographic region the Catalog assigns to the country.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub region: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// One Catalog ancestry row for a study stage; rows are independent and their counts are never summed.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GwasAncestry {
        /// Study stage the row describes, discovery or replication, in the Catalog's wording.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub stage: Option<Text>,
        /// Number of individuals the row counts; no unique-person total is implied.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub number_of_individuals: Option<u64>,
        /// Catalog ancestry categories for the row, such as `European`.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub ancestry_groups: Box<[Text]>,
        /// Countries the sampled individuals come from.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub country_of_origin: Box<[GwasCountry]>,
        /// Countries where the individuals were recruited.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub country_of_recruitment: Box<[GwasCountry]>,
        /// Catalog web address of this ancestry row.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub source_url: Text,
    }
}
