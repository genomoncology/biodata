#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod frozen_api;
pub mod safe_integer;
mod serde_object;

pub use id::{Doi, EuropePmcId, Pmcid, Pmid, SemanticScholarId};

mod source_identifier;
pub use source_identifier::{SourceIdentifier, SourceIdentifierNamespace};

mod source_text_value;
pub use source_text_value::DocumentText;
pub use source_text_value::SourceText;
mod ontology_id;
mod source_text;

pub use ontology_id::{MondoId, NcitId};

pub use source_text::{HgvsText, PartialDate, SourceTextError, Text, TextError};
mod publisher_date;
pub use publisher_date::PublisherDate;

mod error;
mod id;
mod macros;
#[cfg(feature = "schema")]
#[doc(hidden)]
pub mod schema_pattern;

pub use error::Error;
pub use id::{ChromosomeArm, Cytoband, EnsemblGeneId, UniProtAcc};

mod gene;
pub use gene::GeneSearchRow;
pub use gene::{
    CancerPtpm, CivicGene, ClinGenActionabilityPair, ClinGenActionabilityRow, ClinGenDosage,
    ClinGenDosageAssessment, ClinGenRegion, Constraint, GeneExpression, Oncokb, OncokbCard,
    OncokbGeneType, OncokbTranscript, RnaAbundance, RnaUnit, TissueNtpm, WithdrawnGene,
};
pub use gene::{
    Gene, GeneLocation, GeneLocationKind, GeneStatus, HgncStatus, LocusGroup, LocusType, MatchKind,
    SourceGeneRef, Summary, SummarySource,
};
pub use gene::{GeneMatch, OncokbText};

mod markdown;
pub use markdown::Markdown;

mod variant;
pub use variant::{
    Representation, RepresentationError, UncheckedNotation, UncheckedRepresentation, Variant,
};

pub use variant::CodingChange;

pub use variant::{Expression, ExpressionError, ExpressionSyntax};

mod trial;

pub use trial::{CtgovStudyType, CtgovTrialPhase, CtgovTrialStatus, NctId, TrialSex};

mod trial_detail;
pub use trial_detail::{
    TrialAgeBound, TrialArm, TrialEligibility, TrialIdentifier, TrialIntervention, TrialOutcome,
    TrialOutcomeKind, TrialProtocol, TrialProtocolSummary,
};

pub use trial_detail::{TrialDate, TrialDateKind};

pub use trial_detail::{TrialArmKind, TrialInterventionKind};

mod trial_sites;
pub use trial_sites::{
    TrialContact, TrialContactRole, TrialCoordinates, TrialLocation, TrialOfficial,
    TrialOfficialRole, TrialSiteStatus,
};

mod trial_publications;

pub use trial_publications::TrialDocumentCover;
pub use trial_publications::{TrialDocument, TrialReference, TrialReferenceKind};
mod trial_upload_time;
pub use trial_upload_time::TrialUploadTime;
mod trial_nci;
pub use trial_nci::NciTrialText;
pub use trial_nci::{
    NciTrialPhase, NciTrialStatus, TrialBiomarker, TrialCodedArm, TrialCodedOutcome,
    TrialCriterion, TrialDisease, TrialDiseaseRef, TrialInterventionConcept, TrialSiteSummary,
    TrialStructuredEligibility,
};
mod trial_organization;
pub use trial_organization::TrialOrganization;
mod biomarker;
pub use biomarker::{BiomarkerConcept, BiomarkerConceptDetail};
mod trial_results;
pub use trial_results::{
    TrialAdverseEvents, TrialBaseline, TrialBaselineMeasure, TrialEnrollment, TrialEvent,
    TrialEventGroup, TrialEventStats, TrialFlowAchievement, TrialFlowDrop, TrialFlowMilestone,
    TrialFlowPeriod, TrialFlowReason, TrialParticipantFlow, TrialPostedOutcome,
    TrialResultAnalysis, TrialResultCategory, TrialResultClass, TrialResultCount,
    TrialResultDenominator, TrialResultGroup, TrialResultMeasurement, TrialResultRecord,
};

