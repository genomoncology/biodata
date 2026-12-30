//! A downstream caller can construct and destructure publisher records.
//! Sample values are synthetic and covered by this repository's MIT license.

use biodata as bd;

type TestError = Box<dyn std::error::Error>;
type Check = Result<(), TestError>;

fn construct<T>(name: &str, build: impl FnOnce() -> Result<T, TestError>) -> Result<T, TestError> {
    build().map_err(|error| format!("{name}: {error}").into())
}

// The pattern is compiled outside BioData and can ignore fields added later.
macro_rules! construct_and_match {
    ($($record:ident { $field:ident } = $value:expr;)*) => {
        $(
            let bd::$record { $field: _field, .. } =
                construct(stringify!($record), || Ok($value))?;
        )*
    };
}

#[test]
fn adverse_event_records() -> Check {
    construct_and_match! {
        AdverseEventReportSummary { id } = bd::AdverseEventReportSummary::new("1".parse()?);
        FaersDrug { product_name } = bd::FaersDrug::default();
        FaersPatient { age } = bd::FaersPatient::default();
        FaersReaction { term } = bd::FaersReaction::default();
        FaersReactionCount { term } = bd::FaersReactionCount::new("synthetic".parse()?, 1);
        FaersReport { head } = bd::FaersReport::new(bd::FaersReportHead::new("1".parse()?));
        FaersReportHead { report_id } = bd::FaersReportHead::new("1".parse()?);
        FaersReporter { qualification } = bd::FaersReporter::default();
        FaersSeriousness { death } = bd::FaersSeriousness::default();
        MaudeDevice { sequence } = bd::MaudeDevice::default();
        MaudeNarrative { narrative_id } = bd::MaudeNarrative::default();
        MaudeReport { head } = bd::MaudeReport::new(bd::MaudeReportHead::new("1".parse()?));
        MaudeReportHead { report_id } = bd::MaudeReportHead::new("1".parse()?);
        VaersNotice { kind } = bd::VaersNotice::new("synthetic".into(), "synthetic".into());
        VaersRow { label } = bd::VaersRow::new(Default::default(), Default::default(), Default::default());
        VaersScope { variable } = bd::VaersScope::new(Default::default(), Default::default());
        VaersTable { vaccine } = bd::VaersTable::new(
            Default::default(),
            bd::VaersScope::new(Default::default(), Default::default()),
            Default::default(),
            Default::default(),
            "synthetic".into(),
            bd::VaersRow::new(Default::default(), Default::default(), Default::default())
        );
    }
    Ok(())
}

#[test]
fn annotation_records() -> Check {
    construct_and_match! {
        Program { name } = bd::Program::new("example-program".parse()?, "1.4.0".parse()?);
    }
    Ok(())
}

#[test]
fn article_records() -> Check {
    construct_and_match! {
        AbstractPart { label } = bd::AbstractPart::new(bd::Markdown::new("synthetic")?);
        AnnotatedEntity { kind } = bd::AnnotatedEntity::new(bd::AnnotationKind::Gene, 1);
        Article { identity } = bd::Article::<Box<[bd::Text]>>::new(
            bd::ArticleIdentity::new(None, Some(bd::Pmid::new(1)?), None, None, None)?,
            Box::default()
        );
        ArticleAccess { open_access } = bd::ArticleAccess::default();
        ArticleBodyBlock { plain } = bd::ArticleBodyBlock::new("synthetic".into(), "synthetic".into());
        ArticleBodyContext { heading_path } = bd::ArticleBodyContext::default();
        ArticleBodyExcerpt { markdown } = bd::ArticleBodyExcerpt::new(bd::Markdown::new("synthetic")?);
        ArticleBodyPart { title } = bd::ArticleBodyPart::new(bd::ArticleBodyPartKind::Section);
        ArticleCitation { pmid } = bd::ArticleCitation::new(1);
        ArticleCitationCounts { cited_by } = bd::ArticleCitationCounts::default();
        ArticleFrontMatter { title } = bd::ArticleFrontMatter::default();
        ArticleIndexing { mesh } = bd::ArticleIndexing::<Box<[bd::Text]>>::new(Box::default());
        ArticleParagraph { markdown } = bd::ArticleParagraph::new("synthetic".into());
        ArticleReference { id } = bd::ArticleReference::new("synthetic".parse()?);
        ArticleSentence { license } = bd::ArticleSentence::default();
        ArticleTldr { text } = bd::ArticleTldr::new(true);
        CitationClassification { intents } = bd::CitationClassification::default();
        FigureCaption { label } = bd::FigureCaption::new(bd::Markdown::new("synthetic")?);
        LitVarCandidate { rsid } = bd::LitVarCandidate::default();
        MeshHeading { descriptor } = bd::MeshHeading::new("synthetic".parse()?, true);
        MeshQualifier { name } = bd::MeshQualifier::new("synthetic".parse()?, true);
        PmcRecordVersion { processing_version } = bd::PmcRecordVersion::default();
        PublicationRelation { kind } = bd::PublicationRelation::new(
            bd::PublicationRelationKind::Retraction,
            bd::PublicationRelationDirection::Notice
        );
        SupplementFile { name } = bd::SupplementFile::new("synthetic".parse()?, bd::SupplementFileKind::Xlsx);
        SupplementSheet { name } = bd::SupplementSheet::new("synthetic".parse()?, 1);
        SupplementSheetRow { sheet } = bd::SupplementSheetRow::new(1);
    }
    Ok(())
}

#[test]
fn author_records() -> Check {
    construct_and_match! {
        AuthorByline { id } = bd::AuthorByline::default();
        AuthorCard { header } = bd::AuthorCard::new(bd::AuthorHeader::new("semantic-scholar:1".parse()?));
        AuthorCounts { scope } = bd::AuthorCounts::new(bd::AuthorCountScope::ProviderRecord);
        AuthorHeader { id } = bd::AuthorHeader::new("semantic-scholar:1".parse()?);
        AuthorList { authors } = bd::AuthorList::new(Box::default());
        AuthorPaperAccess { url } = bd::AuthorPaperAccess::default();
        AuthorPaperDetail { header } = bd::AuthorPaperDetail::new(bd::AuthorPaperHeader::new(
            "0123456789abcdef0123456789abcdef01234567".parse()?
        ));
        AuthorPaperExternalId { namespace } = bd::AuthorPaperExternalId::new("synthetic".parse()?, "TEST:1".parse()?);
        AuthorPaperHeader { paper_id } = bd::AuthorPaperHeader::new("0123456789abcdef0123456789abcdef01234567".parse()?);
        OrcidAssertionSource { source_orcid } = bd::OrcidAssertionSource::default();
        OrcidExternalId { namespace } = bd::OrcidExternalId::new(bd::SourceIdentifierNamespace::Unknown, "synthetic".parse()?);
        OrcidWorkAssertion { put_code } = bd::OrcidWorkAssertion::new(1.try_into()?, bd::OrcidPublicVisibility::Public);
        OrcidWorkGroup { external_ids } = bd::OrcidWorkGroup::default();
    }
    Ok(())
}

