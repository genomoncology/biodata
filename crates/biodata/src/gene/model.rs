use super::{GeneStatus, HgncStatus, LocusGroup, LocusType, MatchKind, Summary};
use crate::Mane;
use crate::{
    EnsemblGeneId, GeneLocation, GeneSymbol, GenomicInterval, HgncId, NcbiGeneId, OmimId, Text,
    UniProtAcc,
};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// Human gene identity and whole source annotations, independent of response cards.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Gene {
        /// Stable identifier assigned by HGNC in HGNC:number form.
        pub hgnc_id: HgncId,
        /// Source-preserved symbol.
        pub symbol: GeneSymbol,
        /// NCBI Gene identifier, if stated.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub entrez_id: Option<NcbiGeneId>,
        /// Ensembl gene identifier, if stated.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub ensembl_id: Option<EnsemblGeneId>,
        /// HGNC record status, absent if HGNC gave one outside the listed statuses.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub status: Option<GeneStatus>,
        /// HGNC record status outside the listed statuses, kept as HGNC spells it while status
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_status: Option<Text>,
        /// HGNC locus group.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub locus_group: Option<LocusGroup>,
        /// HGNC locus group outside the listed groups, kept as HGNC spells it while locus_group
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_locus_group: Option<Text>,
        /// HGNC locus type, if stated and recognized.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub locus_type: Option<LocusType>,
        /// HGNC locus type outside the listed types, kept as HGNC spells it while locus_type
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_locus_type: Option<Text>,
        /// Source-stated location, including unparsed publisher text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub location: Option<GeneLocation>,
        /// All stated previous symbols.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub previous_symbols: Box<[GeneSymbol]>,
        /// All stated HGNC aliases.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub aliases: Box<[Text]>,
        /// All stated UniProt base accessions.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub uniprot: Box<[UniProtAcc]>,
        /// All stated OMIM identifiers.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub omim: Box<[OmimId]>,
        /// Versioned MANE Select transcript pair, if stated.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub mane: Box<[Mane]>,
        /// Source intervals with explicit assembly and counting rule.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub spans: Box<[GenomicInterval]>,
        /// Gene name.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Text>,
        /// Whole attributed summary, if stated.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub summary: Option<Summary>,
    }
}
crate::serde_object::object_record! {
    /// The HGNC values a gene search row shows: identity, name, locus group, location and
    /// status. `Gene` holds these with the rest of the gene's identity and annotations.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GeneSearchRow {
        /// Stable identifier assigned by HGNC in HGNC:number form.
        pub hgnc_id: HgncId,
        /// Source-preserved symbol.
        pub symbol: GeneSymbol,
        /// HGNC locus group.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub locus_group: Option<LocusGroup>,
        /// HGNC locus group outside the listed groups, kept as HGNC spells it while locus_group
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_locus_group: Option<Text>,
        /// Source-stated location, including unparsed publisher text.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub location: Option<GeneLocation>,
        /// HGNC record status, absent if HGNC gave one outside the listed statuses.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub status: Option<GeneStatus>,
        /// HGNC record status outside the listed statuses, kept as HGNC spells it while status
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_status: Option<Text>,
        /// Gene name.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// How a gene input matched a source's gene record, and the source's text that matched.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GeneMatch {
        /// Which of the record's values held the matching text, such as a previous symbol or an
        /// alias.
        pub kind: MatchKind,
        /// The record's value that matched the input, such as a symbol, alias or band, as the
        /// source writes it.
        pub text: Text,
    }
}
impl From<Gene> for GeneSearchRow {
    /// Keep the values a search row shows and drop the rest of the gene.
    fn from(gene: Gene) -> Self {
        Self {
            hgnc_id: gene.hgnc_id,
            symbol: gene.symbol,
            locus_group: gene.locus_group,
            unlisted_locus_group: gene.unlisted_locus_group,
            location: gene.location,
            status: gene.status,
            unlisted_status: gene.unlisted_status,
            name: gene.name,
        }
    }
}
impl From<&Gene> for GeneSearchRow {
    /// Copy the values a search row shows from a gene.
    fn from(gene: &Gene) -> Self {
        Self {
            hgnc_id: gene.hgnc_id,
            symbol: gene.symbol.clone(),
            locus_group: gene.locus_group,
            unlisted_locus_group: gene.unlisted_locus_group.clone(),
            location: gene.location.clone(),
            status: gene.status,
            unlisted_status: gene.unlisted_status.clone(),
            name: gene.name.clone(),
        }
    }
}
crate::serde_object::object_record! {
    /// One withdrawn HGNC record and the records HGNC says it was merged into.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct WithdrawnGene {
        /// HGNC identifier the withdrawn record had.
        pub hgnc_id: HgncId,
        /// Symbol the withdrawn record had.
        pub symbol: GeneSymbol,
        /// Status HGNC's withdrawn file gives the record, absent if HGNC gave one outside the
        /// listed statuses.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub hgnc_status: Option<HgncStatus>,
        /// Withdrawn-file status outside the listed statuses, kept as HGNC spells it while
        /// hgnc_status stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_hgnc_status: Option<Text>,
        /// Every HGNC record the withdrawn file names as a merge destination.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub merged_into: Box<[HgncId]>,
    }
}
