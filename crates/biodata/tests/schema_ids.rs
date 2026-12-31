//! Public schema IDs have unique owners and cover the inherited value types.
#![cfg(feature = "schema")]
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Deserialize)]
struct Owner {
    #[serde(rename = "type")]
    public_type: String,
    schema_name: String,
}

#[test]
fn public_schema_ids_have_unique_owners_and_keep_inherited_types() {
    let owners: BTreeMap<String, Owner> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../schemas/ids.json"
    )))
    .unwrap();
    let mut schemas = schema_group_0();
    schemas.extend(schema_group_1());
    schemas.extend(schema_group_2());
    schemas.extend(schema_group_records());
    schemas.extend(schema_group_interaction_cell_study_grant());
    schemas.extend(schema_group_disease_phenotype());
    schemas.extend(schema_group_nci_trials());
    schemas.extend(schema_group_trial_results());
    schemas.extend(schema_group_adverse_events());
    schemas.extend(schema_group_gene_sections());
    schemas.extend(schema_group_diagnostic());
    schemas.extend(schema_group_gwas_population());
    schemas.extend(schema_group_drug_identity());
    schemas.extend(schema_group_drug_regulatory());
    schemas.extend(schema_group_article_sections());
    schemas.extend(schema_group_article_values());
    schemas.extend(schema_group_civic_curated());
    schemas.extend(schema_group_variant_other());
    schemas.extend(schema_group_variant_assertions());
    schemas.extend(schema_group_closing_values());
    schemas.extend(schema_group_allowed_name_text());
    schemas.extend(schema_group_publisher_vocabulary());
    schemas.extend(schema_group_panel());
    let mut seen = BTreeSet::new();
    for (id, owner) in owners {
        let (family, version) = id.split_once('/').unwrap();
        assert!(
            family.starts_with("biodata.") && !family.trim_start_matches("biodata.").is_empty(),
            "schema IDs belong to this public crate"
        );
        assert!(
            version.parse::<u32>().is_ok_and(|value| value > 0),
            "schema IDs carry a positive contract version"
        );
        assert!(
            seen.insert(owner.public_type.clone()),
            "each public type owns one schema ID"
        );
        if let Some(schema) = schemas.get(owner.public_type.as_str()) {
            assert_eq!(
                schema.get("title").and_then(|title| title.as_str()),
                Some(owner.schema_name.as_str()),
                "schema names survive the import for {id}"
            );
        }
    }
    for public_type in schemas.keys() {
        assert!(
            seen.contains(*public_type),
            "inherited public type {public_type} still owns an ID"
        );
    }
}

macro_rules! group {
    ($($ty:ident),+ $(,)?) => { BTreeMap::from([ $((stringify!($ty), schemars::schema_for!(biodata::$ty).to_value())),+ ]) };
}

fn schema_group_0() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        Accession,
        AccessionBase,
        Allele,
        AuthorizationDate,
        AuthorizationEvent,
        Base,
        Build,
        CaId,
        Chromosome,
        ChromosomeArm,
        ClinVarAlleleId,
        ClinVarVariationId,
        CodingChange,
        Contig,
        CosmicId,
        Cytoband,
        DeviceRecallNumber,
        DiseaseAssociation,
        DiseaseEndpoint,
        DiseaseRelation,
        DiseaseStatistic,
        DiseaseSynonym,
        Doi,
        DrugDiseaseReference,
        DrugId,
        DrugIdentity,
        DrugIdentityLevel,
        DrugIdentityRelation,
        DrugIndicationClaim,
        DrugInteractionClaim,
        DrugLabelReference
    )
}

fn schema_group_1() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        DrugLabelSection,
        DrugNativeReference,
        DrugNativeTarget,
        DrugProduct,
        DrugRecallNumber,
        DrugStage,
        DrugTargetRelation,
        EnsemblGeneId,
        EuropePmcId,
        Expression,
        ExpressionSyntax,
        Gene,
        GeneLocation,
        GeneStatus,
        GeneSymbol,
        GenomicInterval,
        HgncId,
        HgncStatus,
        HgvsText,
        LocusGroup,
        LocusType,
        Mane,
        Markdown,
        MatchKind,
        MondoId,
        NcbiGeneId,
        NcitId,
        NctId,
        OmimId,
        PaId
    )
}

