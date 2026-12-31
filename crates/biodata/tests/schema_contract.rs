//! Public parser boundaries agree with the shared value schemas.
#![cfg(feature = "schema")]
use proptest::{
    prelude::*,
    test_runner::{Config, TestRunner},
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

#[expect(
    clippy::expect_used,
    reason = "schema construction and generated contract failures fail the test"
)]
fn string_contract<T: DeserializeOwned + JsonSchema>(seeds: &[&str]) {
    let validator = jsonschema::validator_for(&schemars::schema_for!(T).to_value())
        .expect("the public schema compiles");
    let values: Vec<String> = seeds.iter().map(|value| (*value).to_owned()).collect();
    let strategy = prop_oneof![
        "[A-Za-z0-9:._/@ +?()=-]{0,80}",
        prop::sample::select(values)
    ];
    let mut runner = TestRunner::new(Config {
        cases: 96,
        ..Config::default()
    });
    runner
        .run(&strategy, |input| {
            let wire = Value::String(input);
            let parsed = serde_json::from_value::<T>(wire.clone()).is_ok();
            prop_assert_eq!(
                parsed,
                validator.is_valid(&wire),
                "public parser and schema disagree for {}",
                wire
            );
            Ok(())
        })
        .expect("the public string parser follows its schema");
}