pub use variant::{
    AcmgAmp2015Code, AmpAscoCap2017LevelCode, AmpAscoCap2017TierCode, Attribution,
    CivicEvidenceLevelCode, ClingenCgcVicc2022Code, ClingenLowPenetrance2024Code, ClinvarHaplotype,
    ClinvarHaplotypeMember, Curie, Direction, FrameworkCode, OncokbLevelCode,
    OncokbOncogenicityCode, Predicate, ProfileExpression, ProfileNode, Proposition, SourceConcept,
    Statement, Term, VariantRef,
};

pub use variant::{
    AssertionAssessment, AssertionCondition, AssertionConditionRelationship, AssertionDetail,
    AssertionDocument, AssertionKind, AssertionObservation, ClinvarIncluded,
    ClinvarSummaryClassification, ClinvarVariationTitle, SourceReference, SourceReferenceRole,
    SourceReferenceSystem, UnmappedAssertion, VariantAssertion,
};

mod civic_rating;
pub use civic_rating::CivicRating;

pub use variant::{
    CivicDirection, CivicFeatureType, CivicKind, CivicMember, CivicNativeClaim, CivicProfile,
    CivicProfileName, CivicSignificance, CivicStatement, CivicStatus, CivicTherapy,
    CivicTherapyInteractionType, CuratedImplication, CuratedVariant, DrugConcept, PublisherRecord,
    TextCitation,
};
pub use variant::{
    GenotypeFilter, GnomadCounts, GnomadPopulation, NoCountReason, PopulationDataType,
    PopulationFrequency, PopulationSex,
};

mod number;
pub use number::{ExpectedCount, Fraction, WithUnit};

pub use variant::PredictorScore;
pub use variant::VariantComponentNote;
pub use variant::{
    AlphaGenomeBiosample, AlphaGenomeBiosampleType, AlphaGenomeDataType, AlphaGenomeEndedness,
    AlphaGenomeGene, AlphaGenomeNonfiniteKind, AlphaGenomeOntology, AlphaGenomeOntologyType,
    AlphaGenomeScalar, AlphaGenomeStrand, AlphaGenomeTrack, AlphaGenomeValue, CosmicRecord,
    HotspotAlternate, HotspotRecord, PredictorContext, VariantTranscript,
};
pub use variant::{
    HgvsNormalization, HgvsNormalizationField, HgvsNormalizationMessage, HgvsTranscriptFit,
};

mod license;
pub use license::License;

mod article;
pub use article::{
    AbstractPart, Article, ArticleCitation, ArticleIdentity, MeshHeading, MeshQualifier,
    PublicationRelation, PublicationRelationDirection, PublicationRelationKind, PublicationType,
};
pub use article::{
    Affiliation, ArticleAccess, ArticleBodyBlock, ArticleBodyContext, ArticleBodyExcerpt,
    ArticleBodyPart, ArticleBodyPartKind, ArticleFrontMatter, ArticleParagraph, ArticleReference,
    CitationClassification, CitationContext, LitVarId, SupplementSheet, SupplementSheetRow,
};
pub use article::{
    AnnotatedEntity, AnnotationKind, ArticleCitationCounts, ArticleIndexing, ArticleSentence,
    ArticleTldr, CitationIntent, FigureCaption, LitVarCandidate, PmcRecordVersion, SupplementFile,
    SupplementFileKind,
};
pub use article::{SupplementCellText, SupplementUrl};

mod disease;
pub use disease::{ClinGenSop, ClinGenValidity, GenccSubmission};
pub use disease::{
    Disease, DiseaseAssociation, DiseaseAssociationQualifier, DiseaseAssociationReference,
    DiseaseConcept, DiseaseEndpoint, DiseaseRelation, DiseaseStatistic, DiseaseSynonym,
    StatisticEstimate, StatisticSelector,
};
pub use disease::{
    DiseaseSite, DiseaseXref, HpoDiseaseMatch, HpoGeneLink, HpoTermMatch, OrphanetEpidemiology,
    OrphanetPrevalence,
};

