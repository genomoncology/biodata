//! Gene section records keep every stated field through a JSON round trip.
//! Every value here is synthetic; none comes from a publisher's data.
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn round_trip<T: DeserializeOwned + Serialize>(wire: Value) -> Result<(), serde_json::Error> {
    let value: T = serde_json::from_value(wire.clone())?;
    assert_eq!(
        serde_json::to_value(value)?,
        wire,
        "every stated field returns"
    );
    Ok(())
}

macro_rules! round_trips {
    ($($name:ident: $ty:ty => $wire:expr;)*) => {$(
        #[test]
        fn $name() -> Result<(), serde_json::Error> {
            round_trip::<$ty>($wire)
        }
    )*};
}

fn pair() -> Value {
    json!({"outcome":"synthetic outcome","intervention":"synthetic intervention","severity":"2",
        "likelihood":"2C","nature_of_intervention":"2","effectiveness":"2B","overall":"8CB"})
}

fn dosage_assessment() -> Value {
    json!({"score":{"label":"synthetic score","codings":[{"system":"clingen_dosage_score","code":"3"}]},
        "disease_id":"MONDO:0000001","pmids":["1","2"]})
}

fn dosage() -> Value {
    json!({"haploinsufficiency":dosage_assessment(),
        "triplosensitivity":{"score":{"label":"synthetic score","codings":[{"system":"clingen_dosage_score","code":"40"}]}},
        "dosage_date":"2026-01-01"})
}

fn transcript() -> Value {
    json!({"isoform":"ENST00000000001","refseq":"NM_000001.1"})
}

round_trips! {
    clingen_dosage: biodata::ClinGenDosage => dosage();
    clingen_dosage_assessment: biodata::ClinGenDosageAssessment => dosage_assessment();
    clingen_actionability_pair: biodata::ClinGenActionabilityPair => pair();
    clingen_actionability_row: biodata::ClinGenActionabilityRow => json!({"disease":"synthetic condition",
        "status":"Released","early_rule_out":"Passed","report_url":"https://example.org/report/1","pair":pair()});
    clingen_region: biodata::ClinGenRegion => json!({"id":"ISCA-00001","name":"synthetic region",
        "cytoband":"1p36.33","location":"chr1:1-1000","dosage":dosage()});
    clingen_validity: biodata::ClinGenValidity => json!({"disease":"synthetic disease",
        "mondo_id":"MONDO:0000001",
        "mode_of_inheritance":{"label":"AD","codings":[{"system":"hpo","code":"HP:0000006"}]},
        "sop":"SOP10",
        "classification":{"label":"Definitive","codings":[{"system":"clingen_gene_validity_2017","code":"definitive"}]},
        "classification_date":"2026-01-01","expert_panel":"synthetic panel",
        "report_url":"https://example.org/curation/1"});
    gencc_submission: biodata::GenccSubmission => json!({"id":"SUBMISSION-1","version":"1",
        "disease_id":"MONDO:0000001","disease":"synthetic disease",
        "classification":{"label":"Definitive","codings":[{"system":"gencc_classification","code":"GENCC:100001"}]},
        "mode_of_inheritance":{"label":"Autosomal dominant","codings":[{"system":"hpo","code":"HP:0000006"}]},
        "submitter_id":"GENCC:000100","submitter":"synthetic submitter",
        "evaluated_date":"2026-01-01","submitted_date":"2026-01-02",
        "report_url":"https://example.org/gencc/1"});
    constraint: biodata::Constraint => json!({"pli":0.5,"loeuf":0.25,"oe_lof":0.125,"mis_z":1.5,
        "syn_z":-0.5,"flags":["synthetic flag"],"transcript":"NM_000001","version":"v4"});
    tissue_ntpm: biodata::TissueNtpm => json!({"tissue":"synthetic tissue","ntpm":{"value":12.5,"unit":"nTPM"}});
    cancer_ptpm: biodata::CancerPtpm => json!({"tissue":"synthetic cancer","ptpm":{"value":0.0,"unit":"pTPM"}});
    gene_expression: biodata::GeneExpression => json!({"rna_tissue_specificity":"Tissue enhanced",
        "rna_tissue_distribution":"Detected in many",
        "rna_tissue_ntpm":[{"tissue":"synthetic tissue","ntpm":{"value":12.5,"unit":"nTPM"}}],
        "rna_cancer_specificity":"Low cancer specificity",
        "rna_cancer_ptpm":[{"tissue":"synthetic cancer","ptpm":{"value":3.5,"unit":"pTPM"}}],
        "subcellular_main":["Nucleoplasm"],"subcellular_additional":["Cytosol"]});
    oncokb_card: biodata::OncokbCard => json!({"gene_type":"ONCOGENE","gene_type_code":"ONCOGENE",
        "highest_sensitive_level":"LEVEL_1","highest_resistance_level":"LEVEL_R1","version":"v1.0"});
    oncokb_transcript: biodata::OncokbTranscript => transcript();
    oncokb: biodata::Oncokb => json!({"version":"v1.0","summary":"synthetic summary",
        "background":"synthetic background","grch37":transcript(),"grch38":{}});
    civic_gene: biodata::CivicGene => json!({"id":{"namespace":"unknown","id":1},"variant_count":2,
        "url":"https://example.org/genes/1","description":"synthetic description"});
    withdrawn_gene: biodata::WithdrawnGene => json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1",
        "hgnc_status":"merged_split","merged_into":["HGNC:2","HGNC:3"]});
    gene_search_row: biodata::GeneSearchRow => json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1",
        "locus_group":"protein_coding","location":"1p36.33","status":"withdrawn",
        "name":"synthetic gene name"});
}