macro_rules! strings {
    ($($test:ident: $ty:ty => [$($sample:literal),+];)+) => {$(
        #[test]
        fn $test() { string_contract::<$ty>(&[$($sample),+]); }
    )+};
}
strings! {
    accession: biodata::Accession => ["NM_000001.1", "ENST00000000001.1", "LRG_0001t01"];
    accession_base: biodata::AccessionBase => ["NM_000001", "ENSG00000000001", "LRG_0001t01"];
    base: biodata::Base => ["A", "N", "U", "a"];
    sequence: biodata::Sequence => ["", "ACGTN", "ACGU"];
    chromosome: biodata::Chromosome => ["1", "X", "MT", "01", "26"];
    chromosome_arm: biodata::ChromosomeArm => ["1p", "5q", "22q", "Xp", "Yq", "7q34", "chr7q", "MTp", "?q", "7"];
    cytoband: biodata::Cytoband => ["7q34", "9p21.3", "Xp21.2", "Yq11.221", "4q21.05", "7q", "chr7q34", "7q04", "7q34."];
    build: biodata::Build => ["GRCh37", "GRCh38", "grch38"];
    strand: biodata::Strand => ["+", "-", "1"];
    contig: biodata::Contig => ["chr1", "source_scaffold", "source scaffold"];
    hgvs_text: biodata::HgvsText => ["NM_000001.1:c.1A>T", "NP_000001.1:p.?", "NM_000001.1:c.foo", "NP_000001.1:c.1A>T"];
    curie: biodata::Curie => ["TEST:1", "TEST:a:b", "TEST:/a"];
    direction: biodata::Direction => ["supports", "disputes", "neutral"];
    predicate: biodata::Predicate => ["is_causal_for", "predicts_sensitivity_to"];
    rs: biodata::RsId => ["rs1", "rs18446744073709551615", "rs18446744073709551616"];
    pa: biodata::PaId => ["PA1", "PA18446744073709551615", "PA18446744073709551616"];
    ca: biodata::CaId => ["CA000001", "CA18446744073709551615", "CA18446744073709551616"];
    hgnc: biodata::HgncId => ["HGNC:1", "HGNC:4294967295", "HGNC:4294967296"];
    ncbi_gene: biodata::NcbiGeneId => ["1", "4294967295", "4294967296"];
    pmid: biodata::Pmid => ["1", "4294967295", "4294967296"];
    omim: biodata::OmimId => ["100000", "699999", "099999", "700000", "999999"];
    variation: biodata::ClinVarVariationId => ["clinvar:1", "clinvar:4294967295", "clinvar:4294967296"];
    allele_id: biodata::ClinVarAlleleId => ["1", "4294967295", "4294967296", "clinvar-allele:1"];
    vcv: biodata::VcvId => ["VCV000000001", "VCV999999999.4294967295", "VCV000000001.4294967296", "VCV000000000", "VCV1000000000"];
    rcv: biodata::RcvId => ["RCV000000001", "RCV999999999.4294967295", "RCV000000001.4294967296"];
    scv: biodata::ScvId => ["SCV000000001", "SCV999999999.4294967295", "SCV000000001.4294967296"];
    cosmic: biodata::CosmicId => ["COSV1", "COSM18446744073709551615", "COSN18446744073709551616"];
    variant_id: biodata::VariantId => ["rs1", "CA000001", "PA1", "VCV000000001.1", "clinvar:1", "COSV1", "ga4gh:VA.abcdefghijklmnopqrstuvwxyzABCDEF", "VCV000000001.4294967296", "clinvar:4294967296"];
    uniprot_feature_type: biodata::UniprotFeatureTypeCode => ["active_site", "dna_binding_region", "non_consecutive_residues", "signal_peptide", "unsure_residue", "synthetic_feature"];
    protein_isoform_status: biodata::ProteinIsoformStatus => ["Displayed", "Described", "External", "Not described", "Inferred"];
    uniprot_isoform: biodata::UniProtIsoform => ["P12345", "P12345-2", "P12345-0"];
    amino_acids: biodata::AminoAcids => ["ACDUOX", "B", "Z", "J", ""];
    acmg: biodata::AcmgAmp2015Code => ["pathogenic", "likely_pathogenic", "benign"];
    amp_tier: biodata::AmpAscoCap2017TierCode => ["tier_i", "tier_iv"];
    amp_level: biodata::AmpAscoCap2017LevelCode => ["level_a", "level_d"];
    civic_level: biodata::CivicEvidenceLevelCode => ["a", "e", "A"];
    civic_variant_origin: biodata::CivicVariantOriginCode => ["somatic", "rare_germline", "common_germline", "unknown", "combined", "mixed", "not_applicable", "germline", "de_novo"];
    acmg_criterion: biodata::AcmgAmp2015CriterionCode => ["PVS1", "PM3", "BA1", "BP7", "PM7", "pm3", "PM3_Strong"];
    clingen: biodata::ClingenCgcVicc2022Code => ["oncogenic", "benign"];
    clingen_dosage_score: biodata::ClingenDosageScoreCode => ["0", "1", "2", "3", "30", "40", "not_yet_evaluated", "-1", "5"];
    clingen_sop: biodata::ClinGenSop => ["SOP1", "SOP10", "SOP", "SOP0", "SOP01", "sop10", "10"];
    gencc_classification: biodata::GenccClassificationCode => ["GENCC:100001", "GENCC:100005", "GENCC:100007", "GENCC:100009"];
    hpo_inheritance: biodata::HpoInheritanceCode => ["HP:0000005", "HP:0000006", "HP:0001419", "HP:0001423", "HP:0012274", "HP:0001450", "HP:0010984", "HP:0000000"];
    low_penetrance: biodata::ClingenLowPenetrance2024Code => ["pathogenic_low_penetrance", "uncertain_risk_allele"];
    oncokb_level: biodata::OncokbLevelCode => ["level_1", "level_3a", "level_r1"];
    oncokb_oncogenicity: biodata::OncokbOncogenicityCode => ["oncogenic", "resistance", "unknown"];
    review_status: biodata::ReviewStatus => ["practice_guideline", "no_classification_provided", "no_classification_for_the_individual_variant", "no_classification_for_the_single_variant", "practice guideline"];
    allele_origin: biodata::AlleleOrigin => ["germline", "de_novo", "tested_inconclusive", "experimentally_generated", "tested-inconclusive", "de novo"];
    clinvar_impact_assertion_type: biodata::ClinvarImpactAssertionType => ["therapeutic", "diagnostic", "prognostic", "predictive"];
    clinvar_impact_significance: biodata::ClinvarImpactSignificance => ["sensitivity_response", "resistance", "reduced_sensitivity", "supports_diagnosis", "excludes_diagnosis", "better_outcome", "poor_outcome", "partial sensitivity"];
    clinvar_classification_term: biodata::ClinvarClassificationTermCode => ["vus_high", "drug_response", "conflicting_classifications_of_oncogenicity", "no_classification_for_the_single_variant", "evidence_only", "pathogenic", "synthetic_term"];
    mane_status: biodata::ManeStatus => ["select", "plus_clinical"];
    no_count_reason: biodata::NoCountReason => ["kind_not_in_data_set", "not_covered", "not_in_data_set", "seen", "zero"];
}

