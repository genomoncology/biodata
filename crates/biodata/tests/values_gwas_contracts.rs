//! Public GWAS value and request contracts before command registration.
use biodata::{GwasAssociationId, GwasStudyId, GwasTraitId, ScientificPValue};
use serde_json::json;

#[test]
fn identities_keep_native_namespaces_and_refuse_malformed_values() {
    for value in ["GCST000035", "GCST90000001"] {
        assert!(serde_json::from_value::<GwasStudyId>(json!(value)).is_ok());
    }
    for value in ["GCST", "gcst000035", "GCST-35", "GCST000000"] {
        assert!(serde_json::from_value::<GwasStudyId>(json!(value)).is_err());
    }
    assert!(serde_json::from_value::<GwasAssociationId>(json!("association:6110")).is_ok());
    assert!(serde_json::from_value::<GwasAssociationId>(json!("association:0")).is_err());
    for value in ["MONDO_0004989", "EFO_0000305", "HP:0001250"] {
        assert!(serde_json::from_value::<GwasTraitId>(json!(value)).is_ok());
    }
    assert!(serde_json::from_value::<GwasTraitId>(json!("0004989")).is_err());
}

#[test]
fn exact_probability_keeps_underflow_and_threshold_equality()
-> Result<(), Box<dyn std::error::Error>> {
    for value in ["2e-76", "2e-28539", "1.250e-300"] {
        let number: ScientificPValue = value.parse()?;
        let wire = serde_json::to_value(&number)?;
        let decoded: ScientificPValue = serde_json::from_value(wire)?;
        assert_eq!(decoded, number);
    }
    let tiny: ScientificPValue = "2e-28539".parse()?;
    let ordinary: ScientificPValue = "2e-76".parse()?;
    assert!(tiny < ordinary);
    assert!(ordinary <= "2e-76".parse()?);
    for value in ["0e-76", "-2e-76", "2e1", "NaN", "2e", "2"] {
        assert!(value.parse::<ScientificPValue>().is_err());
    }
    Ok(())
}

/// Parse a synthetic record and write it back unchanged.
fn round_trip<T: serde::Serialize + serde::de::DeserializeOwned>(
    wire: serde_json::Value,
) -> Result<T, serde_json::Error> {
    let value: T = serde_json::from_value(wire.clone())?;
    assert_eq!(
        serde_json::to_value(&value)?,
        wire,
        "{}",
        std::any::type_name::<T>()
    );
    Ok(value)
}

// Synthetic values in the GWAS Catalog's shape; no row is copied from the Catalog.
#[test]
fn association_records_keep_every_catalog_value() -> Result<(), Box<dyn std::error::Error>> {
    let effect = json!({"rs_id": "rs1000001", "allele": "G"});
    let catalog = json!({"identifier": "HLA-X*01:01", "kind": "hla_allele", "allele": "present"});
    let term = json!({"namespace": "EFO", "id": "EFO_0000001", "label": "synthetic trait"});
    round_trip::<biodata::GwasEffectAllele>(effect.clone())?;
    round_trip::<biodata::GwasCatalogAllele>(catalog.clone())?;
    round_trip::<biodata::GwasTrait>(term.clone())?;
    let association = round_trip::<biodata::GwasAssociation>(json!({
        "id": "association:1001",
        "study": "GCST000001",
        "traits": ["synthetic reported trait"],
        "ontology_traits": [term],
        "alleles": [effect],
        "catalog_alleles": [catalog],
        "multi_snp_haplotype": true,
        "snp_interaction": true,
        "p_value": 2e-8,
        "exact_p_value": serde_json::to_value("2e-8".parse::<ScientificPValue>()?)?,
        "author": "Synthetic A",
        "mapped_genes": ["SYNTH1"],
        "locations": ["1:1000"],
        "ci_lower": 1.1,
        "ci_upper": 1.5,
        "beta": "0.2 unit increase",
        "odds_ratio": 1.3,
        "risk_frequency": "NR",
        "interval": "[1.1-1.5]",
        "publication": "1"
    }))?;
    assert_eq!(
        association.catalog_alleles[0].kind,
        biodata::GwasCatalogAlleleKind::HlaAllele
    );
    let sparse = round_trip::<biodata::GwasAssociation>(json!({"id": "association:1002"}))?;
    assert!(sparse.alleles.is_empty() && !sparse.multi_snp_haplotype);
    Ok(())
}

