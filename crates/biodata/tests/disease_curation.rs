//! ClinGen gene-disease validity and GenCC submission contracts from ticket 0106.
//! Examples come from CC0 ClinGen and GenCC releases or synthetic inputs.
use biodata::{
    ClinGenSop, ClinGenValidity, Error, FrameworkCode, GenccClassificationCode, GenccSubmission,
    HpoInheritanceCode, PublisherDate, Term,
};
use serde_json::json;

const CLINGEN_REVIEW_EXAMPLE: &str = r#"{"disease":"BRCA2-related cancer predisposition","mondo_id":"MONDO:0700269","mode_of_inheritance":{"label":"AD","codings":[{"system":"hpo","code":"HP:0000006"}]},"sop":"SOP10","classification":{"label":"Definitive","codings":[{"system":"clingen_gene_validity_2017","code":"definitive"}]},"classification_date":"2024-08-29","expert_panel":"Hereditary Cancer Gene Curation Expert Panel","report_url":"https://search.clinicalgenome.org/kb/gene-validity/CGGV:assertion_4e504fdc-d8b1-474e-8f01-d1b1f8267c79-2024-08-29T170000.000Z"}"#;

const GENCC_REVIEW_EXAMPLE: &str = r#"{"id":"SGC-123066","disease_id":"MONDO:0011584","disease":"Fanconi anemia complementation group D1","classification":{"label":"Definitive","codings":[{"system":"gencc_classification","code":"GENCC:100001"}]},"mode_of_inheritance":{"label":"Autosomal recessive","codings":[{"system":"hpo","code":"HP:0000007"}]},"submitter_id":"GENCC:000112","submitter":"G2P","evaluated_date":"2025-01-28","submitted_date":"2025-07-02","report_url":"https://www.ebi.ac.uk/gene2phenotype/lgd/G2P00807"}"#;

#[test]
fn gencc_record_without_version_is_read_and_written() {
    let wire = r#"{"id":"SGC-100001"}"#;
    let parsed: GenccSubmission = serde_json::from_str(wire).expect("version is optional");
    assert_eq!(parsed.version, None, "omitted version reads as None");
    assert_eq!(
        serde_json::to_string(&parsed).unwrap(),
        wire,
        "omitted version stays omitted on serialization"
    );
}

#[test]
fn gencc_record_in_prior_readable_shape_still_round_trips() {
    // A prior record carrying version, CURIE IDs, names and ISO dates without Term fields stays readable.
    let wire = r#"{"id":"SGC-123066","version":"1","disease_id":"MONDO:0011584","disease":"Fanconi anemia complementation group D1","submitter_id":"GENCC:000112","submitter":"G2P","evaluated_date":"2025-01-28","submitted_date":"2025-07-02"}"#;
    let parsed: GenccSubmission = serde_json::from_str(wire).unwrap();
    assert_eq!(
        serde_json::to_string(&parsed).unwrap(),
        wire,
        "prior GenCC shape without Term fields round-trips byte for byte"
    );

    // Invalid CURIEs are refused on disease_id and submitter_id.
    for field in ["disease_id", "submitter_id"] {
        let bad = json!({"id": "SGC-1", field: "not a curie"});
        assert!(
            serde_json::from_value::<GenccSubmission>(bad).is_err(),
            "{field} must refuse non-CURIE text"
        );
    }
}