#[expect(
    clippy::expect_used,
    reason = "schema construction and generated contract failures fail the test"
)]
fn record_contract<T: DeserializeOwned + JsonSchema>(seed: Value) {
    let validator = jsonschema::validator_for(&schemars::schema_for!(T).to_value())
        .expect("the public schema compiles");
    assert!(
        validator.is_valid(&seed),
        "the contract seed follows the schema"
    );
    assert!(
        serde_json::from_value::<T>(seed.clone()).is_ok(),
        "the public parser accepts the contract seed"
    );
    let keys: Vec<String> = seed
        .as_object()
        .expect("a record seed is an object")
        .keys()
        .cloned()
        .collect();
    let mut runner = TestRunner::new(Config {
        cases: 48,
        ..Config::default()
    });
    runner
        .run(&(prop::sample::select(keys), 0u8..4), |(key, mutation)| {
            let mut wire = seed.clone();
            let fields = wire
                .as_object_mut()
                .expect("the contract seed is an object");
            match mutation {
                0 => {
                    fields.remove(&key);
                }
                1 => {
                    fields.insert(key, Value::Null);
                }
                2 => {
                    fields.insert(key, json!({"unexpected":true}));
                }
                _ => {
                    fields.insert("extra_property".into(), Value::Bool(true));
                }
            }
            prop_assert_eq!(
                serde_json::from_value::<T>(wire.clone()).is_ok(),
                validator.is_valid(&wire),
                "public record parser and schema disagree for {}",
                wire
            );
            Ok(())
        })
        .expect("the public record parser follows its schema");
}

macro_rules! record {
    ($test:ident, $ty:ty, $seed:expr) => {
        #[test]
        fn $test() {
            record_contract::<$ty>($seed);
        }
    };
}
record!(span, biodata::Span0, json!({"start":0,"end":1}));
record!(bound, biodata::Bound, json!({"min":0,"max":1}));
record!(
    uncertain_span,
    biodata::UncertainSpan0,
    json!({"start":{"min":0},"end":{"max":1}})
);
record!(
    sequence_location,
    biodata::SequenceLocation,
    json!({"sequence":"NM_000001.1","span":{"start":0,"end":1}})
);
record!(
    allele,
    biodata::Allele,
    json!({"location":{"sequence":"NM_000001.1","span":{"start":0,"end":1}},"reference":"A","alternate":"T"})
);
record!(
    interval,
    biodata::GenomicInterval,
    json!({"build":"GRCh38","chromosome":"1","span":{"start":0,"end":1}})
);
record!(
    gene_ref,
    biodata::SourceGeneRef,
    json!({"label":"source label","ensembl_gene_id":"ENSG00000000001.1"})
);
record!(
    concept,
    biodata::SourceConcept,
    json!({"label":"source label","id":"TEST:1"})
);
record!(
    term,
    biodata::Term,
    json!({"label":"source label","codings":[]})
);
record!(
    expression,
    biodata::Expression,
    json!({"syntax":"hgvs.c","value":"NM_000001.1:c.1A>T"})
);
record!(
    representation,
    biodata::Representation,
    json!({"source":"source","expression":{"syntax":"hgvs.c","value":"NM_000001.1:c.1A>T"}})
);
record!(
    variant,
    biodata::Variant,
    json!({"ids":["rs1"],"genes":[{"label":"source label"}]})
);
record!(
    mane,
    biodata::Mane,
    json!({"status":"select","refseq":"NM_000001.1","ensembl":"ENST00000000001.1"})
);
record!(
    protein_isoform,
    biodata::ProteinIsoform,
    json!({"ids":["Q13705-2"],"sequence_status":"Not described","direct_sequence":"not_available"})
);
record!(
    uniprot_feature,
    biodata::UniProtFeature,
    json!({"protein":"P12345","span":{"start":{"min":0},"end":{"max":1}},"kind":{"label":"source"}})
);
record!(
    clinvar_clinical_impact,
    biodata::ClinvarClinicalImpact,
    json!({"assertion_type":"therapeutic","significance":"sensitivity_response"})
);
record!(
    applied_criterion,
    biodata::AppliedCriterion,
    json!({"rule":{"label":"PM3","codings":[{"system":"acmg_amp_2015_criterion","code":"PM3"}]},"strength":"strong"})
);
record!(
    clingen_dosage_assessment,
    biodata::ClinGenDosageAssessment,
    json!({"score":{"label":"Sufficient evidence for dosage pathogenicity","codings":[{"system":"clingen_dosage_score","code":"3"}]},"disease_id":"MONDO:0000001","pmids":["1","2"]})
);
record!(
    clingen_dosage,
    biodata::ClinGenDosage,
    json!({"haploinsufficiency":{"score":{"label":"Sufficient evidence for dosage pathogenicity","codings":[{"system":"clingen_dosage_score","code":"3"}]},"disease_id":"MONDO:0000001","pmids":["1"]},"triplosensitivity":{"score":{"label":"Not yet evaluated","codings":[{"system":"clingen_dosage_score","code":"not_yet_evaluated"}]}},"dosage_date":"2021-07-14"})
);
record!(
    clingen_region,
    biodata::ClinGenRegion,
    json!({"id":"ISCA-00001","name":"synthetic region","cytoband":"1p36.33","location":"tbd","dosage":{"triplosensitivity":{"score":{"label":"Some evidence for dosage pathogenicity","codings":[{"system":"clingen_dosage_score","code":"2"}]},"disease_id":"MONDO:0000001","pmids":["1"]},"dosage_date":"2026-01-01"}})
);
record!(
    clingen_validity,
    biodata::ClinGenValidity,
    json!({"mondo_id":"MONDO:0000001","mode_of_inheritance":{"label":"AD","codings":[{"system":"hpo","code":"HP:0000006"}]},"sop":"SOP10","classification":{"label":"Definitive","codings":[{"system":"clingen_gene_validity_2017","code":"definitive"}]},"classification_date":"2024-08-29"})
);
record!(
    gencc_submission,
    biodata::GenccSubmission,
    json!({"id":"SGC-1","version":"1","disease_id":"MONDO:0000001","classification":{"label":"Supportive","codings":[{"system":"gencc_classification","code":"GENCC:100009"}]},"mode_of_inheritance":{"label":"Unknown","codings":[{"system":"hpo","code":"HP:0000005"}]},"submitter_id":"GENCC:000112","evaluated_date":"2025-01-28","submitted_date":"2025-07-02","report_url":"https://example.org/report/1"})
);

