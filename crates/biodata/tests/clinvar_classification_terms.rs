//! ClinVar-specific classification terms on `FrameworkCode`, `Term`, and `Statement`.
//! Cases here are synthetic except public ClinVar accessions `VCV003897758`, `VCV005051572`,
//! and `VCV004507303` (NCBI public domain).
use biodata::{ClinvarClassificationTermCode, FrameworkCode, Statement, Term};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

const ALL_TERMS: [(ClinvarClassificationTermCode, &str, &str); 19] = [
    (
        ClinvarClassificationTermCode::VusHigh,
        "vus_high",
        "VUS-high",
    ),
    (ClinvarClassificationTermCode::VusMid, "vus_mid", "VUS-mid"),
    (ClinvarClassificationTermCode::VusLow, "vus_low", "VUS-low"),
    (ClinvarClassificationTermCode::Affects, "affects", "Affects"),
    (
        ClinvarClassificationTermCode::Association,
        "association",
        "association",
    ),
    (
        ClinvarClassificationTermCode::ConfersSensitivity,
        "confers_sensitivity",
        "confers sensitivity",
    ),
    (
        ClinvarClassificationTermCode::DrugResponse,
        "drug_response",
        "drug response",
    ),
    (
        ClinvarClassificationTermCode::Protective,
        "protective",
        "protective",
    ),
    (ClinvarClassificationTermCode::Other, "other", "other"),
    (
        ClinvarClassificationTermCode::NotProvided,
        "not_provided",
        "not provided",
    ),
    (
        ClinvarClassificationTermCode::RiskFactor,
        "risk_factor",
        "risk factor",
    ),
    (
        ClinvarClassificationTermCode::AssociationNotFound,
        "association_not_found",
        "association not found",
    ),
    (
        ClinvarClassificationTermCode::ConflictingDataFromSubmitters,
        "conflicting_data_from_submitters",
        "conflicting data from submitters",
    ),
    (
        ClinvarClassificationTermCode::NoKnownPathogenicity,
        "no_known_pathogenicity",
        "no known pathogenicity",
    ),
    (
        ClinvarClassificationTermCode::ConflictingClassificationsOfPathogenicity,
        "conflicting_classifications_of_pathogenicity",
        "Conflicting classifications of pathogenicity",
    ),
    (
        ClinvarClassificationTermCode::ConflictingClassificationsOfOncogenicity,
        "conflicting_classifications_of_oncogenicity",
        "Conflicting classifications of oncogenicity",
    ),
    (
        ClinvarClassificationTermCode::NoClassificationsFromUnflaggedRecords,
        "no_classifications_from_unflagged_records",
        "no classifications from unflagged records",
    ),
    (
        ClinvarClassificationTermCode::NoClassificationForTheSingleVariant,
        "no_classification_for_the_single_variant",
        "no classification for the single variant",
    ),
    (
        ClinvarClassificationTermCode::EvidenceOnly,
        "evidence_only",
        "evidence_only",
    ),
];

fn round_trip<T: DeserializeOwned + Serialize>(wire: Value) -> Result<T, serde_json::Error> {
    let value: T = serde_json::from_value(wire.clone())?;
    assert_eq!(serde_json::to_value(&value)?, wire, "round-trip JSON");
    Ok(value)
}

#[test]
fn unchanged_framework_codes_statement_and_term_json_round_trip() -> Check {
    for (system, code) in [
        ("acmg_amp_2015", "pathogenic"),
        ("clingen_low_penetrance_2024", "pathogenic_low_penetrance"),
        ("amp_asco_cap_2017_tier", "tier_i"),
        ("amp_asco_cap_2017_level", "level_a"),
        ("clingen_cgc_vicc_2022", "oncogenic"),
        ("clinvar_review_status", "expert_panel"),
        ("civic_evidence_level", "a"),
        ("oncokb_level", "level_1"),
        ("oncokb_oncogenicity", "oncogenic"),
        ("clinvar_classification_type", "germline"),
        ("clinvar_classification_type", "unclassified"),
        ("clinvar_allele_origin", "germline"),
        ("so", "SO:0001583"),
        ("hpo", "HP:0000006"),
        ("clingen_gene_validity_2017", "definitive"),
        ("clingen_dosage_score", "3"),
        ("gencc_classification", "GENCC:100001"),
        ("uniprot_feature_type", "active_site"),
    ] {
        let coding = FrameworkCode::from_system_code(system, code)?;
        assert_eq!(coding.system(), system, "system matches for {system}");
        assert_eq!(coding.code(), code, "code matches for {system}/{code}");
        let wire = json!({"system": system, "code": code});
        assert_eq!(
            serde_json::to_value(coding)?,
            wire,
            "FrameworkCode JSON for {system}/{code}"
        );
        assert_eq!(
            round_trip::<FrameworkCode>(wire)?,
            coding,
            "FrameworkCode round-trip for {system}/{code}"
        );
    }

    for label in [
        "Pathogenic/Likely pathogenic",
        "Pathogenic; drug response",
        "synthetic future ClinVar term",
    ] {
        let term: Term = round_trip(json!({"label": label}))?;
        assert_eq!(term.label.as_str(), label, "Term label kept for {label}");
        assert!(
            term.codings.is_empty(),
            "Term codings stay empty for {label}"
        );
    }

    let _: Statement = round_trip(json!({
        "subject": {"level": "gene", "label": "SYNTH1"},
        "proposition": "pathogenicity",
        "classification": {
            "label": "Pathogenic",
            "codings": [{"system": "acmg_amp_2015", "code": "pathogenic"}]
        },
        "attribution": {"source": "ClinVar", "record": "SCV000000001"}
    }))?;
    Ok(())
}

