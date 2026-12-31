// Keep the public variants and their stable codes in one declaration.
macro_rules! errors {
    ($( $(#[$doc:meta])* $variant:ident => $code:literal ),+ $(,)?) => {
        /// A rejected value, without retaining the input text.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[non_exhaustive]
        pub enum Error { $( $(#[$doc])* $variant, )+ }
        impl Error {
            /// Return the stable machine-readable code.
            pub const fn code(self) -> &'static str {
                match self { $(Self::$variant => $code,)+ }
            }
        }
    };
}

errors! {
    /// A vocabulary's term has an empty id.
    VocabularyIdEmpty => "vocabulary.id.empty",
    /// Two of a vocabulary's terms have one id.
    VocabularyIdRepeated => "vocabulary.id.repeated",
    /// A vocabulary's term has an other name that is empty or only white space.
    VocabularyOtherNameBlank => "vocabulary.other_name.blank",
    /// A vocabulary's term has a parent that is not in the vocabulary.
    VocabularyParentUnknown => "vocabulary.parent.unknown",
    /// A vocabulary's term is apart from one that is not in the vocabulary.
    VocabularyApartUnknown => "vocabulary.apart.unknown",
    /// A vocabulary's term is apart from itself.
    VocabularyApartItself => "vocabulary.apart.itself",
    /// Going up from a vocabulary's term leads back to it.
    VocabularyLoop => "vocabulary.loop",
    /// An article needs at least one checked identity.
    ArticleIdentityRequired => "article identity required",
    /// The checked value was rejected.
    GwasValueInvalid => "gwas.value.invalid",
    /// The checked value was rejected.
    ReportIdInvalid => "report.id.invalid",
    /// The checked value was rejected.
    CellLineIdInvalid => "cell_line.id.invalid",
    /// The checked value was rejected.
    ReactomeIdInvalid => "id.reactome.invalid",
    /// The checked value was rejected.
    HpIdInvalid => "invalid_hp_id",
    /// The checked value was rejected.
    AuthorIdSyntax => "author.id.syntax",
    /// The checked value was rejected.
    AuthorIdChecksum => "author.id.checksum",
    /// The checked value was rejected.
    WikiPathwaysIdInvalid => "id.wikipathways.invalid",
    /// The checked value was rejected.
    PathwayIdInvalid => "id.pathway.invalid",
    /// The checked value was rejected.
    TrialCoordinatesInvalid => "trial.coordinates_invalid",
    /// The checked value was rejected.
    LicenseUnknown => "license.unknown",
    /// The checked value was rejected.
    ArticleMatchKindUnknown => "article.match_kind.unknown",
    /// The checked value was rejected.
    ProteinBoundAbsent => "protein.bound.absent",
    /// A UniProt disease comment supplied neither a disease nor a note.
    ProteinDiseaseEmpty => "protein.disease.empty",
    /// An isoform transcript reference lacked its accession version.
    ProteinTranscriptVersionRequired => "protein.transcript.version_required",

    /// The study identifier or import timestamp did not match its documented format.
    StudyValueInvalid => "study.value.invalid",
    /// Invalid amino-acid residue text.
    ProteinResidueInvalid => "protein.residue.invalid",
    /// A protein site ends before its position.
    ProteinSiteOrder => "protein.site.order",
    /// Malformed UniProt accession or isoform suffix.
    UniProtIsoformInvalid => "id.uniprot_isoform.invalid",
    /// Malformed integrated InterPro accession.
    InterProIdInvalid => "id.interpro.invalid",
    /// Malformed Complex Portal accession.
    ComplexPortalIdInvalid => "id.complex_portal.invalid",
    /// Invalid ClinPGx object accession.
    ClinPgxAccession => "id.clinpgx.invalid",
    /// A panel target's kind of change, subject and method do not fit together.
    PanelTargetMismatch => "panel.target.mismatch",
    /// A panel lists the same target twice.
    PanelTargetDuplicate => "panel.target.duplicate",
    /// A panel target states a detection limit of zero.
    PanelDetectionLimitZero => "panel.detection_limit.zero",
    /// A panel lists no target and does not say that it has no fixed list.
    PanelTargetsEmpty => "panel.targets.empty",
    /// An exon, intron or codon range runs backwards.
    PanelStretchOrder => "panel.stretch.order",
    /// A stretch of positions holds no position.
    PanelPositionsEmpty => "panel.positions.empty",
    /// A stretch of chromosome bands names no known chromosome or end.
    PanelBandsInvalid => "panel.bands.invalid",
    /// The text or alteration does not state one exact change.
    PanelExactChangeInvalid => "panel.exact_change.invalid",
    /// A panel left use before it came into use.
    PanelDatesOrder => "panel.dates.order",
    /// A stated list of samples is empty or repeats a sample.
    PanelSamplesInvalid => "panel.samples.invalid",
    /// The publisher's diagnostic identifier did not match its documented format.
    DiagnosticIdInvalid => "diagnostic.id.invalid",
    /// The identifier did not match the drug publisher's format.
    DrugIdInvalid => "drug.id.invalid",
    /// The relation did not name a gene or a publisher-specific target.
    DrugTargetAbsent => "drug.target_absent",
    /// Interaction provenance repeats a primary or further attribution.
    DrugAttributionDuplicate => "drug.attribution_duplicate",
    /// The source identity level is outside the closed vocabulary.
    DrugIdentityLevelUnknown => "drug.identity_level.unknown",
    /// A shared numeric value violates its bounds.
    PopulationCountExceedsNumber => "population.count.exceeds_number",
    /// A shared numeric value violates its bounds.
    PopulationFrequencyRange => "population.frequency.range",
    /// A mitochondrial field appears on a known non-mitochondrial allele.
    PopulationMitochondrialFieldMisplaced => "population.mt_field.misplaced",
    /// A source grpmax group appears on a named ancestry stratum.
    PopulationGrpmaxMisplaced => "population.grpmax.misplaced",
    /// A reason for a missing count contradicts another observation, allele number or depth.
    PopulationNoCountConflict => "population.no_count.conflict",
    /// A median read depth and its coverage release must appear together.
    PopulationMedianDepthIncomplete => "population.median_depth.incomplete",
    /// A shared numeric value violates its bounds.
    NumberNonFinite => "number.value.non_finite",
    /// A count cannot be negative.
    CountNegative => "count.negative",
    /// A subject reference lacks its source identity or notation.
    VariantRefInvalid => "variant.reference.invalid",
    /// A profile expression has invalid syntax or relations.
    ProfileExpressionInvalid => "variant.profile.expression_invalid",
    /// The expression names a member missing from the profile.
    ProfileMemberMissing => "variant.profile.member_missing",
    /// The profile repeats the identifier of a member.
    ProfileMemberDuplicate => "variant.profile.member_duplicate",
    /// A concept identifier lacks a checked prefix or local part.
    CurieInvalid => "concept.curie.invalid",
    /// A ClinGen SOP version did not match `SOP` followed by a positive whole number.
    ClinGenSopInvalid => "clingen.sop.invalid",
    /// A CIViC evidence star rating was outside the inclusive range 1 to 5.
    CivicRatingRange => "civic.rating.range",
    /// An evidence criterion has an empty rule or an empty strength.
    CriterionPartEmpty => "criterion.part.empty",
    /// An evidence criterion's known strength belongs only to rules of the opposite direction.
    CriterionStrengthMismatch => "criterion.strength.mismatch",
    /// The shared grammar refused the value.
    AccessionDigitsWidth => "accession.digits.width",
    /// The shared grammar refused the value.
    AccessionVersionMissing => "accession.version.missing",
    /// The shared grammar refused the value.
    AccessionVersionLeadingZero => "accession.version.leading_zero",
    /// The shared grammar refused the value.
    AccessionVersionOverflow => "accession.version.overflow",
    /// The shared grammar refused the value.
    AccessionLrgInvalid => "accession.lrg.invalid",
    /// The shared grammar refused the value.
    SequenceRna => "sequence.base.rna",
    /// The shared grammar refused the value.
    ExpressionSyntaxUnknown => "expression.syntax.unknown",
    /// The common value refused this input.
    IntervalBuildAbsent => "coord.interval.build_absent",
    /// The common value refused this input.
    IntervalBuildMismatch => "coord.interval.build_mismatch",
    /// The common value refused this input.
    IntervalChromosomeMismatch => "coord.interval.chromosome_mismatch",
    /// The common value refused this input.
    AccessionVersionPresent => "accession.version.present",
    /// The common value refused this input.
    ManeStatusUnknown => "gene.mane.status_unknown",
    /// The common value refused this input.
    GeneRefLabelEmpty => "gene.ref.label_empty",
    /// The common value refused this input.
    CodingChangeInvalid => "hgvs.coding.invalid",
    /// The common value refused this input.
    HgvsTextEmpty => "hgvs.text.empty",
    /// The common value refused this input.
    HgvsReferenceMissing => "hgvs.reference.missing",
    /// The common value refused this input.
    HgvsReferenceInvalid => "hgvs.reference.invalid",
    /// The common value refused this input.
    HgvsInnerReferenceInvalid => "hgvs.inner_reference.invalid",
    /// The common value refused this input.
    HgvsSyntaxUnknown => "hgvs.syntax.unknown",
    /// The common value refused this input.
    HgvsBodyEmpty => "hgvs.body.empty",
    /// The common value refused this input.
    HgvsBodyUnprintable => "hgvs.body.unprintable",
    /// The common value refused this input.
    RsIdInvalid => "id.rs.invalid",
    /// The common value refused this input.
    CaIdInvalid => "id.ca.invalid",
    /// The common value refused this input.
    PaIdInvalid => "id.pa.invalid",
    /// The common value refused this input.
    VcvIdInvalid => "id.vcv.invalid",
    /// The common value refused this input.
    RcvIdInvalid => "id.rcv.invalid",
    /// The common value refused this input.
    ScvIdInvalid => "id.scv.invalid",
    /// The common value refused this input.
    ClinVarVariationIdInvalid => "id.clinvar_variation.invalid",
    /// The common value refused this input.
    ClinVarAlleleIdInvalid => "id.clinvar_allele.invalid",
    /// The common value refused this input.
    CosmicIdInvalid => "id.cosmic.invalid",
    /// The common value refused this input.
    VrsIdInvalid => "id.vrs.invalid",
    /// A published variant identifier was invalid.
    VariantIdInvalid => "id.variant.unknown",
    /// The source notation did not match its declared form.
    NotationInvalid => "expression.value.invalid",
    /// A versioned sequence accession was invalid.
    AccessionInvalid => "accession.prefix.unknown",
    /// A canonical primary chromosome was invalid.
    ChromosomeInvalid => "coord.chromosome.invalid",
    /// A DNA base or sequence was invalid.
    SequenceInvalid => "sequence.base.invalid",
    /// Allele reference length differs from its span.
    AlleleReferenceLength => "allele.reference.length",
    /// An allele has neither reference nor alternate bases.
    AlleleEmpty => "allele.state.empty",
    /// Input is not a published variant identifier.
    VariantInputInvalid => "variant.input.invalid",
    /// A trial identifier failed its namespace syntax.
    TrialIdInvalid => "id.trial.invalid",
    /// An article identifier failed its namespace syntax.
    ArticleIdInvalid => "id.article.invalid",
    /// The checked NcbiGeneIdInvalid value was rejected.
    NcbiGeneIdInvalid => "id.ncbi_gene.invalid",
    /// The checked GeneSymbolInvalid value was rejected.
    GeneSymbolInvalid => "gene.symbol.invalid",
    /// The checked OmimIdInvalid value was rejected.
    OmimIdInvalid => "id.omim.invalid",
    /// The checked UniProtAccInvalid value was rejected.
    UniProtAccInvalid => "id.uniprot.invalid",
    /// The checked CytobandInvalid value was rejected.
    CytobandInvalid => "cytoband.invalid",
    /// A chromosome arm was not a nuclear chromosome followed by `p` or `q`.
    ChromosomeArmInvalid => "chromosome_arm.invalid",
    /// The checked EnsemblGeneIdInvalid value was rejected.
    EnsemblGeneIdInvalid => "id.ensembl_gene.invalid",
    /// The GeneStatusUnknown boundary rejected a value.
    GeneStatusUnknown => "gene.status.unknown",
    /// The LocusGroupUnknown boundary rejected a value.
    LocusGroupUnknown => "gene.locus_group.unknown",
    /// The MatchKindUnknown boundary rejected a value.
    MatchKindUnknown => "gene.match_kind.unknown",
    /// The SummarySourceUnknown boundary rejected a value.
    SummarySourceUnknown => "gene.summary_source.unknown",
    /// The HgncStatusUnknown boundary rejected a value.
    HgncStatusUnknown => "gene.hgnc_status.unknown",
    /// The LocusTypeUnknown boundary rejected a value.
    LocusTypeUnknown => "gene.locus_type.unknown",
    /// The BuildUnknown boundary rejected a value.
    BuildUnknown => "coord.build.unknown",
    /// The StrandUnknown boundary rejected a value.
    StrandUnknown => "coord.strand.unknown",
    /// The ContigInvalid boundary rejected a value.
    ContigInvalid => "coord.contig.invalid",
    /// An HGNC identifier was not canonical positive u32 text.
    HgncIdInvalid => "id.hgnc.invalid",
    /// A date had invalid precision or calendar components.
    DateInvalid => "date.invalid",
    /// A one-based position was zero.
    PositionZero => "coord.position.zero",
    /// A span ended before its start.
    SpanOrder => "coord.span.order",
    /// Text contained unsafe terminal or bidi controls.
    TextControl => "text.control",
    /// Text exceeded its constructor character cap.
    TextTooLong => "text.too_long",
    /// The document upload time did not match the registry format.
    TrialUploadTimeInvalid => "trial.upload_time.invalid",
    /// Text contained no non-whitespace characters.
    TextEmpty => "text.empty",
    /// A source name was not recognized.
    SourceUnknown => "source.unknown",
    /// A closed wire vocabulary rejected an unknown spelling.
    WireEnumUnknown => "wire_enum.unknown",
    /// A reason name was not recognized.
    ReasonUnknown => "reason.unknown",
    /// A problem code was not recognized.
    ProblemCodeUnknown => "problem_code.unknown",
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for Error {}