#[test]
fn trait_terms_state_only_the_ontology_their_spelling_names() -> Result<(), biodata::Error> {
    let checked = biodata::GwasTrait::new(
        biodata::Text::new("EFO_0000001")?,
        Some(biodata::Text::new("synthetic trait")?),
    );
    assert_eq!(checked.namespace.as_deref(), Some("EFO"));
    let unchecked = biodata::GwasTrait::new(biodata::Text::new("0000001")?, None);
    assert_eq!(unchecked.namespace.as_deref(), None);
    assert_eq!(unchecked.id.as_str(), "0000001");
    Ok(())
}

#[test]
fn study_locus_and_ancestry_records_keep_every_catalog_value()
-> Result<(), Box<dyn std::error::Error>> {
    let gene = json!({"name": "SYNTH1", "ensembl_ids": ["ENSG00000000001"], "entrez_ids": ["1"]});
    round_trip::<biodata::GwasReportedGene>(gene.clone())?;
    round_trip::<biodata::GwasLocus>(json!({
        "description": "Single variant",
        "strongest_risk_alleles": ["rs1000001-G"],
        "author_reported_genes": [gene],
        "source_url": "https://example.org/loci/1"
    }))?;
    let sample = json!({"ancestry": "synthetic ancestry", "count": 120});
    round_trip::<biodata::GwasStudySample>(sample.clone())?;
    let study = round_trip::<biodata::GwasStudy>(json!({
        "id": "GCST000001",
        "unpublished": true,
        "publication": "1",
        "reported_traits": ["synthetic reported trait"],
        "ontology_traits": [{"namespace": "unknown", "id": "0000001"}],
        "initial_sample_description": "120 synthetic cases",
        "replication_sample_description": "80 synthetic cases",
        "samples": [sample],
        "discovery_ancestries": ["120 synthetic ancestry"],
        "replication_ancestries": ["80 synthetic ancestry"],
        "genotyping_technologies": ["Genome-wide genotyping array"],
        "snp_count": 0,
        "platforms": "Synthetic array",
        "array_manufacturers": ["Synthetic maker"],
        "gxe": false,
        "gxg": true,
        "imputed": true,
        "pooled": false,
        "user_requested": false,
        "summary_statistics_available": true,
        "summary_statistics_url": "https://example.org/summary/1",
        "license_url": "https://example.org/terms"
    }))?;
    assert_eq!(
        study.snp_count,
        Some(0),
        "a reported zero differs from absence"
    );
    let country =
        json!({"country": "NR", "major_area": "Synthetic area", "region": "Synthetic region"});
    round_trip::<biodata::GwasCountry>(country.clone())?;
    round_trip::<biodata::GwasAncestry>(json!({
        "stage": "replication",
        "number_of_individuals": 80,
        "ancestry_groups": ["synthetic ancestry"],
        "country_of_origin": [country.clone()],
        "country_of_recruitment": [country],
        "source_url": "https://example.org/ancestries/1"
    }))?;
    Ok(())
}

// Synthetic counts in gnomAD's shape; no row is copied from gnomAD.
#[test]
fn gnomad_counts_keep_source_counts_beside_the_checked_frequency()
-> Result<(), Box<dyn std::error::Error>> {
    let frequency = json!({
        "subject": biodata::VariantRef::allele_hgvs("NC_000001.11:g.1000A>T".parse()?),
        "build": "GRCh38",
        "dataset": "gnomad",
        "dataset_version": "4.1.0",
        "data_type": "exomes",
        "allele_count": 2,
        "allele_number": 100,
        "filters": ["synthetic_filter"],
        "attribution": {"source": "gnomad", "record": "1-1000-A-T", "release": "4.1.0"}
    });
    let exome = json!({
        "frequency": frequency,
        "data_type": "exomes",
        "ac": 2,
        "an": 100,
        "homozygote_count": 0,
        "filters": ["synthetic_filter"]
    });
    let group = round_trip::<biodata::GnomadCounts>(json!({
        "data_type": "genomes",
        "group_id": "afr_XX",
        "ancestry_group": "afr",
        "sex": "xx",
        "ac": 0,
        "an": 40,
        "filters": []
    }))?;
    assert_eq!(group.ac, Some(0), "a reported zero differs from absence");
    assert_eq!(
        group.filters.as_deref(),
        Some(&[][..]),
        "an empty filter list stays supplied"
    );
    round_trip::<biodata::GnomadCounts>(exome.clone())?;
    let population = round_trip::<biodata::GnomadPopulation>(json!({
        "variant": "1-1000-A-T",
        "dataset": "gnomad_r4",
        "build": "GRCh38",
        "dataset_version": "4.1.0",
        "exome": exome
    }))?;
    assert!(population.genome.is_none(), "a null dataset stays absent");
    Ok(())
}