#[test]
fn all_19_clinvar_classification_codes_parse_via_framework_code_and_json() -> Check {
    for (variant, code, label) in ALL_TERMS {
        assert_eq!(variant.code(), code, "wire code matches for {variant:?}");
        assert_eq!(
            ClinvarClassificationTermCode::from_source_label(label),
            Some(variant),
            "canonical source label {label}"
        );
        assert_eq!(
            ClinvarClassificationTermCode::from_source_label(&label.to_ascii_lowercase()),
            Some(variant),
            "lowercase source label {label}"
        );
        assert_eq!(
            ClinvarClassificationTermCode::from_source_label(&label.to_ascii_uppercase()),
            Some(variant),
            "uppercase source label {label}"
        );
        assert_eq!(
            round_trip::<ClinvarClassificationTermCode>(json!(code))?,
            variant,
            "direct JSON round-trip for {code}"
        );

        let coding = FrameworkCode::from_system_code("clinvar_classification", code)?;
        assert_eq!(
            coding,
            FrameworkCode::ClinvarClassification(variant),
            "from_system_code variant for {code}"
        );
        assert_eq!(
            coding.system(),
            "clinvar_classification",
            "system name for {code}"
        );
        assert_eq!(coding.code(), code, "coding.code() for {code}");
        let wire = json!({"system": "clinvar_classification", "code": code});
        assert_eq!(
            serde_json::to_value(coding)?,
            wire,
            "FrameworkCode JSON for {code}"
        );
        assert_eq!(
            round_trip::<FrameworkCode>(wire)?,
            coding,
            "FrameworkCode round-trip for {code}"
        );
    }
    assert_eq!(
        ClinvarClassificationTermCode::from_source_label("affects"),
        Some(ClinvarClassificationTermCode::Affects),
        "lowercase affects"
    );
    assert_eq!(
        ClinvarClassificationTermCode::from_source_label("Affects"),
        Some(ClinvarClassificationTermCode::Affects),
        "capitalized Affects"
    );
    assert_eq!(
        ClinvarClassificationTermCode::from_source_label("Association"),
        Some(ClinvarClassificationTermCode::Association),
        "capitalized Association"
    );
    assert_eq!(
        ClinvarClassificationTermCode::from_source_label("association"),
        Some(ClinvarClassificationTermCode::Association),
        "lowercase association"
    );
    Ok(())
}

#[test]
fn named_clinvar_records_round_trip_on_term_and_statement() -> Check {
    for (record, proposition, label, variant, code) in [
        (
            "VCV003897758",
            "oncogenicity",
            "Conflicting classifications of oncogenicity",
            ClinvarClassificationTermCode::ConflictingClassificationsOfOncogenicity,
            "conflicting_classifications_of_oncogenicity",
        ),
        (
            "VCV005051572",
            "pathogenicity",
            "no classification for the single variant",
            ClinvarClassificationTermCode::NoClassificationForTheSingleVariant,
            "no_classification_for_the_single_variant",
        ),
        (
            "VCV004507303",
            "pathogenicity",
            "evidence_only",
            ClinvarClassificationTermCode::EvidenceOnly,
            "evidence_only",
        ),
    ] {
        let parsed = ClinvarClassificationTermCode::from_source_label(label)
            .ok_or_else(|| format!("{record} label {label} must resolve"))?;
        assert_eq!(parsed, variant, "resolved variant for {record}");
        assert_eq!(parsed.code(), code, "resolved code for {record}");
        let term_wire = json!({
            "label": label,
            "codings": [{"system": "clinvar_classification", "code": code}]
        });
        let term: Term = round_trip(term_wire.clone())?;
        assert_eq!(term.label.as_str(), label, "Term label for {record}");
        assert_eq!(
            term.codings.as_ref(),
            &[FrameworkCode::ClinvarClassification(variant)],
            "Term codings for {record}"
        );
        let _: Statement = round_trip(json!({
            "subject": {"level": "gene", "label": "SYNTH1"},
            "proposition": proposition,
            "classification": term_wire,
            "attribution": {"source": "ClinVar", "record": record}
        }))?;
    }
    Ok(())
}

