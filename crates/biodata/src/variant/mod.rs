//! Source-qualified variant values.
mod model;
pub use model::{
    Representation, RepresentationError, UncheckedNotation, UncheckedRepresentation, Variant,
};
mod notation;
pub use notation::{Expression, ExpressionError, ExpressionSyntax};
mod coding_change;
pub use coding_change::CodingChange;
mod predictor;
pub use predictor::VariantComponentNote;
pub use predictor::{PredictorContext, PredictorScore};
mod alphagenome;
pub use alphagenome::{
    AlphaGenomeBiosample, AlphaGenomeBiosampleType, AlphaGenomeDataType, AlphaGenomeEndedness,
    AlphaGenomeGene, AlphaGenomeNonfiniteKind, AlphaGenomeOntology, AlphaGenomeOntologyType,
    AlphaGenomeScalar, AlphaGenomeStrand, AlphaGenomeTrack, AlphaGenomeValue,
};
mod normalization;
pub use normalization::{
    HgvsNormalization, HgvsNormalizationField, HgvsNormalizationMessage, HgvsTranscriptFit,
};
mod cosmic;
pub use cosmic::CosmicRecord;
mod hotspot;
pub use hotspot::{HotspotAlternate, HotspotRecord};
mod transcript_annotation;
pub use transcript_annotation::VariantTranscript;
mod statement;
pub use statement::*;
mod population;
pub use population::{
    GenotypeFilter, GnomadCounts, GnomadPopulation, NoCountReason, PopulationDataType,
    PopulationFrequency, PopulationSex,
};