fn schema_group_2() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        PartialDate,
        Pmcid,
        Pmid,
        PopulationFrequency,
        Position1,
        RcvId,
        Representation,
        RsId,
        ScvId,
        Sequence,
        SequenceLocation,
        SourceGeneRef,
        Span0,
        Statement,
        Strand,
        Summary,
        SummarySource,
        Text,
        TrialIdentifier,
        TrialProtocol,
        UniProtAcc,
        Variant,
        VariantId,
        VcvId,
        VrsId
    )
}

fn schema_group_records() -> BTreeMap<&'static str, serde_json::Value> {
    let mut schemas = group!(
        AbstractPart,
        ArticleCitation,
        ArticleIdentity,
        Disease,
        DiseaseConcept,
        MeshHeading,
        MeshQualifier,
        PublicationRelation,
        PublicationRelationDirection,
        PublicationRelationKind,
        PublicationType,
    );
    schemas.insert(
        "Article<Box<[biodata::Text]>>",
        schemars::schema_for!(biodata::Article).to_value(),
    );
    schemas
}

fn schema_group_trial_results() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        TrialAdverseEvents,
        TrialBaseline,
        TrialBaselineMeasure,
        TrialEnrollment,
        TrialEvent,
        TrialEventGroup,
        TrialEventStats,
        TrialFlowAchievement,
        TrialFlowDrop,
        TrialFlowMilestone,
        TrialFlowPeriod,
        TrialFlowReason,
        TrialParticipantFlow,
        TrialPostedOutcome,
        TrialProtocolSummary,
        TrialResultAnalysis,
        TrialResultCategory,
        TrialResultClass,
        TrialResultCount,
        TrialResultDenominator,
        TrialResultGroup,
        TrialResultMeasurement,
        TrialResultRecord
    )
}

fn schema_group_interaction_cell_study_grant() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        CellLineChemblRecord,
        Grant,
        GrantInstitute,
        GrantInvestigator,
        GrantOrganization,
        InteractionEvidence,
        ProteinChemblTarget,
        ProteinInteraction,
        SourceRelease,
        StudyCopyNumberCounts,
        StudyMutation,
        StudyMutationAllele,
        StudySample,
        StudyStructuralVariant,
    )
}

fn schema_group_disease_phenotype() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        DiseaseSite,
        DiseaseXref,
        HpoDiseaseMatch,
        HpoGeneLink,
        HpoTermMatch,
        OrphanetEpidemiology,
        OrphanetPrevalence,
        PhenotypeAncestor,
        PhenotypeBestMatch,
        PhenotypeMatch,
        PhenotypeMatchMethod,
        PhenotypeMatchTerm,
        PhenotypeTermStatus,
    )
}

fn schema_group_nci_trials() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        BiomarkerConcept,
        BiomarkerConceptDetail,
        NciTrialPhase,
        NciTrialStatus,
        TrialBiomarker,
        TrialCodedArm,
        TrialCodedOutcome,
        TrialCriterion,
        TrialDisease,
        TrialDiseaseRef,
        TrialInterventionConcept,
        TrialOrganization,
        TrialSiteSummary,
        TrialStructuredEligibility
    )
}

fn schema_group_adverse_events() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        AdverseEventReportSummary,
        FaersActionTaken,
        FaersActionTakenMeaning,
        FaersAgeUnit,
        FaersAgeUnitMeaning,
        FaersDrugRole,
        FaersDrugRoleMeaning,
        FaersQualification,
        FaersQualificationMeaning,
        FaersReactionCount,
        FaersReactionOutcome,
        FaersReactionOutcomeMeaning,
        FaersReportHead,
        FaersSerious,
        FaersSeriousMeaning,
        FaersSex,
        FaersSexMeaning,
        MaudeReportHead,
        VaersNotice,
        VaersRow,
        VaersScope,
        VaersTable,
    )
}

