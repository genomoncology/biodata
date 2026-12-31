//! Closed code vocabularies used by shared codings.
//!
//! Evidence definitions follow [AMP/ASCO/CAP](https://pubmed.ncbi.nlm.nih.gov/27993330/),
//! [CIViC](https://docs.civicdb.org/en/latest/model/evidence/level.html) and the
//! [OncoKB curation protocols](https://github.com/oncokb/oncokb-sop).
//! ClinGen defines the [dosage sensitivity scores](https://www.clinicalgenome.org/site/assets/files/6428/clingen_dosage_sensitivity_single_gene_evaluation_process_v2_word_version.pdf)
//! and the [risk allele categories](https://doi.org/10.1016/j.gim.2023.101036).
//! The [ClinGen/CGC/VICC recommendations](https://pmc.ncbi.nlm.nih.gov/articles/PMC9081216/)
//! define the somatic oncogenicity classifications.
//! [Richards et al. 2015](https://pubmed.ncbi.nlm.nih.gov/25741868/) defines the 28 evidence criteria.
use crate::{AlleleOrigin, ClassificationType, ReviewStatus};

macro_rules! codes {
    (frozen $name:ident, $doc:literal { $($(#[doc = $variant_doc:literal])+ $variant:ident => $code:literal),+ $(,)? }) => {
        codes!(@define [Hash] $name, $doc { $($(#[doc = $variant_doc])+ $variant => $code),+ });
        impl $name {
            /// Canonical wire spelling from the closed vocabulary.
            pub const fn as_str(self) -> &'static str { self.code() }
        }
        impl std::str::FromStr for $name {
            type Err = crate::Error;
            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::from_code(value).ok_or(crate::Error::WireEnumUnknown)
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.as_str()) }
        }
    };

    ($name:ident, $doc:literal { $($(#[doc = $variant_doc:literal])+ $variant:ident => $code:literal),+ $(,)? }) => {
        codes!(@define [] $name, $doc { $($(#[doc = $variant_doc])+ $variant => $code),+ });
    };
    (@define [$($extra:path),*] $name:ident, $doc:literal { $($(#[doc = $variant_doc:literal])+ $variant:ident => $code:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq $(, $extra)*)]
        #[doc = $doc]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum $name {
            $($(#[doc = $variant_doc])+
              #[cfg_attr(feature = "serde", serde(rename = $code))]
              $variant),+
        }

        #[cfg(feature = "schema")]
        impl schemars::JsonSchema for $name {
            fn schema_name() -> std::borrow::Cow<'static, str> {
                stringify!($name).into()
            }

            fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
                schemars::json_schema!({
                    "type": "string",
                    "description": $doc,
                    "enum": [$($code),+],
                    "x-enum-descriptions": [$(concat!($($variant_doc, "\n"),+).trim()),+],
                })
            }
        }

        impl $name {
            /// Published code text.
            pub const fn code(self) -> &'static str {
                match self { $(Self::$variant => $code),+ }
            }

            pub(super) fn from_code(code: &str) -> Option<Self> {
                [$(Self::$variant),+].into_iter().find(|value| value.code() == code)
            }
        }
    };
}

codes!(frozen AcmgAmp2015Code, "Variant classification code from the 2015 ACMG/AMP guidelines." {
    /// The evidence supports a disease-causing effect in the stated condition.
    Pathogenic => "pathogenic",
    /// The evidence favors a disease-causing effect but does not reach the pathogenic classification.
    LikelyPathogenic => "likely_pathogenic",
    /// Available evidence cannot establish a disease-causing or benign effect.
    UncertainSignificance => "uncertain_significance",
    /// The evidence favors a benign effect but does not reach the benign classification.
    LikelyBenign => "likely_benign",
    /// The evidence supports that the variant does not cause the stated condition.
    Benign => "benign",
});
codes!(frozen ClingenLowPenetrance2024Code, "Variant classification code from the 2024 ClinGen guidance on low penetrance and risk alleles." {
    /// A disease-causing variant that manifests in only a fraction of carriers.
    PathogenicLowPenetrance => "pathogenic_low_penetrance",
    /// A variant likely to cause disease, with disease manifesting in only a fraction of carriers.
    LikelyPathogenicLowPenetrance => "likely_pathogenic_low_penetrance",
    /// Association studies provide strong evidence that the allele increases disease risk.
    EstablishedRiskAllele => "established_risk_allele",
    /// Association studies support an increase in disease risk with intermediate confidence.
    LikelyRiskAllele => "likely_risk_allele",
    /// Some evidence links the allele to increased disease risk, with low confidence in the association.
    UncertainRiskAllele => "uncertain_risk_allele",
});
codes!(frozen AmpAscoCap2017TierCode, "Tier code from the 2017 AMP/ASCO/CAP guidelines." {
    /// Strong clinical significance for treatment, diagnosis or prognosis, supported by level A or B evidence.
    TierI => "tier_i",
    /// Potential clinical significance for treatment, diagnosis or prognosis, supported by level C or D evidence.
    TierIi => "tier_ii",
    /// The available evidence leaves the variant's clinical significance uncertain.
    TierIii => "tier_iii",
    /// The evidence supports a benign or likely benign classification.
    TierIv => "tier_iv",
});
codes!(frozen AmpAscoCap2017LevelCode, "Evidence level code from the 2017 AMP/ASCO/CAP guidelines." {
    /// Supported by an FDA approval or included in professional practice guidelines.
    LevelA => "level_a",
    /// Supported by adequately powered studies and agreement among experts.
    LevelB => "level_b",
    /// Supported by investigational use, approval in another tumor type, or several small studies with some consensus.
    LevelC => "level_c",
    /// Supported by preclinical research or a few case reports without expert consensus.
    LevelD => "level_d",
});
codes!(frozen ClingenCgcVicc2022Code, "Somatic variant classification code from the 2022 ClinGen/CGC/VICC guidelines." {
    /// The evidence meets the framework's threshold for a cancer-promoting effect.
    Oncogenic => "oncogenic",
    /// The evidence favors a cancer-promoting effect below the framework's oncogenic threshold.
    LikelyOncogenic => "likely_oncogenic",
    /// The framework's evidence does not establish a cancer-promoting or benign effect.
    UncertainSignificance => "uncertain_significance",
    /// The evidence favors a benign effect below the framework's benign threshold.
    LikelyBenign => "likely_benign",
    /// The evidence meets the framework's threshold for a benign somatic effect.
    Benign => "benign",
});
codes!(frozen CivicEvidenceLevelCode, "Evidence level code used by CIViC." {
    /// A clinically validated association, such as one supporting regulatory approval or a practice guideline.
    A => "a",
    /// An association supported by a clinical study more informative than a series of individual cases.
    B => "b",
    /// An association documented in one or more individual patient case reports.
    C => "c",
    /// A direct association observed in preclinical work, such as an experiment in a model system.
    D => "d",
    /// An association inferred indirectly from results that did not directly test the claim.
    E => "e",
});
codes!(frozen OncokbLevelCode, "Evidence level code used by OncoKB." {
    /// The FDA recognizes the biomarker as predicting response to an approved therapy for this indication.
    Level1 => "level_1",
    /// Professional guidelines recommend the biomarker to predict response to an FDA-approved therapy for this indication.
    Level2 => "level_2",
    /// Compelling clinical data support the biomarker as a predictor of drug response in this indication.
    Level3a => "level_3a",
    /// The biomarker predicts response to an approved or investigational drug in a different indication.
    Level3b => "level_3b",
    /// Compelling biological data support the biomarker as a predictor of drug response.
    Level4 => "level_4",
    /// A standard-of-care biomarker predicts resistance to an FDA-approved therapy for this indication.
    LevelR1 => "level_r1",
    /// Compelling clinical evidence supports an investigational biomarker for drug resistance.
    LevelR2 => "level_r2",
    /// The FDA or professional guidelines recognize this biomarker as required to diagnose the disease.
    LevelDx1 => "level_dx1",
    /// The FDA or professional guidelines recognize this biomarker as supporting the diagnosis.
    LevelDx2 => "level_dx2",
    /// Clinical evidence suggests that the biomarker may help diagnose the disease.
    LevelDx3 => "level_dx3",
    /// The FDA or professional guidelines recognize a prognostic association supported by adequately powered studies.
    LevelPx1 => "level_px1",
    /// The FDA or professional guidelines recognize a prognostic association supported by one or more small studies.
    LevelPx2 => "level_px2",
    /// Adequately powered clinical studies support the biomarker's prognostic association.
    LevelPx3 => "level_px3",
});
codes!(frozen OncokbOncogenicityCode, "Oncogenicity code used by OncoKB." {
    /// OncoKB classifies the alteration as having a cancer-promoting effect.
    Oncogenic => "oncogenic",
    /// OncoKB considers a cancer-promoting effect likely given the available evidence.
    LikelyOncogenic => "likely_oncogenic",
    /// OncoKB considers the alteration likely to lack an oncogenic effect.
    LikelyNeutral => "likely_neutral",
    /// Available evidence does not establish an oncogenic or neutral effect.
    Inconclusive => "inconclusive",
    /// OncoKB records an association with resistance to therapy.
    Resistance => "resistance",
    /// OncoKB has not assigned an oncogenic effect.
    Unknown => "unknown",
});
/// A known ClinVar classification type code, including unclassified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClinvarClassificationCode(Classified);

// One byte, so every `FrameworkCode` stays small; the spellings are `ClassificationType`'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Classified {
    Germline,
    Somatic,
    Oncogenicity,
    Unclassified,
}

impl ClinvarClassificationCode {
    /// Germline disease classification.
    pub const GERMLINE: Self = Self(Classified::Germline);
    /// Somatic clinical impact classification.
    pub const SOMATIC_CLINICAL_IMPACT: Self = Self(Classified::Somatic);
    /// Oncogenicity classification.
    pub const ONCOGENICITY: Self = Self(Classified::Oncogenicity);
    /// Publisher states that no classification was supplied.
    pub const UNCLASSIFIED: Self = Self(Classified::Unclassified);

    /// Published code text, the same spelling `ClassificationType` uses.
    pub const fn code(self) -> &'static str {
        match self.0 {
            Classified::Germline => "germline",
            Classified::Somatic => "somatic_clinical_impact",
            Classified::Oncogenicity => "oncogenicity",
            Classified::Unclassified => "unclassified",
        }
    }

    pub(super) fn from_code(code: &str) -> Option<Self> {
        [
            Self::GERMLINE,
            Self::SOMATIC_CLINICAL_IMPACT,
            Self::ONCOGENICITY,
            Self::UNCLASSIFIED,
        ]
        .into_iter()
        .find(|value| value.code() == code)
    }

    /// Existing ClinVar classification type.
    pub fn classification_type(self) -> ClassificationType {
        match self.0 {
            Classified::Germline => ClassificationType::Germline,
            Classified::Somatic => ClassificationType::Somatic,
            Classified::Oncogenicity => ClassificationType::Oncogenicity,
            Classified::Unclassified => ClassificationType::NoClassification,
        }
    }
}
codes!(HpoInheritanceCode, "Mode of inheritance identified by a Human Phenotype Ontology accession." {
    /// Autosomal dominant inheritance.
    AutosomalDominant => "HP:0000006",
    /// Autosomal recessive inheritance.
    AutosomalRecessive => "HP:0000007",
    /// X-linked inheritance.
    XLinked => "HP:0001417",
    /// Mitochondrial inheritance.
    Mitochondrial => "HP:0001427",
    /// Semidominant inheritance.
    Semidominant => "HP:0032113",
    /// Mode of inheritance root term, used when inheritance is unknown or undetermined.
    Unknown => "HP:0000005",
    /// X-linked recessive inheritance.
    XLinkedRecessive => "HP:0001419",
    /// X-linked dominant inheritance.
    XLinkedDominant => "HP:0001423",
    /// Autosomal dominant inheritance with paternal imprinting.
    PaternalImprinting => "HP:0012274",
    /// Y-linked inheritance.
    YLinked => "HP:0001450",
    /// Digenic inheritance.
    Digenic => "HP:0010984",
});
codes!(ClingenGeneValidity2017Code, "Gene-disease validity classification code used by ClinGen." {
    /// Strong evidence for the gene-disease relationship has been replicated over time.
    Definitive => "definitive",
    /// Substantial genetic and supporting evidence connects the gene and disease.
    Strong => "strong",
    /// Several lines of evidence support the relationship without reaching the strong category.
    Moderate => "moderate",
    /// Some evidence supports the relationship, but the evidence base is small.
    Limited => "limited",
    /// Contradictory evidence calls the reported gene-disease relationship into question.
    Disputed => "disputed",
    /// Contradictory evidence outweighs support for the reported gene-disease relationship.
    Refuted => "refuted",
    /// ClinGen has found no convincing reported evidence connecting the gene and disease.
    NoKnownDiseaseRelationship => "no_known_disease_relationship",
});
codes!(GenccClassificationCode, "Gene-disease clinical validity classification code used by GenCC." {
    /// The role of the gene in the disease has been repeatedly demonstrated and has not been contradicted.
    Definitive => "GENCC:100001",
    /// Substantial genetic and experimental evidence supports the gene-disease relationship.
    Strong => "GENCC:100002",
    /// Moderate evidence supports the gene-disease relationship without reaching the strong category.
    Moderate => "GENCC:100003",
    /// Limited evidence links the gene and disease, with a small evidence base.
    Limited => "GENCC:100004",
    /// Contradictory evidence calls the reported gene-disease relationship into question.
    DisputedEvidence => "GENCC:100005",
    /// Contradictory evidence refutes the reported gene-disease relationship.
    RefutedEvidence => "GENCC:100006",
    /// The submitter evaluated the gene and found no convincing evidence linking it to the disease.
    NoKnownDiseaseRelationship => "GENCC:100008",
    /// The submitter supports the gene-disease relationship without grading it on a formal validity scale.
    Supportive => "GENCC:100009",
});
codes!(ClingenDosageScoreCode, "Dosage sensitivity score code used by ClinGen." {
    /// No published evidence supports a phenotype caused by losing or gaining a copy, as scored.
    Zero => "0",
    /// Little evidence supports the effect of the copy loss or gain being scored.
    One => "1",
    /// Emerging evidence supports the effect of the copy loss or gain being scored.
    Two => "2",
    /// Sufficient evidence supports the effect of the copy loss or gain being scored.
    Three => "3",
    /// The gene is associated with an autosomal recessive phenotype.
    Thirty => "30",
    /// Evidence argues against a phenotype caused by the copy loss or gain being scored.
    Forty => "40",
    /// ClinGen has not yet evaluated the gene or region for the copy loss or gain being scored.
    NotYetEvaluated => "not_yet_evaluated",
});

impl ClingenDosageScoreCode {
    /// Parse a score cell from ClinGen's FTP gene or region dosage TSV.
    pub fn from_tsv_score(score: &str) -> Result<Self, super::CodingError> {
        match score {
            "0" => Ok(Self::Zero),
            "1" => Ok(Self::One),
            "2" => Ok(Self::Two),
            "3" => Ok(Self::Three),
            "30" => Ok(Self::Thirty),
            "40" => Ok(Self::Forty),
            "Not yet evaluated" => Ok(Self::NotYetEvaluated),
            _ => Err(super::CodingError),
        }
    }

    /// Parse a direction-specific dosage phrase from ClinGen's website summary CSV.
    pub fn from_summary_label(label: &str) -> Result<Self, super::CodingError> {
        match label {
            "No Evidence for Haploinsufficiency" | "No Evidence for Triplosensitivity" => {
                Ok(Self::Zero)
            }
            "Little Evidence for Haploinsufficiency" | "Little Evidence for Triplosensitivity" => {
                Ok(Self::One)
            }
            "Emerging Evidence for Haploinsufficiency"
            | "Emerging Evidence for Triplosensitivity" => Ok(Self::Two),
            "Sufficient Evidence for Haploinsufficiency"
            | "Sufficient Evidence for Triplosensitivity" => Ok(Self::Three),
            "Gene Associated with Autosomal Recessive Phenotype" => Ok(Self::Thirty),
            "Dosage Sensitivity Unlikely for Haploinsufficiency"
            | "Dosage Sensitivity Unlikely for Triplosensitivity" => Ok(Self::Forty),
            "Not yet evaluated" => Ok(Self::NotYetEvaluated),
            _ => Err(super::CodingError),
        }
    }
}

pub(super) fn review_code(value: ReviewStatus) -> &'static str {
    value.code()
}

pub(super) fn review_from_code(code: &str) -> Option<ReviewStatus> {
    ReviewStatus::ALL
        .into_iter()
        .find(|value| value.code() == code)
}

pub(super) fn origin_code(value: AlleleOrigin) -> &'static str {
    value.code()
}

pub(super) fn origin_from_code(code: &str) -> Option<AlleleOrigin> {
    AlleleOrigin::ALL
        .into_iter()
        .find(|value| value.code() == code)
}

impl TryFrom<ClassificationType> for ClinvarClassificationCode {
    type Error = super::CodingError;

    fn try_from(value: ClassificationType) -> Result<Self, Self::Error> {
        match value {
            ClassificationType::Germline => Ok(Self::GERMLINE),
            ClassificationType::Somatic => Ok(Self::SOMATIC_CLINICAL_IMPACT),
            ClassificationType::Oncogenicity => Ok(Self::ONCOGENICITY),
            ClassificationType::NoClassification => Ok(Self::UNCLASSIFIED),
            ClassificationType::Unknown(_) => Err(super::CodingError),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ClinvarClassificationCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}
#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ClinvarClassificationCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_code(&<String as serde::Deserialize>::deserialize(deserializer)?)
            .ok_or_else(|| serde::de::Error::custom(super::CodingError))
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for ClinvarClassificationCode {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ClinvarClassificationCode".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type":"string","enum":["germline","somatic_clinical_impact","oncogenicity","unclassified"]})
    }
}

macro_rules! uniprot_feature_types {
    ($name:ident, $doc:literal { $($(#[doc = $variant_doc:literal])+ $variant:ident => ($code:literal, $xml:literal, $json:literal)),+ $(,)? }) => {
        codes!($name, $doc { $($(#[doc = $variant_doc])+ $variant => $code),+ });
        impl $name {
            /// Map an exact `uniprot.xsd` `featureType/@type` XML label to its checked code.
            pub fn from_xml_label(label: &str) -> Option<Self> {
                match label { $($xml => Some(Self::$variant),)+ _ => None }
            }
            /// Map an exact UniProt REST JSON feature `type` label to its checked code.
            pub fn from_json_label(label: &str) -> Option<Self> {
                match label { $($json => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

uniprot_feature_types!(UniprotFeatureTypeCode, "Feature type code from UniProtKB's uniprot.xsd vocabulary." {
    /// Amino acid residue directly involved in catalysis.
    ActiveSite => ("active_site", "active site", "Active site"),
    /// Binding site for any chemical group, such as a ligand or metal ion.
    BindingSite => ("binding_site", "binding site", "Binding site"),
    /// Extent of a polypeptide chain in the mature protein.
    Chain => ("chain", "chain", "Chain"),
    /// Region predicted or shown to form a coiled-coil structure.
    CoiledCoilRegion => ("coiled_coil_region", "coiled-coil region", "Coiled coil"),
    /// Region enriched in a particular amino acid or group of amino acids.
    CompositionallyBiasedRegion => ("compositionally_biased_region", "compositionally biased region", "Compositional bias"),
    /// Covalent linkage between amino acid residues within or between chains.
    CrossLink => ("cross_link", "cross-link", "Cross-link"),
    /// Cysteine residues participating in an intrachain or interchain disulfide bond.
    DisulfideBond => ("disulfide_bond", "disulfide bond", "Disulfide bond"),
    /// Position and type of a DNA-binding domain or region.
    DnaBindingRegion => ("dna_binding_region", "DNA-binding region", "DNA binding"),
    /// Position and type of a structural or functional protein domain.
    Domain => ("domain", "domain", "Domain"),
    /// Residue carrying a covalently attached carbohydrate group.
    GlycosylationSite => ("glycosylation_site", "glycosylation site", "Glycosylation"),
    /// Helical secondary structure region, such as an alpha, 3(10) or pi helix.
    Helix => ("helix", "helix", "Helix"),
    /// Cleavage of the N-terminal initiator methionine residue.
    InitiatorMethionine => ("initiator_methionine", "initiator methionine", "Initiator methionine"),
    /// Region located in a membrane without crossing it completely.
    IntramembraneRegion => ("intramembrane_region", "intramembrane region", "Intramembrane"),
    /// Residue carrying a covalently attached lipid group.
    LipidMoietyBindingRegion => ("lipid_moiety_binding_region", "lipid moiety-binding region", "Lipidation"),
    /// Post-translationally modified amino acid residue other than glycosylation, lipidation or cross-linking.
    ModifiedResidue => ("modified_residue", "modified residue", "Modified residue"),
    /// Site experimentally mutated to test its effect on biological properties.
    MutagenesisSite => ("mutagenesis_site", "mutagenesis site", "Mutagenesis"),
    /// Discontinuity where two adjacent residues in the sequence are not actually contiguous.
    NonConsecutiveResidues => ("non_consecutive_residues", "non-consecutive residues", "Non-adjacent residues"),
    /// Occurrence of a non-standard amino acid such as selenocysteine or pyrrolysine.
    NonStandardAminoAcid => ("non_standard_amino_acid", "non-standard amino acid", "Non-standard residue"),
    /// Sequence end that is incomplete rather than the true N- or C-terminus.
    NonTerminalResidue => ("non_terminal_residue", "non-terminal residue", "Non-terminal residue"),
    /// Extent of an active peptide released from a precursor protein.
    Peptide => ("peptide", "peptide", "Peptide"),
    /// Part of a protein cleaved during maturation or activation.
    Propeptide => ("propeptide", "propeptide", "Propeptide"),
    /// Region of biological interest that does not fit a more specific feature type.
    RegionOfInterest => ("region_of_interest", "region of interest", "Region"),
    /// Repeated sequence motif or repeated domain.
    Repeat => ("repeat", "repeat", "Repeat"),
    /// Sequence difference reported between independent sources for the same protein.
    SequenceConflict => ("sequence_conflict", "sequence conflict", "Sequence conflict"),
    /// Natural sequence variation in the protein.
    SequenceVariant => ("sequence_variant", "sequence variant", "Natural variant"),
    /// Short conserved sequence motif of biological interest.
    ShortSequenceMotif => ("short_sequence_motif", "short sequence motif", "Motif"),
    /// N-terminal sequence targeting the protein for secretion or translocation.
    SignalPeptide => ("signal_peptide", "signal peptide", "Signal"),
    /// Interesting single residue or short site not covered by a more specific feature type.
    Site => ("site", "site", "Site"),
    /// Sequence difference produced by alternative splicing, promoter usage or initiation.
    SpliceVariant => ("splice_variant", "splice variant", "Alternative sequence"),
    /// Beta strand secondary structure region.
    Strand => ("strand", "strand", "Beta strand"),
    /// Non-membrane region of a membrane-spanning protein, such as cytoplasmic or extracellular.
    TopologicalDomain => ("topological_domain", "topological domain", "Topological domain"),
    /// Sequence targeting the protein to an organelle such as a mitochondrion or plastid.
    TransitPeptide => ("transit_peptide", "transit peptide", "Transit peptide"),
    /// Extent of a membrane-spanning region.
    TransmembraneRegion => ("transmembrane_region", "transmembrane region", "Transmembrane"),
    /// Hydrogen-bonded turn secondary structure region.
    Turn => ("turn", "turn", "Turn"),
    /// Region where the reported amino acid sequence is uncertain.
    UnsureResidue => ("unsure_residue", "unsure residue", "Sequence uncertainty"),
    /// Position and type of a zinc finger region.
    ZincFingerRegion => ("zinc_finger_region", "zinc finger region", "Zinc finger"),
});

codes!(ClinvarClassificationTermCode, "ClinVar-specific variant classification code outside the four guideline vocabularies." {
    /// Variant of uncertain significance near the upper end of the uncertain range in ClinVar's three-tier VUS scale.
    VusHigh => "vus_high",
    /// Variant of uncertain significance in the middle of ClinVar's three-tier VUS scale.
    VusMid => "vus_mid",
    /// Variant of uncertain significance near the lower end of the uncertain range in ClinVar's three-tier VUS scale.
    VusLow => "vus_low",
    /// Variant affects a non-disease phenotype or biological function.
    Affects => "affects",
    /// Variant is associated with a condition or trait, typically from a genome-wide association study.
    Association => "association",
    /// Variant confers increased sensitivity to a drug or agent.
    ConfersSensitivity => "confers_sensitivity",
    /// Variant affects a patient's response to a drug.
    DrugResponse => "drug_response",
    /// Variant is associated with reduced risk of a condition.
    Protective => "protective",
    /// Submitter assigned a classification not covered by ClinVar's named terms.
    Other => "other",
    /// Submitter did not provide a classification for the variant.
    NotProvided => "not_provided",
    /// Legacy ClinVar term for a variant reported as a risk factor for a condition.
    RiskFactor => "risk_factor",
    /// Legacy ClinVar term reporting that no association was found between the variant and the condition.
    AssociationNotFound => "association_not_found",
    /// Legacy ClinVar term reporting conflicting data among submitters.
    ConflictingDataFromSubmitters => "conflicting_data_from_submitters",
    /// Legacy ClinVar term stating that the variant has no known pathogenicity.
    NoKnownPathogenicity => "no_known_pathogenicity",
    /// Aggregate ClinVar classification when contributing germline submissions conflict on pathogenicity.
    ConflictingClassificationsOfPathogenicity => "conflicting_classifications_of_pathogenicity",
    /// Aggregate ClinVar classification when contributing somatic submissions conflict on oncogenicity.
    ConflictingClassificationsOfOncogenicity => "conflicting_classifications_of_oncogenicity",
    /// Aggregate ClinVar classification when only flagged submissions exist for the variant.
    NoClassificationsFromUnflaggedRecords => "no_classifications_from_unflagged_records",
    /// Aggregate ClinVar classification when the variant is classified only as part of a haplotype or genotype.
    NoClassificationForTheSingleVariant => "no_classification_for_the_single_variant",
    /// ClinVar description on a NoClassification record that carries supporting evidence without a classification.
    EvidenceOnly => "evidence_only",
});

impl ClinvarClassificationTermCode {
    /// Map a ClinVar classification label to its checked code, ignoring ASCII capitals.
    ///
    /// Returns `None` for guideline terms, compound aggregate labels, and unlisted labels.
    pub fn from_source_label(label: &str) -> Option<Self> {
        let labels = [
            ("VUS-high", Self::VusHigh),
            ("VUS-mid", Self::VusMid),
            ("VUS-low", Self::VusLow),
            ("affects", Self::Affects),
            ("association", Self::Association),
            ("confers sensitivity", Self::ConfersSensitivity),
            ("drug response", Self::DrugResponse),
            ("protective", Self::Protective),
            ("other", Self::Other),
            ("not provided", Self::NotProvided),
            ("risk factor", Self::RiskFactor),
            ("association not found", Self::AssociationNotFound),
            (
                "conflicting data from submitters",
                Self::ConflictingDataFromSubmitters,
            ),
            ("no known pathogenicity", Self::NoKnownPathogenicity),
            (
                "Conflicting classifications of pathogenicity",
                Self::ConflictingClassificationsOfPathogenicity,
            ),
            (
                "Conflicting classifications of oncogenicity",
                Self::ConflictingClassificationsOfOncogenicity,
            ),
            (
                "no classifications from unflagged records",
                Self::NoClassificationsFromUnflaggedRecords,
            ),
            (
                "no classification for the single variant",
                Self::NoClassificationForTheSingleVariant,
            ),
            ("evidence_only", Self::EvidenceOnly),
        ];
        labels
            .into_iter()
            .find(|(source, _)| source.eq_ignore_ascii_case(label))
            .map(|(_, code)| code)
    }
}

codes!(CivicVariantOriginCode, "Variant origin code used by CIViC." {
    /// Variant found only in somatic or tumor cells and not inherited through the germline.
    Somatic => "somatic",
    /// Inherited germline variant thought to occur in less than 1% of the relevant population.
    RareGermline => "rare_germline",
    /// Inherited germline variant thought to occur in at least 1% of the relevant population.
    CommonGermline => "common_germline",
    /// Variant origin is uncertain from the available evidence.
    Unknown => "unknown",
    /// Complex molecular profile whose member variants have heterogeneous origins.
    Combined => "combined",
    /// Evidence item or assertion covers a patient population with both somatic and germline variants.
    Mixed => "mixed",
    /// Variant origin does not apply to this variant type, such as an expression variant.
    NotApplicable => "not_applicable",
});

impl CivicVariantOriginCode {
    /// Map a CIViC GraphQL enum spelling or nightly TSV display spelling to its checked code.
    pub fn from_source_label(label: &str) -> Option<Self> {
        match label {
            "SOMATIC" | "Somatic" => Some(Self::Somatic),
            "RARE_GERMLINE" | "Rare Germline" => Some(Self::RareGermline),
            "COMMON_GERMLINE" | "Common Germline" => Some(Self::CommonGermline),
            "UNKNOWN" | "Unknown" => Some(Self::Unknown),
            "COMBINED" | "Combined" => Some(Self::Combined),
            "MIXED" | "Mixed" => Some(Self::Mixed),
            "NA" | "N/A" => Some(Self::NotApplicable),
            _ => None,
        }
    }
}

codes!(AcmgAmp2015CriterionCode, "Evidence criterion code from the 2015 ACMG/AMP guidelines." {
    /// A variant expected to abolish the gene product, in a gene where loss of function is a known cause of the disease.
    Pvs1 => "PVS1",
    /// The same amino acid change as an established pathogenic variant, made by a different nucleotide change.
    Ps1 => "PS1",
    /// Arose de novo in a patient with the disease and no family history, with both parents confirmed.
    Ps2 => "PS2",
    /// Well-established functional studies show a damaging effect.
    Ps3 => "PS3",
    /// Significantly more common in affected people than in controls.
    Ps4 => "PS4",
    /// Lies in a mutational hot spot or a critical functional domain without benign variation.
    Pm1 => "PM1",
    /// Absent from population controls, or extremely rare for a recessive condition.
    Pm2 => "PM2",
    /// Found in trans with a pathogenic variant, for a recessive condition.
    Pm3 => "PM3",
    /// Changes the protein's length through an in-frame change outside a repeat or the loss of the stop codon.
    Pm4 => "PM4",
    /// A new missense change at a residue where a different missense change is pathogenic.
    Pm5 => "PM5",
    /// Assumed to have arisen de novo, without confirmation of both parents.
    Pm6 => "PM6",
    /// Segregates with the disease in several affected family members.
    Pp1 => "PP1",
    /// A missense variant in a gene where benign missense variants are rare and missense variants commonly cause disease.
    Pp2 => "PP2",
    /// Several lines of computational evidence support a damaging effect.
    Pp3 => "PP3",
    /// The patient's phenotype or family history is highly specific for a disease with a single genetic cause.
    Pp4 => "PP4",
    /// A reputable source reports the variant as pathogenic without evidence that can be evaluated independently.
    Pp5 => "PP5",
    /// Allele frequency in population databases is above 5%.
    Ba1 => "BA1",
    /// Allele frequency is greater than expected for the disorder.
    Bs1 => "BS1",
    /// Observed in a healthy adult although the disorder should be fully penetrant at an early age.
    Bs2 => "BS2",
    /// Well-established functional studies show no damaging effect.
    Bs3 => "BS3",
    /// Doesn't segregate with the disease in affected family members.
    Bs4 => "BS4",
    /// A missense variant in a gene where mainly truncating variants cause disease.
    Bp1 => "BP1",
    /// Found in trans with a pathogenic variant for a fully penetrant dominant condition, or in cis with one for any condition.
    Bp2 => "BP2",
    /// An in-frame insertion or deletion in a repeat without a known function.
    Bp3 => "BP3",
    /// Several lines of computational evidence suggest no effect.
    Bp4 => "BP4",
    /// Found in a case whose disease has another molecular cause.
    Bp5 => "BP5",
    /// A reputable source reports the variant as benign without evidence that can be evaluated independently.
    Bp6 => "BP6",
    /// A synonymous variant with no predicted effect on splicing, at a position that isn't highly conserved.
    Bp7 => "BP7",
});

impl AcmgAmp2015CriterionCode {
    /// Whether the criterion counts toward a pathogenic classification; the others count toward a benign one.
    pub(crate) fn is_pathogenic(self) -> bool {
        self.code().starts_with('P')
    }
}