mod drug;
pub use drug::DrugRecord;
pub use drug::{
    AuthorizationDate, AuthorizationDateRole, AuthorizationEvent, DrugDiseaseReference,
    DrugEssentialMedicineDecision, DrugEssentialMedicineListing, DrugFdaDocument,
    DrugFdaIngredient, DrugFdaLatestSubmission, DrugFdaLetterPurpose, DrugFdaOriginalApproval,
    DrugFdaProduct, DrugFdaProperty, DrugFdaSubmission, DrugId, DrugIdentity, DrugIdentityLevel,
    DrugIdentityRelation, DrugIndication, DrugIndicationClaim, DrugInteractionClaim,
    DrugInteractionLevel, DrugLabelHeading, DrugLabelOutline, DrugLabelPassage, DrugLabelReference,
    DrugLabelSection, DrugLabelVersion, DrugMarketAuthorization, DrugNativeReference,
    DrugNativeTarget, DrugProduct, DrugRecall, DrugRecallClassification, DrugRecallHeader,
    DrugRecordDetails, DrugSafetyCommunication, DrugSafetySignal, DrugStage, DrugTargetRelation,
    DrugWhoRow, DrugWithdrawal, PurpleBookDesignationCount, PurpleBookLicense,
    PurpleBookLicensedProduct, PurpleBookPresentation, PurpleBookProduct, PurpleBookReference,
    WhoDateStatus,
};
pub use drug::{
    DrugFdaApplication, DrugFdaLetterReference, DrugLabelTableContext, DrugSafetySignalReport,
};
pub use drug::{DrugLabelWording, DrugSafetyCommunicationText};

mod adverse_event;
pub use adverse_event::{
    AdverseEventReportSummary, FaersActionTaken, FaersActionTakenMeaning, FaersAgeUnit,
    FaersAgeUnitMeaning, FaersDrug, FaersDrugRole, FaersDrugRoleMeaning, FaersIdentifiers,
    FaersPatient, FaersQualification, FaersQualificationMeaning, FaersReaction, FaersReactionCount,
    FaersReactionOutcome, FaersReactionOutcomeMeaning, FaersReport, FaersReportHead, FaersReporter,
    FaersSerious, FaersSeriousMeaning, FaersSeriousness, FaersSeriousnessFlag,
    FaersSeriousnessStatus, FaersSex, FaersSexMeaning, MaudeDevice, MaudeNarrative, MaudeReport,
    MaudeReportHead, ReportDate, ReportId, VaersCell, VaersNotice, VaersRow, VaersScope,
    VaersTable,
};

mod pgx;
pub use pgx::*;
mod diagnostic;
pub use diagnostic::*;

mod stated;
pub use stated::Stated;

mod panel;
pub use panel::{
    PanelAlteration, PanelBands, PanelChange, PanelEnd, PanelExactChange, PanelExtent, PanelGene,
    PanelGenePart, PanelMethod, PanelPart, PanelPartner, PanelProtein, PanelRearrangedGene,
    PanelSample, PanelScore, PanelSource, PanelStain, PanelStretch, PanelSubject, PanelTarget,
    PanelTargets, PanelUse, PanelVersion,
};

mod vocabulary;
pub use vocabulary::{Vocabulary, VocabularyRefusal, VocabularyTerm};

mod gwas;
pub use gwas::{
    GwasAncestry, GwasAssociation, GwasAssociationId, GwasCatalogAllele, GwasCatalogAlleleKind,
    GwasCountry, GwasEffectAllele, GwasLocus, GwasReportedGene, GwasStudy, GwasStudyId,
    GwasStudySample, GwasTrait, GwasTraitId, ScientificPValue,
};
mod phenotype;
pub use phenotype::*;
mod pathway;
pub use pathway::{
    Pathway, PathwayEventRef, PathwayId, PathwayLiteratureRef, PathwayMember, PathwayParticipant,
    PathwayRef, PathwaySourceRef, PathwaySpecies, PathwaySummation, ReactomeId, WikiPathwaysId,
};

mod protein;
pub use protein::*;
mod study;
pub use study::*;

mod cell_line;
pub use cell_line::*;

mod author;
pub use author::*;

mod grant;
pub use grant::*;
mod source_release;
pub use source_release::SourceRelease;
pub use source_release::{SourceReleaseDate, SourceReleaseVersion};
mod source_timestamp;
pub use source_timestamp::{SourceLocalTimestampValue, SourceTimestampValue};

/// Omit an optional collection when the source supplied no values.
pub fn absent_or_empty<T>(value: &Option<Box<[T]>>) -> bool {
    value.as_ref().is_none_or(|items| items.is_empty())
}