#[test]
fn biomarker_records() -> Check {
    construct_and_match! {
        BiomarkerConcept { codes } = bd::BiomarkerConcept::new(Box::default(), Box::default());
        BiomarkerConceptDetail { header } = bd::BiomarkerConceptDetail::new(bd::BiomarkerConcept::new(Box::default(), Box::default()));
    }
    Ok(())
}

#[test]
fn cell_line_records() -> Check {
    construct_and_match! {
        CellLineChemblRecord { id } = bd::CellLineChemblRecord::new(
            "CHEMBL1".parse()?,
            bd::SourceIdentifier::new("synthetic".parse()?, 1),
            "CVCL_0001".parse()?
        );
        CellLineEntryDates { created } = bd::CellLineEntryDates::default();
        CellLineGene { reference } = bd::CellLineGene::new(bd::CellLineXref::new(
            "synthetic".parse()?,
            "synthetic".parse()?
        ));
        CellLineIdentity { accession } = bd::CellLineIdentity::new(
            "CVCL_0001".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        CellLineName { kind } = bd::CellLineName::new("synthetic".parse()?, "synthetic".parse()?);
        CellLineProvenance { reference } = bd::CellLineProvenance::default();
        CellLineReference { resource_internal_ref } = bd::CellLineReference::new("synthetic".parse()?);
        CellLineVariation { variation_type } = bd::CellLineVariation::default();
        CellLineWarning { scope } = bd::CellLineWarning::new("synthetic".parse()?, "synthetic".parse()?);
        CellLineXref { namespace } = bd::CellLineXref::new("synthetic".parse()?, "synthetic".parse()?);
    }
    Ok(())
}

#[test]
fn diagnostic_records() -> Check {
    construct_and_match! {
        CompanionBiomarkerText { biomarker } = bd::CompanionBiomarkerText::default();
        CompanionGroupCells { diagnostic } = bd::CompanionGroupCells::new(
            bd::DiagnosticCell::new("synthetic".into()),
            bd::DiagnosticCell::new("synthetic".into()),
            bd::DiagnosticCell::new("synthetic".into()),
            bd::DiagnosticCell::new("synthetic".into())
        );
        CompanionIndividualCells { diagnostic } = bd::CompanionIndividualCells::new(
            bd::DiagnosticCell::new("synthetic".into()),
            bd::DiagnosticCell::new("synthetic".into()),
            bd::DiagnosticCell::new("synthetic".into()),
            bd::DiagnosticCell::new("synthetic".into()),
            bd::DiagnosticCell::new("synthetic".into()),
            bd::DiagnosticCell::new("synthetic".into())
        );
        CompanionRowLinks { diagnostic } = bd::CompanionRowLinks::default();
        CompanionRowText { row_date } = bd::CompanionRowText::default();
        DeviceClearance { k_number } = bd::DeviceClearance::new("K000001".parse()?);
        DeviceProductCodeCount { product_code } = bd::DeviceProductCodeCount::new("synthetic".parse()?, 1);
        DeviceRecall { header } = bd::DeviceRecall::new(bd::DeviceRecallHeader::new("Z-0001-2026".parse()?));
        DeviceRecallHeader { recall_number } = bd::DeviceRecallHeader::new("Z-0001-2026".parse()?);
        DeviceRecallSummary { header } = bd::DeviceRecallSummary::new(bd::DeviceRecallHeader::new("Z-0001-2026".parse()?));
        DeviceSubmission { pma_number } = bd::DeviceSubmission::new("P000001".parse()?);
        DeviceSubmissionHeader { pma_number } = bd::DeviceSubmissionHeader::new("P000001".parse()?);
        DeviceSubmissionMetadata { date_received } = bd::DeviceSubmissionMetadata::default();
        DiagnosticCell { text } = bd::DiagnosticCell::new("synthetic".into());
        DiagnosticCellLink { href } = bd::DiagnosticCellLink::new("synthetic".into());
        DiagnosticDrugApplication { id } = bd::DiagnosticDrugApplication::new("NDA000001".parse()?, "synthetic".into());
        PmaIdentity { pma_number } = bd::PmaIdentity::new("P000001".parse()?);
        WhoIvdProduct { id } = bd::WhoIvdProduct::new("0001-001-00".parse()?);
        WhoIvdRow { product_name } = bd::WhoIvdRow::new(
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into()
        );
        WhoIvdSummary { id } = bd::WhoIvdSummary::new(
            "0001-001-00".parse()?,
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into()
        );
    }
    Ok(())
}

#[test]
fn panel_records() -> Check {
    let gene = || {
        "SYNA1"
            .parse()
            .map(|label| bd::GeneRef::new(None, None, None, label))
    };
    construct_and_match! {
        PanelExactChange { change } = bd::PanelExactChange::new("SYNA1 V60E".parse()?, bd::Stated::NotStated);
        PanelGene { gene } = bd::PanelGene::new(gene()??, bd::Stated::NotStated);
        PanelGenePart { part } = bd::PanelGenePart::new(gene()??, bd::PanelPart::Promoter);
        PanelProtein { name } = bd::PanelProtein::new("synthetic".parse()?, bd::Stated::NotStated);
        PanelRearrangedGene { partner } = bd::PanelRearrangedGene::new(gene()??, bd::Stated::NotStated);
        PanelSource { document } = bd::PanelSource::new("synthetic".parse()?, bd::Stated::NotStated);
        PanelStain { clone } = bd::PanelStain::new(bd::Stated::NotStated);
    }
    Ok(())
}

#[test]
fn vocabulary_records() -> Check {
    construct_and_match! {
        VocabularyTerm { id } = bd::VocabularyTerm::new("synthetic".into());
    }
    Ok(())
}

#[test]
fn gtr_records() -> Check {
    construct_and_match! {
        GtrConditionMention { id } = bd::GtrConditionMention::default();
        GtrConditionReference { id } = bd::GtrConditionReference::new("TEST:1".parse()?);
        GtrConditionRelation { test_id } = bd::GtrConditionRelation::new(
            "GTR000000001.1".parse()?,
            bd::GtrConditionReference::new("TEST:1".parse()?),
            "synthetic".into(),
            "synthetic".into()
        );
        GtrConditionRow { test_type } = bd::GtrConditionRow::new(
            bd::GtrConditionMention::default(),
            "synthetic".into(),
            "synthetic".into()
        );
        GtrGeneReference { label } = bd::GtrGeneReference::default();
        GtrGeneRelation { test_id } = bd::GtrGeneRelation::new(
            "GTR000000001.1".parse()?,
            bd::GtrGeneReference::default(),
            "synthetic".into(),
            "synthetic".into()
        );
        GtrGeneRow { test_type } = bd::GtrGeneRow::new(
            bd::GtrGeneReference::default(),
            "synthetic".into(),
            "synthetic".into()
        );
        GtrLabAddress { lines } = bd::GtrLabAddress::default();
        GtrLabCertification { name } = bd::GtrLabCertification::new("synthetic".parse()?);
        GtrLaboratory { id } = bd::GtrLaboratory::new("synthetic".parse()?);
        GtrMethod { test_id } = bd::GtrMethod::new(
            "GTR000000001.1".parse()?,
            bd::GtrMethodList::Categories,
            1,
            "synthetic".into()
        );
    }
    Ok(())
}

#[test]
fn gtr_test_version_records() -> Check {
    construct_and_match! {
        GtrNativeStatus { now_current } = bd::GtrNativeStatus::new(
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into()
        );
        GtrTestDetails { native_status } = bd::GtrTestDetails::new(
            bd::GtrNativeStatus::new(
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into()
            ),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into()
        );
        GtrTestHeader { id } = bd::GtrTestHeader::new("GTR000000001.1".parse()?);
        GtrTestVersion { header } = bd::GtrTestVersion::new(
            bd::GtrTestHeader::new("GTR000000001.1".parse()?),
            bd::GtrTestDetails::new(
                bd::GtrNativeStatus::new(
                    "synthetic".into(),
                    "synthetic".into(),
                    "synthetic".into(),
                    "synthetic".into(),
                    "synthetic".into()
                ),
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into(),
                "synthetic".into()
            ),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into()
        );
    }
    Ok(())
}

#[test]
fn disease_records() -> Check {
    construct_and_match! {
        ClinGenValidity { disease } = bd::ClinGenValidity::new("MONDO:0000001".parse()?, bd::Term::new("synthetic".parse()?));
        Disease { concept } = bd::Disease::new(
            bd::DiseaseConcept::default(),
            bd::Attribution::new("synthetic".parse()?)
        );
        DiseaseAssociation { requested_id } = bd::DiseaseAssociation::new(
            "TEST:1".parse()?,
            bd::DiseaseEndpoint::new("TEST:1".parse()?),
            "TEST:1".parse()?,
            bd::DiseaseEndpoint::new("TEST:1".parse()?),
            bd::Attribution::new("synthetic".parse()?)
        );
        DiseaseAssociationQualifier { field } = bd::DiseaseAssociationQualifier::new("synthetic".parse()?, "TEST:1".parse()?);
        DiseaseAssociationReference { id } = bd::DiseaseAssociationReference::new("TEST:1".parse()?);
        DiseaseConcept { id } = bd::DiseaseConcept::default();
        DiseaseEndpoint { id } = bd::DiseaseEndpoint::new("TEST:1".parse()?);
        DiseaseRelation { description } = bd::DiseaseRelation::new(
            bd::DiseaseEndpoint::new("TEST:1".parse()?),
            "TEST:1".parse()?,
            bd::DiseaseEndpoint::new("TEST:1".parse()?),
            bd::Attribution::new("synthetic".parse()?)
        );
        DiseaseSite { code } = bd::DiseaseSite::new("synthetic".parse()?);
        DiseaseStatistic { requested_site } = bd::DiseaseStatistic::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            bd::Attribution::new("synthetic".parse()?)
        );
        DiseaseSynonym { value } = bd::DiseaseSynonym::new(
            "synthetic".parse()?,
            bd::Attribution::new("synthetic".parse()?)
        );
        DiseaseXref { relation } = bd::DiseaseXref::new(bd::DiseaseRelation::new(
            bd::DiseaseEndpoint::new("TEST:1".parse()?),
            "TEST:1".parse()?,
            bd::DiseaseEndpoint::new("TEST:1".parse()?),
            bd::Attribution::new("synthetic".parse()?)
        ));
        GenccSubmission { id } = bd::GenccSubmission::new("synthetic".parse()?);
        HpoDiseaseMatch { id } = bd::HpoDiseaseMatch::new("TEST:1".parse()?, "synthetic".parse()?, Box::default());
        HpoGeneLink { id } = bd::HpoGeneLink::new(
            "TEST:1".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        HpoTermMatch { requested } = bd::HpoTermMatch::new("HP:0000001".parse()?, Box::default());
        OrphanetEpidemiology { id } = bd::OrphanetEpidemiology::new(
            "TEST:1".parse()?,
            bd::Attribution::new("synthetic".parse()?)
        );
        OrphanetPrevalence { id } = bd::OrphanetPrevalence::default();
        StatisticEstimate { value } = bd::StatisticEstimate::default();
        StatisticSelector { name } = bd::StatisticSelector::new("synthetic".parse()?, "synthetic".parse()?);
    }
    Ok(())
}

#[test]
fn drug_regulatory_records() -> Check {
    construct_and_match! {
        AuthorizationDate { role } = bd::AuthorizationDate::new(
            "synthetic".parse()?,
            bd::PublisherDate::from_text("2026-01")
        );
        AuthorizationEvent { record } = bd::AuthorizationEvent::new(
            "TEST:1".parse()?,
            bd::Attribution::new("synthetic".parse()?)
        );
        DrugEssentialMedicineDecision { decision } = bd::DrugEssentialMedicineDecision::new("synthetic".parse()?);
        DrugEssentialMedicineListing { id } = bd::DrugEssentialMedicineListing::new("synthetic".parse()?, "synthetic".parse()?);
        DrugRecall { header } = bd::DrugRecall::new(bd::DrugRecallHeader::new("D-0001-2026".parse()?));
        DrugRecallHeader { recall_number } = bd::DrugRecallHeader::new("D-0001-2026".parse()?);
        DrugSafetyCommunication { id } = bd::DrugSafetyCommunication::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        DrugSafetySignal { product } = bd::DrugSafetySignal::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".into(),
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        DrugSafetySignalReport { caution } = bd::DrugSafetySignalReport::new("synthetic".into());
        DrugWhoRow { reference } = bd::DrugWhoRow::new(
            "synthetic".parse()?,
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into()
        );
        DrugWithdrawal { drug } = bd::DrugWithdrawal::new(
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".parse()?
        );
        PurpleBookDesignationCount { license_type } = bd::PurpleBookDesignationCount::new(1);
        PurpleBookLicensedProduct { number } = bd::PurpleBookLicensedProduct::new(
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into()
        );
        PurpleBookPresentation { bla } = bd::PurpleBookPresentation::new(
            "TEST:1".parse()?,
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            "synthetic".into(),
            true
        );
        PurpleBookProduct { bla } = bd::PurpleBookProduct::new(
            "TEST:1".parse()?,
            "synthetic".into(),
            "synthetic".into(),
            1,
            Box::default()
        );
        PurpleBookReference { name } = bd::PurpleBookReference::new("synthetic".into(), "synthetic".into());
    }
    Ok(())
}

#[test]
fn drug_fda_records() -> Check {
    construct_and_match! {
        DrugFdaApplication { name } = bd::DrugFdaApplication::default();
        DrugFdaDocument { id } = bd::DrugFdaDocument::new("synthetic".parse()?);
        DrugFdaIngredient { name } = bd::DrugFdaIngredient::default();
        DrugFdaLatestSubmission { date } = bd::DrugFdaLatestSubmission::new(
            bd::PublisherDate::from_text("2026-01"),
            "synthetic".parse()?
        );
        DrugFdaLetterPurpose { text } = bd::DrugFdaLetterPurpose::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        DrugFdaLetterReference { document_id } = bd::DrugFdaLetterReference::default();
        DrugFdaOriginalApproval { date } = bd::DrugFdaOriginalApproval::new(
            bd::PublisherDate::from_text("2026-01"),
            "synthetic".parse()?
        );
        DrugFdaProduct { product_number } = bd::DrugFdaProduct::new("synthetic".parse()?);
        DrugFdaProperty { code } = bd::DrugFdaProperty::default();
        DrugFdaSubmission { event } = bd::DrugFdaSubmission::new(
            bd::AuthorizationEvent::new(
                "TEST:1".parse()?,
                bd::Attribution::new("synthetic".parse()?)
            ),
            "synthetic".parse()?
        );
    }
    Ok(())
}

#[test]
fn drug_records() -> Check {
    construct_and_match! {
        AuthorizationDateRole { role } = bd::AuthorizationDateRole::new("synthetic".parse()?);
        DrugDiseaseReference { namespace } = bd::DrugDiseaseReference::new("synthetic".parse()?, "synthetic".parse()?);
        DrugIdentity { id } = bd::DrugIdentity::new(
            "TEST:1".parse()?,
            "synthetic".parse()?,
            bd::DrugIdentityLevel::Ingredient
        );
        DrugIdentityRelation { identity } = bd::DrugIdentityRelation::new(
            bd::DrugIdentity::new(
                "TEST:1".parse()?,
                "synthetic".parse()?,
                bd::DrugIdentityLevel::Ingredient
            ),
            "synthetic".parse()?,
            bd::Attribution::new("synthetic".parse()?)
        );
        DrugIndication { indication } = bd::DrugIndication::default();
        DrugIndicationClaim { drug } = bd::DrugIndicationClaim::new(
            bd::DrugIdentity::new(
                "TEST:1".parse()?,
                "synthetic".parse()?,
                bd::DrugIdentityLevel::Ingredient
            ),
            bd::DrugIndication::default(),
            bd::Attribution::new("synthetic".parse()?)
        );
        DrugInteractionLevel { level } = bd::DrugInteractionLevel::default();
        DrugLabelHeading { heading } = bd::DrugLabelHeading::new("synthetic".parse()?);
        DrugLabelOutline { recent_major_changes } = bd::DrugLabelOutline::default();
        DrugLabelPassage { heading } = bd::DrugLabelPassage::default();
        DrugLabelReference { id } = bd::DrugLabelReference::new(
            "TEST:1".parse()?,
            bd::Attribution::new("synthetic".parse()?)
        );
        DrugLabelSection { label } = bd::DrugLabelSection::new(
            bd::DrugLabelReference::new(
                "TEST:1".parse()?,
                bd::Attribution::new("synthetic".parse()?)
            ),
            "synthetic".parse()?,
            "synthetic".into()
        );
        DrugLabelTableContext { table_header } = bd::DrugLabelTableContext::default();
        DrugLabelVersion { approved } = bd::DrugLabelVersion::new("synthetic".parse()?);
        DrugMarketAuthorization { record } = bd::DrugMarketAuthorization::default();
        DrugNativeReference { ref_type } = bd::DrugNativeReference::new("synthetic".parse()?);
        DrugNativeTarget { namespace } = bd::DrugNativeTarget::new("synthetic".parse()?, "synthetic".parse()?);
        DrugProduct { identity } = bd::DrugProduct::new(
            bd::DrugIdentity::new(
                "TEST:1".parse()?,
                "synthetic".parse()?,
                bd::DrugIdentityLevel::Ingredient
            ),
            bd::Attribution::new("synthetic".parse()?)
        );
        DrugRecord { identity } = bd::DrugRecord::new(
            bd::DrugIdentity::new(
                "TEST:1".parse()?,
                "synthetic".parse()?,
                bd::DrugIdentityLevel::Ingredient
            ),
            bd::DrugRecordDetails::default()
        );
        DrugRecordDetails { alternate_names } = bd::DrugRecordDetails::default();
        DrugStage { field } = bd::DrugStage::new("synthetic".into(), "synthetic".into());
    }
    Ok(())
}

#[test]
fn gene_records() -> Check {
    construct_and_match! {
        CancerPtpm { tissue } = bd::CancerPtpm::new(
            "synthetic".parse()?,
            serde_json::from_str(r#"{"value":1.0,"unit":"nTPM"}"#)?
        );
        CivicGene { id } = bd::CivicGene::new(bd::SourceIdentifier::new("synthetic".parse()?, 1));
        ClinGenActionabilityPair { outcome } = bd::ClinGenActionabilityPair::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        ClinGenActionabilityRow { disease } = bd::ClinGenActionabilityRow::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        ClinGenDosage { haploinsufficiency } = bd::ClinGenDosage::default();
        ClinGenGeneDosage { score } = bd::ClinGenGeneDosage::default();
        ClinGenRegion { id } = bd::ClinGenRegion::new("synthetic".parse()?);
        ClinGenRegionDosage { score } = bd::ClinGenRegionDosage::new(1);
        Constraint { pli } = bd::Constraint::new("NM_000001".parse()?, "synthetic".parse()?);
        Gene { hgnc_id } = bd::Gene::new("HGNC:1".parse()?, "TEST1".parse()?);
        GeneExpression { rna_tissue_specificity } = bd::GeneExpression::default();
        GeneMatch { kind } = bd::GeneMatch::new(bd::MatchKind::Symbol, "synthetic".parse()?);
        GeneSearchRow { hgnc_id } = bd::GeneSearchRow::new("HGNC:1".parse()?, "TEST1".parse()?);
        Oncokb { version } = bd::Oncokb::new(bd::OncokbTranscript::default(), bd::OncokbTranscript::default());
        OncokbCard { gene_type } = bd::OncokbCard::default();
        OncokbTranscript { isoform } = bd::OncokbTranscript::default();
        Summary { text } = bd::Summary::new("synthetic".parse()?, bd::SummarySource::RefSeq);
        TissueNtpm { tissue } = bd::TissueNtpm::new(
            "synthetic".parse()?,
            serde_json::from_str(r#"{"value":1.0,"unit":"nTPM"}"#)?
        );
        WithdrawnGene { hgnc_id } = bd::WithdrawnGene::new("HGNC:1".parse()?, "TEST1".parse()?);
    }
    Ok(())
}

#[test]
fn grant_records() -> Check {
    construct_and_match! {
        Grant { project } = bd::Grant::new("synthetic".parse()?, 1);
        GrantInstitute { abbreviation } = bd::GrantInstitute::new("synthetic".parse()?);
        GrantInvestigator { name } = bd::GrantInvestigator::new("synthetic".parse()?);
        GrantOrganization { name } = bd::GrantOrganization::default();
    }
    Ok(())
}

#[test]
fn gwas_records() -> Check {
    construct_and_match! {
        GwasAncestry { stage } = bd::GwasAncestry::new("synthetic".parse()?);
        GwasAssociation { id } = bd::GwasAssociation::new("association:1".parse()?);
        GwasCatalogAllele { identifier } = bd::GwasCatalogAllele::new("synthetic".parse()?, bd::GwasCatalogAlleleKind::Position);
        GwasCountry { country } = bd::GwasCountry::default();
        GwasEffectAllele { rs_id } = bd::GwasEffectAllele::new("synthetic".parse()?);
        GwasLocus { description } = bd::GwasLocus::default();
        GwasReportedGene { name } = bd::GwasReportedGene::default();
        GwasStudy { id } = bd::GwasStudy::new("GCST000001".parse()?);
        GwasStudySample { ancestry } = bd::GwasStudySample::new("synthetic".parse()?, 1);
        GwasTrait { namespace } = bd::GwasTrait::new("EFO_0000001".parse()?);
    }
    Ok(())
}

#[test]
fn pathway_records() -> Check {
    construct_and_match! {
        Pathway { id } = bd::Pathway::new(bd::PathwayId::Reactome("R-HSA-1".parse()?), bd::PathwaySpecies::Human );
        PathwayLiteratureRef { db_id } = bd::PathwayLiteratureRef::new(bd::SourceIdentifier::new("synthetic".parse()?, 1.try_into()?));
        PathwayMember { node_id } = bd::PathwayMember::new(
            bd::PathwaySourceRef::new(bd::SourceIdentifierNamespace::Unknown, "synthetic".parse()?),
            1
        );
        PathwayParticipant { db_id } = bd::PathwayParticipant::new(bd::SourceIdentifier::new("synthetic".parse()?, 1.try_into()?));
        PathwayRef { id } = bd::PathwayRef::new("R-HSA-1".parse()?);
        PathwaySourceRef { namespace } = bd::PathwaySourceRef::new(bd::SourceIdentifierNamespace::Unknown, "synthetic".parse()?);
        PathwaySummation { db_id } = bd::PathwaySummation::new(bd::SourceIdentifier::new("synthetic".parse()?, 1.try_into()?));
    }
    Ok(())
}

#[test]
fn pgx_records() -> Check {
    construct_and_match! {
        PgxAllelePhenotype { id } = bd::PgxAllelePhenotype::new(bd::SourceIdentifier::new("synthetic".parse()?, 1));
        PgxAnnotationDetail { id } = bd::PgxAnnotationDetail::new(bd::SourceIdentifier::new("synthetic".parse()?, 1), "PA1".parse()?);
        PgxAnnotationHeader { id } = bd::PgxAnnotationHeader::new(bd::SourceIdentifier::new("synthetic".parse()?, 1), "PA1".parse()?);
        PgxAnnotationHistory { id } = bd::PgxAnnotationHistory::new(bd::SourceIdentifier::new("synthetic".parse()?, 1));
        PgxAnnotationReference { obj_cls } = bd::PgxAnnotationReference::new("synthetic".into(), "PA1".parse()?);
        PgxCrossReference { id } = bd::PgxCrossReference::new(bd::SourceIdentifier::new("synthetic".parse()?, 1));
        PgxDiplotypeReference { id } = bd::PgxDiplotypeReference::new(bd::SourceIdentifier::new("synthetic".parse()?, 1));
        PgxDiplotypeResult { genesymbol } = bd::PgxDiplotypeResult::new("TEST1".parse()?, "synthetic".into());
        PgxDrugIdentity { name } = bd::PgxDrugIdentity::new("synthetic".into());
        PgxDrugRecommendation { id } = bd::PgxDrugRecommendation::new(
            bd::SourceIdentifier::new("synthetic".parse()?, 1),
            "TEST:1".parse()?,
            Default::default()
        );
        PgxEvidenceTerm { id } = bd::PgxEvidenceTerm::new(bd::SourceIdentifier::new("synthetic".parse()?, 1));
        PgxGeneIdentity { symbol } = bd::PgxGeneIdentity::new("TEST1".parse()?);
        PgxGuidelineGene { url } = bd::PgxGuidelineGene::new("TEST1".parse()?);
        PgxGuidelineReference { guideline_name } = bd::PgxGuidelineReference::new("synthetic".into());
        PgxLocation { id } = bd::PgxLocation::new(bd::SourceIdentifier::new("synthetic".parse()?, 1));
        PgxObjectReference { obj_cls } = bd::PgxObjectReference::new("PA1".parse()?);
        PgxPair { pairid } = bd::PgxPair::new(bd::SourceIdentifier::new("synthetic".parse()?, 1), "TEST1".parse()?);
        PgxRecommendation { recommendationid } = bd::PgxRecommendation::new(
            bd::SourceIdentifier::new("synthetic".parse()?, 1),
            Default::default()
        );
    }
    Ok(())
}

#[test]
fn phenotype_records() -> Check {
    construct_and_match! {
        PhenotypeAncestor { id } = bd::PhenotypeAncestor::new("TEST:1".parse()?);
        PhenotypeAssociationCount { key } = bd::PhenotypeAssociationCount::new("TEST:1".parse()?, "TEST:1".parse()?);
        PhenotypeBestMatch { term } = bd::PhenotypeBestMatch::new("TEST:1".parse()?, "TEST:1".parse()?);
        PhenotypeHeader { id } = bd::PhenotypeHeader::new(
            "HP:0000001".parse()?,
            bd::Attribution::new("synthetic".parse()?)
        );
        PhenotypeHierarchyLink { id } = bd::PhenotypeHierarchyLink::new(
            "TEST:1".parse()?,
            bd::PhenotypeHierarchyRelation::Parent,
            bd::Attribution::new("synthetic".parse()?)
        );
        PhenotypeMatch { rank } = bd::PhenotypeMatch::new(1, "TEST:1".parse()?, bd::FiniteNumber::new(1.0)?);
        PhenotypeMatchMethod { metric } = bd::PhenotypeMatchMethod::default();
        PhenotypeMatchTerm { id } = bd::PhenotypeMatchTerm::new("HP:0000001".parse()?);
        PhenotypeSynonym { value } = bd::PhenotypeSynonym::new(
            "synthetic".into(),
            bd::Attribution::new("synthetic".parse()?)
        );
        PhenotypeTermStatus { obsolete } = bd::PhenotypeTermStatus::default();
        PhenotypeXref { id } = bd::PhenotypeXref::new("TEST:1".parse()?, bd::Attribution::new("synthetic".parse()?) );
    }
    Ok(())
}

#[test]
fn protein_records() -> Check {
    construct_and_match! {
        InteractionEvidence { experiments } = bd::InteractionEvidence::default();
        Protein { accession } = bd::Protein::<bd::UniProtAcc>::new("P00001".parse()?);
        ProteinAudit { entry_version } = bd::ProteinAudit::default();
        ProteinChemblTarget { id } = bd::ProteinChemblTarget::new("synthetic".parse()?, 1, 1);
        ProteinComplexHeader { id } = bd::ProteinComplexHeader::new(
            "CPX-1".parse()?,
            1,
            1,
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        ProteinComplexMember { id } = bd::ProteinComplexMember::new("synthetic".parse()?, "synthetic".parse()?);
        ProteinDomainFragment { span } = bd::ProteinDomainFragment::new(bd::UncertainSpan0::new(
            Some(bd::Bound::new(Some(0), Some(0))?),
            Some(bd::Bound::new(Some(1), Some(1))?)
        )?);
        ProteinDomainLocation { fragments } = bd::ProteinDomainLocation::default();
        ProteinDomainMatch { id } = bd::ProteinDomainMatch::new(
            "IPR000001".parse()?,
            "P00001-1".parse()?,
            bd::Attribution::new("synthetic".parse()?)
        );
        ProteinFeature { feature } = bd::ProteinFeature::new(
            bd::UniProtFeature::new(
                "P00001-1".parse()?,
                bd::UncertainSpan0::new(
                    Some(bd::Bound::new(Some(0), Some(0))?),
                    Some(bd::Bound::new(Some(1), Some(1))?)
                )?,
                bd::Term::new("synthetic".parse()?)
            ),
            bd::Attribution::new("synthetic".parse()?),
            bd::ProteinCoordinateConvention::OneBasedInclusive
        );
        ProteinDisease { name } = bd::ProteinDisease::new("synthetic".parse()?);
        ProteinDiseaseNote { text } = bd::ProteinDiseaseNote::new("synthetic".parse()?);
        ProteinEvidence { code } = bd::ProteinEvidence::new("ECO:0000001".parse()?);
        ProteinFunction { molecule } = bd::ProteinFunction::new("synthetic".parse()?);
        ProteinHeader { protein } = bd::ProteinHeader::new(
            bd::Protein::<bd::UniProtIsoform>::new("P00001-1".parse()?),
            1,
            true,
            "synthetic".parse()?
        );
        ProteinInteraction { name } = bd::ProteinInteraction::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            bd::FiniteNumber::new(1.0)?,
            bd::InteractionEvidence::default()
        );
        ProteinIsoform { ids } = bd::ProteinIsoform::new(bd::ProteinSequenceAvailability::Available);
        ProteinMemberSignature { namespace } = bd::ProteinMemberSignature::new("synthetic".parse()?, "synthetic".parse()?);
        ProteinSequence { accession } = bd::ProteinSequence::new(
            "P00001-1".parse()?,
            bd::AminoAcids::new("A")?,
            1,
            bd::ProteinAudit::default()
        );
        ProteinStructureProperty { key } = bd::ProteinStructureProperty::new("synthetic".parse()?, "synthetic".parse()?);
        ProteinStructureRef { namespace } = bd::ProteinStructureRef::new("synthetic".parse()?, "synthetic".parse()?);
    }
    Ok(())
}

#[test]
fn source_identifier_records() -> Check {
    construct_and_match! {
        SourceIdentifier { namespace } = bd::SourceIdentifier::new("synthetic".parse()?, 1);
    }
    Ok(())
}

#[test]
fn source_release_records() -> Check {
    construct_and_match! {
        SourceRelease { version } = bd::SourceRelease::default();
    }
    Ok(())
}

#[test]
fn source_shapes_records() -> Check {
    construct_and_match! {
        CohortObservation { subject } = bd::CohortObservation::new(
            bd::VariantRef::allele("rs1".parse()?),
            "synthetic".parse()?,
            bd::CohortUnit::Samples,
            1,
            bd::Attribution::new("synthetic".parse()?)
        );
        ConditionCount { condition } = bd::ConditionCount::new(bd::SourceConcept::new("synthetic".parse()?), 1);
        Method { label } = bd::Method::new("synthetic".parse()?);
    }
    Ok(())
}

#[test]
fn study_records() -> Check {
    construct_and_match! {
        Study { header } = bd::Study::new(
            bd::StudyHeader::new("synthetic_study".parse()?),
            "synthetic".into(),
            true,
            true
        );
        StudyCopyNumberCounts { study_id } = bd::StudyCopyNumberCounts::new(
            "synthetic_study".parse()?,
            "synthetic_profile".parse()?,
            bd::NcbiGeneId::new(1)?,
            1,
            1,
            1
        );
        StudyFile { name } = bd::StudyFile::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?,
            "0123456789abcdef0123456789abcdef01234567".parse()?,
            1,
            bd::StudyFileKind::File
        );
        StudyHeader { study_id } = bd::StudyHeader::new("synthetic_study".parse()?);
        StudyMutation { sample_id } = bd::StudyMutation::new("synthetic".parse()?);
        StudyMutationAllele { sample_id } = bd::StudyMutationAllele::new("synthetic".parse()?);
        StudyProfile { molecular_profile_id } = bd::StudyProfile::new("synthetic_profile".parse()?, "synthetic_study".parse()?);
        StudyResourceCount { resource_id } = bd::StudyResourceCount::new(
            "synthetic_resource".parse()?,
            true,
            "synthetic_study".parse()?
        );
        StudySample { sample_id } = bd::StudySample::new("synthetic".parse()?);
        StudySampleList { sample_list_id } = bd::StudySampleList::new("synthetic_list".parse()?, "synthetic_study".parse()?);
        StudyStructuralVariant { sample_id } = bd::StudyStructuralVariant::new("synthetic".parse()?);
    }
    Ok(())
}

#[test]
fn trial_detail_records() -> Check {
    construct_and_match! {
        TrialArm { label } = bd::TrialArm::default();
        TrialDate { date } = bd::TrialDate::new(bd::PublisherDate::from_text("2026-01"));
        TrialEligibility { minimum_age } = bd::TrialEligibility::default();
        TrialIdentifier { namespace } = bd::TrialIdentifier::new(bd::SourceIdentifier::new(
            "synthetic".parse()?,
            "synthetic".parse()?
        ));
        TrialIntervention { name } = bd::TrialIntervention::default();
        TrialOutcome { kind } = bd::TrialOutcome::new(bd::TrialOutcomeKind::Primary);
        TrialProtocol { id } = bd::TrialProtocol::new(
            bd::SourceIdentifier::new("synthetic".parse()?, "synthetic".parse()?),
            bd::TrialProtocolSummary::default()
        );
        TrialProtocolSummary { title } = bd::TrialProtocolSummary::default();
    }
    Ok(())
}

#[test]
fn trial_nci_records() -> Check {
    construct_and_match! {
        TrialBiomarker { ncit_id } = bd::TrialBiomarker::new("C1".parse()?);
        TrialCodedArm { label } = bd::TrialCodedArm::default();
        TrialCodedOutcome { kind } = bd::TrialCodedOutcome::default();
        TrialCriterion { description } = bd::TrialCriterion::default();
        TrialDisease { name } = bd::TrialDisease::new("C1".parse()?, Box::default());
        TrialDiseaseRef { name } = bd::TrialDiseaseRef::new("C1".parse()?);
        TrialInterventionConcept { name } = bd::TrialInterventionConcept::new("C1".parse()?);
        TrialSiteSummary { name } = bd::TrialSiteSummary::new("synthetic".parse()?);
        TrialStructuredEligibility { eligibility } = bd::TrialStructuredEligibility::new(bd::TrialEligibility::default());
    }
    Ok(())
}

#[test]
fn trial_organization_records() -> Check {
    construct_and_match! {
        TrialOrganization { name } = bd::TrialOrganization::default();
    }
    Ok(())
}

#[test]
fn trial_publications_records() -> Check {
    construct_and_match! {
        TrialDocument { filename } = bd::TrialDocument::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            bd::License::CcBy
        );
        TrialDocumentCover { version } = bd::TrialDocumentCover::default();
        TrialReference { pmid } = bd::TrialReference::default();
    }
    Ok(())
}

#[test]
fn trial_results_records() -> Check {
    construct_and_match! {
        TrialAdverseEvents { frequency_threshold } = bd::TrialAdverseEvents::default();
        TrialBaseline { population_description } = bd::TrialBaseline::default();
        TrialBaselineMeasure { title } = bd::TrialBaselineMeasure::default();
        TrialEnrollment { count } = bd::TrialEnrollment::new(1);
        TrialEvent { term } = bd::TrialEvent::default();
        TrialEventGroup { id } = bd::TrialEventGroup::default();
        TrialEventStats { group_id } = bd::TrialEventStats::default();
        TrialFlowAchievement { group_id } = bd::TrialFlowAchievement::default();
        TrialFlowDrop { kind } = bd::TrialFlowDrop::default();
        TrialFlowMilestone { kind } = bd::TrialFlowMilestone::default();
        TrialFlowPeriod { title } = bd::TrialFlowPeriod::default();
        TrialFlowReason { group_id } = bd::TrialFlowReason::default();
        TrialParticipantFlow { pre_assignment_details } = bd::TrialParticipantFlow::default();
        TrialPostedOutcome { kind } = bd::TrialPostedOutcome::default();
        TrialResultAnalysis { group_ids } = bd::TrialResultAnalysis::default();
        TrialResultCategory { title } = bd::TrialResultCategory::default();
        TrialResultClass { title } = bd::TrialResultClass::default();
        TrialResultCount { group_id } = bd::TrialResultCount::default();
        TrialResultDenominator { units } = bd::TrialResultDenominator::default();
        TrialResultGroup { id } = bd::TrialResultGroup::default();
        TrialResultMeasurement { group_id } = bd::TrialResultMeasurement::default();
    }
    Ok(())
}

#[test]
fn trial_sites_records() -> Check {
    construct_and_match! {
        TrialContact { name } = bd::TrialContact::default();
        TrialLocation { facility } = bd::TrialLocation::default();
        TrialOfficial { name } = bd::TrialOfficial::default();
    }
    Ok(())
}

#[test]
fn uniprot_feature_records() -> Check {
    construct_and_match! {
        UniProtFeature { protein } = bd::UniProtFeature::new(
            "P00001-1".parse()?,
            bd::UncertainSpan0::new(
                Some(bd::Bound::new(Some(0), Some(0))?),
                Some(bd::Bound::new(Some(1), Some(1))?)
            )?,
            bd::Term::new("synthetic".parse()?)
        );
    }
    Ok(())
}

#[test]
fn variant_records() -> Check {
    construct_and_match! {
        AlphaGenomeBiosample { kind } = bd::AlphaGenomeBiosample::new("synthetic".into());
        AlphaGenomeGene { gene_id } = bd::AlphaGenomeGene::new("synthetic".parse()?);
        AlphaGenomeOntology { namespace } = bd::AlphaGenomeOntology::new(bd::AlphaGenomeOntologyType::Unspecified, 1);
        AlphaGenomeTrack { name } = bd::AlphaGenomeTrack::new("synthetic".into());
        AlphaGenomeValue { tensor_index } = bd::AlphaGenomeValue::new(
            [0, 0, 0],
            bd::AlphaGenomeScalar::from_float32(1.0)?,
            bd::AlphaGenomeTrack::new("synthetic".into())
        );
        CosmicRecord { cosmic_id } = bd::CosmicRecord::new("COSM1".parse()?);
        GnomadCounts { frequency } = bd::GnomadCounts::new(bd::PopulationDataType::Exomes);
        GnomadPopulation { variant } = bd::GnomadPopulation::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            bd::Build::GRCh38
        );
        HgvsNormalization { normalized } = bd::HgvsNormalization::default();
        HgvsNormalizationField { field } = bd::HgvsNormalizationField::new("synthetic".into(), "synthetic".into());
        HgvsTranscriptFit { hgvs } = bd::HgvsTranscriptFit::new("synthetic".into());
        HotspotAlternate { amino_acid } = bd::HotspotAlternate::new("synthetic".parse()?);
        HotspotRecord { gene } = bd::HotspotRecord::new("TEST1".parse()?, "synthetic".parse()?);
        PredictorContext { field } = bd::PredictorContext::new("synthetic".parse()?);
        PredictorScore { gene } = bd::PredictorScore::new(
            bd::VariantRef::allele("rs1".parse()?),
            "synthetic".parse()?,
            bd::FiniteNumber::new(1.0)?,
            bd::Attribution::new("synthetic".parse()?)
        );
        UncheckedRepresentation { source } = bd::UncheckedRepresentation::new("synthetic".parse()?, "synthetic".into());
        Variant { ids } = bd::Variant::default();
        VariantTranscript { component } = bd::VariantTranscript::new("synthetic".parse()?, "synthetic".parse()?);
    }
    Ok(())
}