fn schema_group_gene_sections() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        CancerPtpm,
        CivicGene,
        ClinGenActionabilityPair,
        ClinGenActionabilityRow,
        ClinGenDosage,
        ClinGenDosageAssessment,
        ClinGenRegion,
        ClinGenSop,
        ClinGenValidity,
        Constraint,
        GenccClassificationCode,
        GenccSubmission,
        GeneExpression,
        GeneSearchRow,
        Oncokb,
        OncokbCard,
        OncokbGeneType,
        OncokbTranscript,
        RnaAbundance,
        RnaUnit,
        TissueNtpm,
        UniprotFeatureTypeCode,
        WithdrawnGene,
    )
}

fn schema_group_diagnostic() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        CompanionBiomarkerText,
        CompanionRowLinks,
        CompanionRowText,
        DeviceClearance,
        DeviceRecall,
        DeviceRecallHeader,
        DeviceRecallSummary,
        DeviceSubmissionHeader,
        DeviceSubmissionMetadata,
        GtrConditionMention,
        GtrConditionRow,
        GtrGeneRow,
        GtrLabAddress,
        GtrLabCertification,
        GtrLaboratory,
        GtrNativeStatus,
        GtrTestDetails,
        GtrTestHeader,
        WhoIvdSummary,
    )
}

fn schema_group_gwas_population() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        GnomadCounts,
        GnomadPopulation,
        NoCountReason,
        GwasAncestry,
        GwasAssociation,
        GwasCatalogAllele,
        GwasCatalogAlleleKind,
        GwasCountry,
        GwasEffectAllele,
        GwasLocus,
        GwasReportedGene,
        GwasStudy,
        GwasStudySample,
        GwasTrait,
    )
}

fn schema_group_drug_identity() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        AuthorizationDateRole,
        DrugIndication,
        DrugInteractionLevel,
        DrugLabelHeading,
        DrugLabelOutline,
        DrugLabelPassage,
        DrugLabelVersion,
        DrugMarketAuthorization,
        DrugRecord,
        DrugRecordDetails,
        PgxDrugIdentity,
    )
}

fn schema_group_drug_regulatory() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        DrugEssentialMedicineDecision,
        DrugEssentialMedicineListing,
        DrugFdaDocument,
        DrugFdaIngredient,
        DrugFdaLatestSubmission,
        DrugFdaLetterPurpose,
        DrugFdaOriginalApproval,
        DrugFdaProduct,
        DrugFdaProperty,
        DrugFdaSubmission,
        DrugRecall,
        DrugRecallClassification,
        DrugRecallHeader,
        DrugSafetyCommunication,
        DrugSafetySignal,
        DrugWhoRow,
        DrugWithdrawal,
        PurpleBookDesignationCount,
        PurpleBookLicense,
        PurpleBookLicensedProduct,
        PurpleBookPresentation,
        PurpleBookProduct,
        PurpleBookReference,
        WhoDateStatus,
    )
}

fn schema_group_article_sections() -> BTreeMap<&'static str, serde_json::Value> {
    let mut schemas = group!(
        AnnotatedEntity,
        AnnotationKind,
        ArticleCitationCounts,
        ArticleSentence,
        ArticleTldr,
        CitationIntent,
        FigureCaption,
        LitVarCandidate,
        PmcRecordVersion,
        SupplementFile,
        SupplementFileKind,
    );
    schemas.insert(
        "ArticleIndexing<Box<[biodata::Text]>>",
        schemars::schema_for!(biodata::ArticleIndexing).to_value(),
    );
    schemas
}

fn schema_group_article_values() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        Affiliation,
        ArticleAccess,
        ArticleBodyBlock,
        ArticleBodyContext,
        ArticleBodyExcerpt,
        ArticleBodyPart,
        ArticleBodyPartKind,
        ArticleFrontMatter,
        ArticleParagraph,
        ArticleReference,
        CitationClassification,
        CitationContext,
        LitVarId,
        SupplementSheet,
        SupplementSheetRow,
    )
}