pub mod alteration;
pub mod fusion;

pub mod hgvs;

pub mod iscn;

mod outcome;

pub use outcome::{InputRefusalCode, Outcome, Parsed, Refusal, RefusalCode, Span};

mod parse;

pub use parse::{MAX_LEN, parse_bytes};

mod residue;

pub use residue::Residue;

mod table;

mod value;

pub use value::{
    Accession, AccessionBase, AccessionCode, Base, EnsemblFeature, LrgPart, RefSeqPrefix,
};

mod genetic_code;

pub use genetic_code::GeneticCode;

mod inheritance;

pub use inheritance::ModeOfInheritance;

mod transcript_region;

pub use transcript_region::{Region, RegionKind};

mod transcript_position;

pub use transcript_position::TranscriptPosition;

mod reference;

pub use reference::{
    Build, Chromosome, Contig, ReferenceAssembly, ReferenceError, Strand, parse_chromosome,
    without_chr_prefix,
};

mod coordinate;

pub use coordinate::{AlleleKey, CoordinateError, GenomicInterval, Position1, Span0};

mod uncertain;

pub use uncertain::{Bound, UncertainLocation, UncertainSpan0};

mod copy_number;

pub use copy_number::{CopyChange, CopyNumberChange, CopyNumberCount};

mod protein_site;

pub use protein_site::{
    ProteinSite, ProteinSiteError, TranscriptReference, TranscriptReferenceError,
};

mod sequence;

pub use sequence::{
    Allele, Sequence, SequenceLocation, is_delins, reverse_complement, trim_flanks,
};

mod transcript;

pub use transcript::{
    AlignedExon, AlignmentError, Cigar, CigarCode, CigarOp, GeneRef, Mane, ManeStatus, Transcript,
    TranscriptAlignment, TranscriptError,
};

pub mod vcf;

mod edit;

pub use edit::EditKind;

mod lift;

pub use lift::{LiftFailure, LiftOutcome, Lifted};

mod annotation;

pub use annotation::{
    Consequence, ConsequenceError, GeneExtent, NmdEscape, NmdEscapeReason, NmdRuleId, Program,
    ProteinState, SoTerm, TranscriptAccession, TranscriptConsequence,
};

mod uniprot_feature;

pub use uniprot_feature::{
    AminoAcids, AminoAcidsError, UniProtFeature, UniProtIsoform, UniProtIsoformError,
};

pub mod peptide;

mod identifier;
pub use identifier::{
    CaId, ClinVarAlleleId, ClinVarVariationId, CosmicId, CosmicKind, HgncId, IdError, NcbiGeneId,
    OmimId, PaId, RcvId, RsId, ScvId, VariantId, VcvId, VrsId,
};

mod source_shapes;
pub use source_shapes::{
    CohortObservation, CohortUnit, ConditionCount, FiniteNumber, Method, NumberError, Subject,
    SubjectError, TranscriptId,
};

mod population_frequency;
pub use population_frequency::FrequencyError;
mod clinvar_value;
pub use clinvar_value::{
    AlleleOrigin, ClassificationType, ClinVarValueError, ClinvarClinicalImpact,
    ClinvarImpactAssertionType, ClinvarImpactSignificance, ReviewStatus,
};

mod gene_symbol;
pub use gene_symbol::GeneSymbol;

mod coding;
pub use coding::{
    AcmgAmp2015CriterionCode, CivicVariantOriginCode, ClingenDosageScoreCode,
    ClingenGeneValidity2017Code, ClinvarClassificationCode, ClinvarClassificationTermCode,
    CodingError, GenccClassificationCode, HpoInheritanceCode, SoCode, UniprotFeatureTypeCode,
};

mod text_control;

#[cfg(feature = "schema")]
pub mod schema;
#[cfg(feature = "schema")]
mod schema_compat;

pub use variant::{AppliedCriterion, Category, EvidenceStrength, VariantRefError};

mod alteration_reference;
pub use alteration_reference::AlterationReferenceError;

pub use source_shapes::SourceShapeError;

#[doc(hidden)]
#[cfg(feature = "schema")]
pub use schemars as __schemars;
#[doc(hidden)]
#[cfg(feature = "serde")]
pub use serde as __serde;

mod text_literal;
pub use text_literal::TextLiteral;
