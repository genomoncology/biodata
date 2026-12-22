//! What a panel target is on.
use super::{PanelExactChange, checked_record};
use crate::iscn::{Chromosome, SiteKind};
use crate::{
    Error, GeneRef, GenomicInterval, Position1, Stated, Text, TranscriptReference, UniProtAcc,
};

/// What a target is on. Only the part named here is looked at. An extension point.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PanelSubject {
    /// A gene, with how much of it is read.
    Gene(PanelGene),
    /// Some of a gene's exons.
    Exons(PanelStretch),
    /// Some of a gene's introns, as a list of rearrangements may name them.
    Introns(PanelStretch),
    /// Some of a gene's codons.
    Codons(PanelStretch),
    /// One exact change, and nothing else at its position.
    ExactChange(PanelExactChange),
    /// A named part of a gene that is no exon, such as its promoter.
    GenePart(PanelGenePart),
    /// A stretch of positions, zero-based and half-open, on a stated build.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "super::positions::read"))]
    Positions(
        #[cfg_attr(feature = "schema", schemars(schema_with = "super::positions::schema"))]
        GenomicInterval,
    ),
    /// A gene rearranged with any partner, or a definite pair of genes.
    RearrangedGene(PanelRearrangedGene),
    /// A stretch of chromosome bands, a whole arm or a whole chromosome.
    Bands(PanelBands),
    /// The product of a gene, such as a stain reads, by the name the source gives it.
    Protein(PanelProtein),
    /// A score for the whole sample, which is on no gene.
    Score(PanelScore),
}

impl PanelSubject {
    /// Refuse a value that no source can mean.
    pub(super) fn check(&self) -> Result<(), Error> {
        match self {
            Self::Positions(place) if place.build.is_none() => Err(Error::IntervalBuildAbsent),
            Self::Positions(place) if place.span.is_empty() => Err(Error::PanelPositionsEmpty),
            _ => Ok(()),
        }
    }
}

crate::wire_enum! { described
    /// How much of a gene a panel reads. An extension point.
    #[cfg_attr(feature = "schema", schemars(extend("x-enum-open" = true)))]
    PanelExtent {
        /// The whole gene, with its introns.
        WholeGene => "whole_gene",
        /// Every coding exon, without the splice sites beside them. A source that does not mention splice sites is recorded as this.
        CodingExons => "coding_exons",
        /// Every coding exon and the splice sites next to them: the two bases of the intron on each side. It promises nothing further into the intron, and nothing about untranslated exons. A source that states a wider margin is recorded as this too.
        CodingExonsAndSpliceSites => "coding_exons_and_splice_sites",
        /// Only part of the gene, and the source does not say which part.
        PartNotNamed => "part_not_named",
    }
}

crate::serde_object::object_record! {
    /// A gene, with how much of it a panel reads. Growable.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PanelGene {
        /// The gene's symbol, with any identifiers known for it.
        pub gene: GeneRef,
        /// How much of the gene is read. A gene listed with no word on this is not stated, never the whole gene.
        pub extent: Stated<PanelExtent>,
    }
}

checked_record! {
    /// A run of one gene's numbered exons, introns or codons. Exons 2 and 4 without exon 3 are two
    /// targets. Frozen.
    PanelStretch, PanelStretchFields {
        /// The gene's symbol, with any identifiers known for it.
        gene: GeneRef,
        /// The transcript the numbers count along. Without it, a number may name different bases in different transcripts.
        transcript: Stated<TranscriptReference>,
        /// The first number, counted from one.
        first: Position1,
        /// The last number, included.
        last: Position1,
    }
}
impl PanelStretch {
    /// Refuse a range that runs backwards.
    pub fn new(
        gene: GeneRef,
        transcript: Stated<TranscriptReference>,
        first: Position1,
        last: Position1,
    ) -> Result<Self, Error> {
        if first > last {
            return Err(Error::PanelStretchOrder);
        }
        Ok(Self {
            gene,
            transcript,
            first,
            last,
        })
    }
}

/// A part of a gene that is no exon. An extension point.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PanelPart {
    /// The promoter.
    Promoter,
    /// The untranslated region before the coding sequence.
    FivePrimeUtr,
    /// The untranslated region after the coding sequence.
    ThreePrimeUtr,
    /// A part this list does not name, in the source's words.
    Other(Text),
}

crate::serde_object::object_record! {
    /// A named part of a gene that is no exon. Growable.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PanelGenePart {
        /// The gene's symbol, with any identifiers known for it.
        pub gene: GeneRef,
        /// Which part of the gene is read.
        pub part: PanelPart,
    }
}

/// What a rearranged gene is joined to. Frozen.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum PanelPartner {
    /// Any gene, known or not.
    AnyGene,
    /// This gene. The pair has no order.
    Gene(GeneRef),
}

crate::serde_object::object_record! {
    /// A gene rearranged with any partner, or a definite pair of genes. Growable.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PanelRearrangedGene {
        /// The rearranged gene, or either gene of a definite pair.
        pub gene: GeneRef,
        /// What the gene is joined to. A list that names only the gene does not promise any partner.
        pub partner: Stated<PanelPartner>,
    }
}

checked_record! {
    /// A stretch of one chromosome, in ISCN's chromosomes, arms and bands.
    ///
    /// The same arm at both ends is the whole arm, and the short arm to the long arm is the whole
    /// chromosome. The ends stay in the source's order, which is not checked. Frozen.
    PanelBands, PanelBandsFields {
        /// The chromosome, never an unknown one.
        chromosome: Chromosome,
        /// Where the stretch starts: a band, an arm, the end of an arm, or the centromere.
        first: SiteKind,
        /// Where the stretch ends, included.
        last: SiteKind,
    }
}
impl PanelBands {
    /// Refuse a chromosome or an end that is unknown.
    pub fn new(chromosome: Chromosome, first: SiteKind, last: SiteKind) -> Result<Self, Error> {
        let known = match chromosome {
            Chromosome::Autosome(number) => (1..=22).contains(&number),
            Chromosome::X | Chromosome::Y => true,
            Chromosome::Unknown => false,
        };
        if !known || first == SiteKind::Unknown || last == SiteKind::Unknown {
            return Err(Error::PanelBandsInvalid);
        }
        Ok(Self {
            chromosome,
            first,
            last,
        })
    }
}

crate::serde_object::object_record! {
    /// A protein a panel looks for. Growable.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PanelProtein {
        /// The protein's name, as the source writes it.
        pub name: Text,
        /// The protein's UniProt accession.
        pub accession: Stated<UniProtAcc>,
    }
}

/// A score for the whole sample. An extension point.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PanelScore {
    /// Microsatellite instability.
    MicrosatelliteInstability,
    /// Tumor mutational burden.
    TumorMutationalBurden,
    /// Homologous recombination deficiency.
    HomologousRecombinationDeficiency,
    /// Genomic loss of heterozygosity.
    GenomicLossOfHeterozygosity,
    /// A score this list does not name, in the source's words.
    Other(Text),
}