#[test]
fn rna_abundance_refuses_negative_and_nonfinite_amounts() {
    assert!(
        serde_json::from_value::<biodata::RnaAbundance>(json!(0.0)).is_ok(),
        "zero is an abundance"
    );
    assert!(
        serde_json::from_value::<biodata::RnaAbundance>(json!(-0.5)).is_err(),
        "a negative abundance is refused"
    );
    assert!(
        "NaN"
            .parse::<f64>()
            .is_ok_and(|nan| biodata::RnaAbundance::try_from(nan).is_err()),
        "a non-finite abundance is refused"
    );
}

#[test]
fn withdrawn_gene_keeps_a_status_hgnc_adds_later() -> Result<(), serde_json::Error> {
    let wire = json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1",
        "unlisted_hgnc_status":"Synthetic Later Status","merged_into":["HGNC:2"]});
    // A record with a status HGNC adds later reads, and the status returns as HGNC spelled it.
    round_trip::<biodata::WithdrawnGene>(wire)
}

#[test]
fn gene_search_row_keeps_a_status_hgnc_adds_later() -> Result<(), serde_json::Error> {
    let wire = json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1",
        "unlisted_status":"Synthetic Later Status"});
    // A row with a status HGNC adds later reads, and the status returns as HGNC spelled it.
    round_trip::<biodata::GeneSearchRow>(wire)
}

#[test]
fn gene_search_row_keeps_the_values_its_gene_states() -> Result<(), serde_json::Error> {
    let gene: biodata::Gene = serde_json::from_value(json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1",
        "unlisted_status":"Synthetic Later Status","locus_group":"pseudogene",
        "location":"1p36.33","aliases":["SYNTH-ALIAS"],"name":"synthetic gene name"}))?;
    let row = json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1","locus_group":"pseudogene",
        "location":"1p36.33","unlisted_status":"Synthetic Later Status",
        "name":"synthetic gene name"});
    // The row keeps exactly the shown values, whether it borrows the gene or takes it.
    assert_eq!(
        serde_json::to_value(biodata::GeneSearchRow::from(&gene))?,
        row
    );
    assert_eq!(
        serde_json::to_value(biodata::GeneSearchRow::from(gene))?,
        row
    );
    Ok(())
}