#[test]
fn from_source_label_and_wire_refuse_guideline_compound_and_unknown_values() {
    for refused_label in [
        // ACMG/AMP 2015
        "Pathogenic",
        "pathogenic",
        "Likely pathogenic",
        "Uncertain significance",
        "Likely benign",
        "Benign",
        // ClinGen 2024 low penetrance / risk alleles
        "Pathogenic, low penetrance",
        "Likely pathogenic, low penetrance",
        "Established risk allele",
        "Likely risk allele",
        "Uncertain risk allele",
        // ClinGen/CGC/VICC 2022 oncogenicity
        "Oncogenic",
        "Likely oncogenic",
        // AMP/ASCO/CAP 2017 somatic tiers
        "Tier I - Strong",
        "Tier II - Potential",
        "Tier III - Unknown",
        "Tier IV - Benign/Likely benign",
        // Compound labels stay whole in Term.label with empty codings
        "Pathogenic/Likely pathogenic",
        "Benign/Likely benign",
        "Pathogenic; drug response",
        "Conflicting classifications of pathogenicity; other",
        "Uncertain significance/VUS-high",
        "Oncogenic/Likely oncogenic",
        "Affects; other",
        // Wire snake_case codes are not ClinVar display labels (except evidence_only and single words)
        "vus_high",
        "drug_response",
        "not_provided",
        "risk_factor",
        "conflicting_classifications_of_pathogenicity",
        "no_classification_for_the_single_variant",
        // Missing, padded, or unlisted values
        "",
        "-",
        " affects",
        "affects ",
        "VUS high",
        "synthetic future ClinVar term",
    ] {
        assert_eq!(
            ClinvarClassificationTermCode::from_source_label(refused_label),
            None,
            "from_source_label must refuse {refused_label:?}"
        );
    }

    for refused_code in [
        "pathogenic",
        "oncogenic",
        "tier_i",
        "Affects",
        "VUS-high",
        "drug response",
        "Conflicting classifications of oncogenicity",
        "EVIDENCE_ONLY",
        "unknown",
    ] {
        assert!(
            FrameworkCode::from_system_code("clinvar_classification", refused_code).is_err(),
            "from_system_code must refuse {refused_code:?}"
        );
        assert!(
            serde_json::from_value::<ClinvarClassificationTermCode>(json!(refused_code)).is_err(),
            "JSON must refuse ClinvarClassificationTermCode {refused_code:?}"
        );
        assert!(
            serde_json::from_value::<FrameworkCode>(json!({
                "system": "clinvar_classification",
                "code": refused_code
            }))
            .is_err(),
            "JSON must refuse FrameworkCode {refused_code:?}"
        );
    }
}

#[cfg(feature = "schema")]
#[test]
fn published_schemas_accept_all_19_codes_and_refuse_guideline_or_unknown() -> Check {
    let find = |id: &str| -> Result<Value, Box<dyn std::error::Error>> {
        let (_, document) = biodata::schema::published()
            .iter()
            .find(|(published_id, _)| *published_id == id)
            .ok_or_else(|| format!("{id} must be published"))?;
        Ok(serde_json::from_str(document)?)
    };
    let term_v = jsonschema::validator_for(&find("biodata.clinvar-classification-term-code/1")?)?;
    let framework_v = jsonschema::validator_for(&find("biodata.framework-code/2")?)?;

    for (_, code, _) in ALL_TERMS {
        assert!(term_v.is_valid(&json!(code)), "term schema accepts {code}");
        assert!(
            framework_v.is_valid(&json!({"system": "clinvar_classification", "code": code})),
            "framework schema accepts {code}"
        );
    }
    for invalid in ["pathogenic", "oncogenic", "VUS-high", "synthetic_term"] {
        assert!(
            !term_v.is_valid(&json!(invalid)),
            "term schema refuses {invalid}"
        );
        assert!(
            !framework_v.is_valid(&json!({"system": "clinvar_classification", "code": invalid})),
            "framework schema refuses {invalid}"
        );
    }
    Ok(())
}