fn schema_group_civic_curated() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        CivicDirection,
        CivicFeatureType,
        CivicKind,
        CivicMember,
        CivicNativeClaim,
        CivicProfile,
        CivicProfileName,
        CivicRating,
        CivicSignificance,
        CivicStatement,
        CivicStatus,
        CivicTherapy,
        CivicTherapyInteractionType,
        CivicVariantOriginCode,
        CuratedImplication,
        CuratedVariant,
        DrugConcept,
        PublisherRecord,
        TextCitation,
    )
}

fn schema_group_variant_other() -> BTreeMap<&'static str, serde_json::Value> {
    let mut schemas = group!(
        AlphaGenomeBiosample,
        AlphaGenomeBiosampleType,
        AlphaGenomeDataType,
        AlphaGenomeEndedness,
        AlphaGenomeGene,
        AlphaGenomeNonfiniteKind,
        AlphaGenomeOntology,
        AlphaGenomeOntologyType,
        AlphaGenomeScalar,
        AlphaGenomeStrand,
        AlphaGenomeTrack,
        AlphaGenomeValue,
        CosmicRecord,
        HotspotAlternate,
        HotspotRecord,
        PredictorContext,
        VariantTranscript,
    );
    schemas.insert(
        "vcf::Site",
        schemars::schema_for!(biodata::vcf::Site).to_value(),
    );
    schemas
}

fn schema_group_variant_assertions() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        AcmgAmp2015CriterionCode,
        AppliedCriterion,
        AssertionAssessment,
        AssertionCondition,
        AssertionConditionRelationship,
        AssertionDetail,
        AssertionDocument,
        AssertionKind,
        AssertionObservation,
        ClassificationType,
        ClinvarClassificationTermCode,
        ClinvarClinicalImpact,
        ClinvarImpactAssertionType,
        ClinvarImpactSignificance,
        ClinvarIncluded,
        ClinvarVariationTitle,
        EvidenceStrength,
        SourceReference,
        SourceReferenceRole,
        SourceReferenceSystem,
        UnmappedAssertion,
        VariantAssertion,
    )
}

fn schema_group_closing_values() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        AuthorList,
        DeviceProductCodeCount,
        DrugFdaApplication,
        DrugFdaLetterReference,
        DrugLabelTableContext,
        DrugSafetySignalReport,
        HgvsNormalization,
        HgvsNormalizationField,
        HgvsNormalizationMessage,
        HgvsTranscriptFit,
        PgxPhenotype,
        Program,
        ProteinState,
        SourceLocalTimestampValue,
        SourceReleaseDate,
        SourceReleaseVersion,
        SourceTimestampValue,
        TrialDocumentCover,
    )
}

fn schema_group_panel() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        PanelAlteration,
        PanelBands,
        PanelChange,
        PanelEnd,
        PanelExactChange,
        PanelExtent,
        PanelGene,
        PanelGenePart,
        PanelMethod,
        PanelPart,
        PanelPartner,
        PanelProtein,
        PanelRearrangedGene,
        PanelSample,
        PanelScore,
        PanelSource,
        PanelStain,
        PanelStretch,
        PanelSubject,
        PanelTarget,
        PanelTargets,
        PanelUse,
        PanelVersion,
    )
}

fn schema_group_allowed_name_text() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        DocumentText,
        DrugLabelWording,
        DrugSafetyCommunicationText,
        GeneMatch,
        NciTrialText,
        OncokbText,
        PmaApprovalOrderText,
        SupplementCellText,
        SupplementUrl,
        VariantComponentNote,
    )
}

fn schema_group_publisher_vocabulary() -> BTreeMap<&'static str, serde_json::Value> {
    group!(
        ReferenceAssembly,
        UncheckedNotation,
        UncheckedRepresentation,
        VocabularyTerm,
    )
}