#[test]
fn partial_date_schema_differs_only_for_impossible_calendar_days() {
    let validator =
        jsonschema::validator_for(&schemars::schema_for!(biodata::PartialDate).to_value())
            .expect("the frozen date schema compiles");
    for year in [1_u16, 1900, 2000, 2023, 2024, 9999] {
        for month in 1..=12 {
            for day in 1..=31 {
                let wire = json!(format!("{year:04}-{month:02}-{day:02}"));
                let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
                let limit = match month {
                    2 => {
                        if leap {
                            29
                        } else {
                            28
                        }
                    }
                    4 | 6 | 9 | 11 => 30,
                    _ => 31,
                };
                assert!(
                    validator.is_valid(&wire),
                    "the frozen schema admits calendar-shaped days"
                );
                assert_eq!(
                    serde_json::from_value::<biodata::PartialDate>(wire).is_ok(),
                    day <= limit,
                    "the parser rejects only impossible calendar days"
                );
            }
        }
    }
    for text in ["2023-02-29", "2024-02-30"] {
        assert!(
            validator.is_valid(&json!(text)),
            "the frozen schema keeps the approved calendar exception"
        );
        assert!(
            text.parse::<biodata::PartialDate>().is_err(),
            "the parser rejects the impossible calendar day"
        );
    }
    for text in [
        "2024",
        "2024-02",
        "2024-02-29",
        "0000",
        "2024-00",
        "2024-13",
        "2024-01-00",
        "2024-01-32",
        "2024-1-1",
        "other",
    ] {
        assert_eq!(
            text.parse::<biodata::PartialDate>().is_ok(),
            validator.is_valid(&json!(text)),
            "date shape and precision agree outside the calendar exception"
        );
    }
}

#[expect(
    clippy::expect_used,
    reason = "schema construction and generated contract failures fail the test"
)]
fn numeric_contract<T: DeserializeOwned + JsonSchema>(values: &[Value]) {
    let validator = jsonschema::validator_for(&schemars::schema_for!(T).to_value())
        .expect("the frozen numeric schema compiles");
    for value in values {
        assert_eq!(
            serde_json::from_value::<T>(value.clone()).is_ok(),
            validator.is_valid(value),
            "numeric parser and frozen schema agree at {value}"
        );
    }
}