#[test]
fn new_hpo_inheritance_codes_and_unlisted_label_round_trip() {
    for (variant, label, code) in [
        (HpoInheritanceCode::Unknown, "Unknown", "HP:0000005"),
        (
            HpoInheritanceCode::XLinkedRecessive,
            "X-linked recessive",
            "HP:0001419",
        ),
        (
            HpoInheritanceCode::XLinkedDominant,
            "X-linked dominant",
            "HP:0001423",
        ),
        (
            HpoInheritanceCode::PaternalImprinting,
            "Autosomal dominant inheritance with paternal imprinting",
            "HP:0012274",
        ),
        (
            HpoInheritanceCode::YLinked,
            "Y-linked inheritance",
            "HP:0001450",
        ),
        (
            HpoInheritanceCode::Digenic,
            "Digenic inheritance",
            "HP:0010984",
        ),
    ] {
        assert_eq!(variant.code(), code, "HPO variant code matches {code}");
        let coding = FrameworkCode::from_system_code("hpo", code)
            .unwrap_or_else(|_| panic!("hpo code {code} should be known"));
        assert_eq!(
            coding,
            FrameworkCode::Hpo(variant),
            "hpo system resolves to expected variant for {code}"
        );
        let wire = json!({"label": label, "codings": [{"system": "hpo", "code": code}]});
        let term: Term = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(
            term.codings.as_ref(),
            &[coding],
            "term carries HPO coding for {code}"
        );
        assert_eq!(
            serde_json::to_value(&term).unwrap(),
            wire,
            "HPO term round-trips for {code}"
        );
    }

    let unknown = json!({"label": "Synthetic Unlisted Inheritance"});
    let term: Term = serde_json::from_value(unknown.clone()).unwrap();
    assert!(
        term.codings.is_empty(),
        "unknown inheritance keeps no coding"
    );
    assert_eq!(
        serde_json::to_value(&term).unwrap(),
        unknown,
        "unknown inheritance round-trips label only"
    );
}

#[test]
fn clingen_sop_accepts_positive_versions_and_refuses_guesses() {
    for good in ["SOP1", "SOP4", "SOP10", "SOP12", "SOP13", "SOP100"] {
        let sop: ClinGenSop = good.parse().unwrap();
        assert_eq!(sop.as_str(), good, "as_str keeps {good}");
        assert_eq!(sop.to_string(), good, "Display keeps {good}");
        assert_eq!(
            serde_json::to_value(&sop).unwrap(),
            json!(good),
            "JSON writes {good}"
        );
        assert_eq!(
            serde_json::from_value::<ClinGenSop>(json!(good)).unwrap(),
            sop,
            "JSON reads {good}"
        );
    }

    // Rule: exact uppercase "SOP" followed by a positive ASCII whole number with no leading zeros,
    // no sign, no decimal point, no separator and no surrounding whitespace.
    for bad in [
        "", "SOP", "SOP0", "SOP00", "SOP01", "SOP010", "sop10", "sop10 ", "SOP10 ", " SOP10", "10",
        "SOP 10", "SOP-10", "SOP+10", "SOP10.0", "SOP10a", "Sop10",
    ] {
        let err = bad.parse::<ClinGenSop>().unwrap_err();
        assert_eq!(err, Error::ClinGenSopInvalid, "{bad:?}");
        assert_eq!(err.code(), "clingen.sop.invalid", "{bad:?}");
        assert!(
            serde_json::from_value::<ClinGenSop>(json!(bad)).is_err(),
            "wire must refuse {bad:?}"
        );
    }

    let valid = json!({
        "mondo_id": "MONDO:0000001",
        "mode_of_inheritance": {"label": "AD", "codings": [{"system": "hpo", "code": "HP:0000006"}]},
        "sop": "SOP10"
    });
    let parsed: ClinGenValidity = serde_json::from_value(valid.clone()).unwrap();
    assert_eq!(
        parsed.sop.as_ref().map(ClinGenSop::as_str),
        Some("SOP10"),
        "ClinGenValidity stores parsed SOP"
    );
    assert_eq!(
        serde_json::to_value(&parsed).unwrap(),
        valid,
        "ClinGenValidity round-trips SOP"
    );

    for bad in ["SOP", "SOP0", "SOP01", "sop10 ", "10"] {
        let wire = json!({
            "mondo_id": "MONDO:0000001",
            "mode_of_inheritance": {"label": "AD", "codings": [{"system": "hpo", "code": "HP:0000006"}]},
            "sop": bad
        });
        assert!(
            serde_json::from_value::<ClinGenValidity>(wire).is_err(),
            "sop {bad:?} must be refused"
        );
    }
}