#[test]
fn variant_statement_records() -> Check {
    construct_and_match! {
        AssertionAssessment { criterion } = bd::AssertionAssessment::default();
        AssertionCondition { database } = bd::AssertionCondition::default();
        AssertionConditionRelationship { relationship_type } = bd::AssertionConditionRelationship::default();
        AssertionDetail { impact_assertion_type } = bd::AssertionDetail::default();
        AssertionDocument { uuid } = bd::AssertionDocument::new(
            "synthetic".parse()?,
            "synthetic".parse()?,
            "synthetic".parse()?
        );
        AssertionObservation { origin } = bd::AssertionObservation::default();
        Attribution { approved } = bd::Attribution::new("synthetic".parse()?);
        CivicCommonStatement { claim } = bd::CivicCommonStatement::new(bd::Statement::new(
            bd::Subject::gene(bd::GeneRef::new(None, None, None, "TEST1".parse()?)?),
            bd::Proposition::Pathogenicity,
            bd::Term::new("synthetic".parse()?),
            bd::Attribution::new("synthetic".parse()?)
        ));
        CivicMember { record } = bd::CivicMember::new(bd::PublisherRecord::new(
            bd::SourceIdentifierNamespace::Unknown,
            "synthetic".parse()?
        ));
        CivicNativeClaim { classification } = bd::CivicNativeClaim::new(bd::Attribution::new("synthetic".parse()?));
        CivicProfile { record } = bd::CivicProfile::new(bd::PublisherRecord::new(
            bd::SourceIdentifierNamespace::Unknown,
            "synthetic".parse()?
        ));
        CivicProfileName { id } = bd::CivicProfileName::new("synthetic".parse()?);
        CivicStatement { statement_unmapped } = bd::CivicStatement::new(bd::PublisherRecord::new(
            bd::SourceIdentifierNamespace::Unknown,
            "synthetic".parse()?
        ));
        CivicTherapy { id } = bd::CivicTherapy::default();
        ClinvarHaplotype { id } = bd::ClinvarHaplotype::new(
            bd::ClinVarVariationId::new(1)?,
            "VCV000000001".parse()?,
            "1".parse()?,
            "2".parse()?,
            Box::new([bd::ClinvarHaplotypeMember::new(
                bd::ClinVarVariationId::new(2)?,
                "1".parse()?
            )])
        )?;
        ClinvarHaplotypeMember { id } = bd::ClinvarHaplotypeMember::new(bd::ClinVarVariationId::new(1)?, "1".parse()?);
        ClinvarIncluded { record } = bd::ClinvarIncluded::new("VCV000000001".parse()?, Box::default());
        ClinvarSummaryClassification { domain } = bd::ClinvarSummaryClassification::new(
            bd::ClinvarClassificationCode::GERMLINE, "synthetic".parse()?
        );
        ClinvarVariationTitle { label } = bd::ClinvarVariationTitle::default();
        SourceConcept { id } = bd::SourceConcept::new("synthetic".parse()?);
        CuratedImplication { level } = bd::CuratedImplication::default();
        CuratedVariant { hugo_symbol } = bd::CuratedVariant::default();
        DrugConcept { id } = bd::DrugConcept::default();
        PublisherRecord { namespace } = bd::PublisherRecord::new(bd::SourceIdentifierNamespace::Unknown, "synthetic".parse()?);
        SourceReference { role } = bd::SourceReference::new(
            bd::SourceReferenceRole::ClassificationSupport,
            bd::SourceReferenceSystem::Pubmed,
            "synthetic".parse()?
        );
        Statement { method } = bd::Statement::new(
            bd::Subject::gene(bd::GeneRef::new(None, None, None, "TEST1".parse()?)?),
            bd::Proposition::Pathogenicity,
            bd::Term::new("synthetic".parse()?),
            bd::Attribution::new("synthetic".parse()?)
        );
        Term { label } = bd::Term::new("synthetic".parse()?);
        TextCitation { text } = bd::TextCitation::default();
        UnmappedAssertion { classification } = bd::UnmappedAssertion::new(bd::Attribution::new("synthetic".parse()?));
        VariantAssertion { kind } = bd::VariantAssertion::new(bd::AssertionKind::Vcv, bd::ClassificationType::Germline);
    }
    Ok(())
}

#[test]
fn optional_publisher_fields_remain_writable_and_matchable() -> Check {
    let mut term = bd::Term::new("synthetic term".parse()?);
    assert!(
        term.codings.is_empty(),
        "the omitted coding list starts empty"
    );
    term.codings = Box::new([bd::FrameworkCode::ClinvarClassificationType(
        bd::ClinvarClassificationCode::GERMLINE,
    )]);
    let bd::Term { label, codings, .. } = term;
    assert_eq!(label.as_str(), "synthetic term");
    assert!(matches!(
        codings.as_ref(),
        [bd::FrameworkCode::ClinvarClassificationType(code)] if *code == bd::ClinvarClassificationCode::GERMLINE
    ));

    let default = bd::CuratedImplication::default();
    let bd::CuratedImplication {
        statement,
        statement_unmapped,
        ..
    } = default;
    assert!(
        statement.is_none() && statement_unmapped,
        "the default keeps the statement unmapped"
    );
    Ok(())
}