#[test]
fn numeric_shared_values_match_frozen_boundary_schemas() {
    numeric_contract::<biodata::Position1>(&[
        json!(-1),
        json!(0),
        json!(1),
        json!(4294967295_u64),
        json!(4294967296_u64),
        json!(1.5),
        json!("1"),
        Value::Null,
    ]);
    numeric_contract::<biodata::CivicRating>(&[
        json!(-1),
        json!(0),
        json!(1),
        json!(3),
        json!(5),
        json!(6),
        json!(256),
        json!(1.5),
        json!("4"),
        Value::Null,
    ]);
    numeric_contract::<biodata::FiniteNumber>(&[
        json!(-1.25),
        json!(0),
        json!(1.25),
        json!(f64::MIN),
        json!(f64::MAX),
        json!("1"),
        Value::Null,
    ]);
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(
            biodata::FiniteNumber::new(value).is_err(),
            "nonfinite values cannot enter the public numeric wire boundary"
        );
    }
}

#[test]
fn added_gene_shapes_keep_ensembl_identity_optional_and_unversioned() {
    let gene_schema = schemars::schema_for!(biodata::GeneRef).to_value();
    let subject_schema = schemars::schema_for!(biodata::Subject).to_value();
    let gene_validator = jsonschema::validator_for(&gene_schema).expect("the gene schema compiles");
    let subject_validator =
        jsonschema::validator_for(&subject_schema).expect("the subject schema compiles");
    for (id, accepted) in [
        (None, true),
        (Some(Value::Null), true),
        (Some(json!("ENSG00000000001")), true),
        (Some(json!("ENSG00000000001.1")), false),
        (Some(json!("ENST00000000001")), false),
    ] {
        let mut gene = json!({"label":"GENE"});
        if let Some(id) = id {
            gene["ensembl_gene_id"] = id;
        }
        assert_eq!(
            gene_validator.is_valid(&gene),
            accepted,
            "gene schema states its optional identifier"
        );
        let parsed = serde_json::from_value::<biodata::GeneRef>(gene.clone());
        assert_eq!(
            parsed.is_ok(),
            accepted,
            "gene parser agrees with its schema"
        );
        if let Ok(value) = parsed {
            let wire = serde_json::to_value(value).expect("the checked gene serializes");
            assert!(
                gene_validator.is_valid(&wire),
                "omitted identifiers remain valid after serialization"
            );
        }
        gene["level"] = json!("gene");
        assert_eq!(
            subject_validator.is_valid(&gene),
            accepted,
            "gene subject retains the same optional grammar"
        );
        assert_eq!(
            serde_json::from_value::<biodata::Subject>(gene).is_ok(),
            accepted,
            "gene subject parser agrees with its schema"
        );
    }
}

#[test]
fn transcript_references_use_one_string_schema() -> Result<(), Box<dyn std::error::Error>> {
    fn contract<T: DeserializeOwned + serde::Serialize + JsonSchema>()
    -> Result<(), Box<dyn std::error::Error>> {
        let schema = schemars::schema_for!(T).to_value();
        assert_eq!(
            schema["type"], "string",
            "one serialized string has one string schema"
        );
        let validator = jsonschema::validator_for(&schema)?;
        for text in [
            "NM_000001.1",
            "NM_000001",
            "ENST00000000001.1",
            "ENST00000000001",
            "LRG_1t1",
        ] {
            let wire = json!(text);
            let value: T = serde_json::from_value(wire.clone())?;
            assert!(validator.is_valid(&wire), "valid component form {text}");
            assert_eq!(
                serde_json::to_value(value)?,
                wire,
                "serialized spelling stays unchanged"
            );
        }
        for text in [
            "NM_000001.",
            "NM_000001.65536",
            "ENST1",
            "LRG_1t",
            "other",
            "NC_000007.14",
            "NP_004324.2",
            "ENSG00000000001",
            "LRG_1",
            "LRG_1p1",
            "LRG_1t1.1",
        ] {
            let wire = json!(text);
            assert!(
                !validator.is_valid(&wire),
                "schema refuses component near miss {text}"
            );
            assert!(
                serde_json::from_value::<T>(wire).is_err(),
                "parser refuses component near miss {text}"
            );
        }
        Ok(())
    }
    contract::<biodata::TranscriptReference>()?;
    contract::<biodata::TranscriptId>()
}