#[test]
fn gencc_classification_keeps_supportive_and_disputed_evidence_apart_from_clingen() {
    for (variant, label, code) in [
        (
            GenccClassificationCode::Definitive,
            "Definitive",
            "GENCC:100001",
        ),
        (GenccClassificationCode::Strong, "Strong", "GENCC:100002"),
        (
            GenccClassificationCode::Moderate,
            "Moderate",
            "GENCC:100003",
        ),
        (GenccClassificationCode::Limited, "Limited", "GENCC:100004"),
        (
            GenccClassificationCode::DisputedEvidence,
            "Disputed Evidence",
            "GENCC:100005",
        ),
        (
            GenccClassificationCode::RefutedEvidence,
            "Refuted Evidence",
            "GENCC:100006",
        ),
        (
            GenccClassificationCode::NoKnownDiseaseRelationship,
            "No Known Disease Relationship",
            "GENCC:100008",
        ),
        (
            GenccClassificationCode::Supportive,
            "Supportive",
            "GENCC:100009",
        ),
    ] {
        assert_eq!(variant.code(), code, "GenCC variant code matches {code}");
        let coding = FrameworkCode::from_system_code("gencc_classification", code)
            .unwrap_or_else(|_| panic!("gencc_classification code {code} should be known"));
        assert_eq!(
            coding,
            FrameworkCode::GenccClassification(variant),
            "gencc_classification resolves to expected variant for {code}"
        );
        assert_eq!(
            coding.system(),
            "gencc_classification",
            "system name is gencc_classification"
        );
        assert_eq!(coding.code(), code, "coding code matches {code}");
        let wire = json!({
            "label": label,
            "codings": [{"system": "gencc_classification", "code": code}]
        });
        let term: Term = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(term.label.as_str(), label, "term keeps label {label}");
        assert_eq!(
            term.codings.as_ref(),
            &[coding],
            "term keeps GenCC coding for {code}"
        );
        assert_eq!(
            serde_json::to_value(&term).unwrap(),
            wire,
            "GenCC term round-trips for {code}"
        );
    }

    assert!(
        FrameworkCode::from_system_code("clingen_gene_validity_2017", "supportive").is_err(),
        "supportive is never in ClinGen's list"
    );
    assert!(
        FrameworkCode::from_system_code("clingen_gene_validity_2017", "GENCC:100009").is_err(),
        "GENCC codes are never in ClinGen's list"
    );
    assert!(
        FrameworkCode::from_system_code("gencc_classification", "GENCC:100007").is_err(),
        "GENCC:100007 is not in GenCC's active classification list"
    );
}

#[test]
fn review_json_examples_round_trip_byte_for_byte() {
    let clingen: ClinGenValidity = serde_json::from_str(CLINGEN_REVIEW_EXAMPLE).unwrap();
    assert_eq!(
        serde_json::to_string(&clingen).unwrap(),
        CLINGEN_REVIEW_EXAMPLE,
        "ClinGen review example round-trips byte for byte"
    );

    let gencc: GenccSubmission = serde_json::from_str(GENCC_REVIEW_EXAMPLE).unwrap();
    assert_eq!(
        serde_json::to_string(&gencc).unwrap(),
        GENCC_REVIEW_EXAMPLE,
        "GenCC review example round-trips byte for byte"
    );
}

#[test]
fn curation_dates_keep_unreadable_text_marked_unread() {
    let unread = PublisherDate::from_date_or_timestamp("not a date");
    let mut record = ClinGenValidity::new(
        "MONDO:0000001".parse().unwrap(),
        Term::new("AD".parse().unwrap()),
    );
    record.classification_date = Some(unread);
    let wire = serde_json::to_value(&record).unwrap();
    assert_eq!(
        wire["classification_date"],
        json!({"kind": "source_text", "value": "not a date"}),
        "unreadable date serializes as source_text"
    );
    assert_eq!(
        serde_json::from_value::<ClinGenValidity>(wire).unwrap(),
        record,
        "unreadable date round-trips inside ClinGenValidity"
    );
}
