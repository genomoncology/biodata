//! ClinGen dosage sensitivity curation contracts from ticket 0110.
//! Examples come from CC0 ClinGen gene/region dosage lists (2026-12-30) or synthetic inputs.
use biodata::{
    ClinGenDosage, ClinGenDosageAssessment, ClinGenRegion, ClingenDosageScoreCode, CodingError,
    Curie, FrameworkCode, Pmid, PublisherDate, Term, Text,
};
use serde_json::json;

const BRCA2_DOSAGE: &str = r#"{"haploinsufficiency":{"score":{"label":"Sufficient evidence for dosage pathogenicity","codings":[{"system":"clingen_dosage_score","code":"3"}]},"disease_id":"MONDO:0700269","pmids":["16199546","17063271","25632310","12097290","11897832","12569143"]},"triplosensitivity":{"score":{"label":"No evidence available","codings":[{"system":"clingen_dosage_score","code":"0"}]}},"dosage_date":"2021-07-14"}"#;

const AARS2_DOSAGE: &str = r#"{"haploinsufficiency":{"score":{"label":"Gene associated with autosomal recessive phenotype","codings":[{"system":"clingen_dosage_score","code":"30"}]},"disease_id":"MONDO:0014387","pmids":["24808023"]},"triplosensitivity":{"score":{"label":"Not yet evaluated","codings":[{"system":"clingen_dosage_score","code":"not_yet_evaluated"}]}},"dosage_date":"2025-06-27"}"#;

const MAP1B_DOSAGE: &str = r#"{"haploinsufficiency":{"score":{"label":"Not yet evaluated","codings":[{"system":"clingen_dosage_score","code":"not_yet_evaluated"}]},"pmids":["29738522","30150678","31317654","33772511"]},"triplosensitivity":{"score":{"label":"Not yet evaluated","codings":[{"system":"clingen_dosage_score","code":"not_yet_evaluated"}]}},"dosage_date":"2026-10-13"}"#;

const APP_DOSAGE: &str = r#"{"haploinsufficiency":{"score":{"label":"No evidence available","codings":[{"system":"clingen_dosage_score","code":"0"}]}},"triplosensitivity":{"score":{"label":"Little evidence for dosage pathogenicity","codings":[{"system":"clingen_dosage_score","code":"1"}]},"disease_id":"MONDO:0015140","pmids":["16921174","34532568"]},"dosage_date":"2025-10-27"}"#;

const ISCA_46287_REGION: &str = r#"{"id":"ISCA-46287","name":"2p24.3 MYCN-DDX1 duplication region","cytoband":"2p24.3","location":"chr2:15568553-16045215","dosage":{"triplosensitivity":{"score":{"label":"Some evidence for dosage pathogenicity","codings":[{"system":"clingen_dosage_score","code":"2"}]},"disease_id":"MONDO:0005072","pmids":["27794475","24161495","23401364"]},"dosage_date":"2017-08-07"}}"#;

const ISCA_37400_REGION: &str = r#"{"id":"ISCA-37400","name":"16p11.2 recurrent region (proximal, BP4-BP5) (includes TBX6)","cytoband":"16p11.2","location":"chr16:29638676-30188531","dosage":{"haploinsufficiency":{"score":{"label":"Sufficient evidence for dosage pathogenicity","codings":[{"system":"clingen_dosage_score","code":"3"}]},"disease_id":"MONDO:0012756","pmids":["20301775","39257254","30767844","24352232"]},"triplosensitivity":{"score":{"label":"Sufficient evidence for dosage pathogenicity","codings":[{"system":"clingen_dosage_score","code":"3"}]},"disease_id":"MONDO:0013847","pmids":["38605127","26629640","21731881","27410714","30767844","24352232"]},"dosage_date":"2026-03-18"}}"#;

#[test]
fn brca2_holds_both_findings_words_disease_and_pmids_in_one_dosage_record() {
    let dosage: ClinGenDosage = serde_json::from_str(BRCA2_DOSAGE).unwrap();
    let hi = dosage
        .haploinsufficiency
        .as_ref()
        .expect("BRCA2 has haploinsufficiency assessment");
    assert_eq!(
        hi.score.label.as_str(),
        "Sufficient evidence for dosage pathogenicity",
        "HI keeps ClinGen's score phrase"
    );
    assert_eq!(
        hi.score.codings.as_ref(),
        &[FrameworkCode::ClingenDosageScore(
            ClingenDosageScoreCode::Three
        )],
        "HI carries code 3"
    );
    assert_eq!(
        hi.disease_id.as_ref().map(Curie::as_str),
        Some("MONDO:0700269"),
        "HI keeps BRCA2's MONDO disease ID"
    );
    assert_eq!(hi.pmids.len(), 6, "HI keeps all 6 supporting PMIDs");

    let ts = dosage
        .triplosensitivity
        .as_ref()
        .expect("BRCA2 has triplosensitivity assessment");
    assert_eq!(
        ts.score.label.as_str(),
        "No evidence available",
        "TS keeps ClinGen's phrase"
    );
    assert_eq!(
        ts.score.codings.as_ref(),
        &[FrameworkCode::ClingenDosageScore(
            ClingenDosageScoreCode::Zero
        )],
        "TS carries code 0"
    );
    assert_eq!(ts.disease_id, None, "TS has no disease ID");
    assert!(ts.pmids.is_empty(), "TS has no PMIDs");
    assert_eq!(
        dosage.dosage_date,
        Some(PublisherDate::from_date_or_timestamp("2021-07-14")),
        "BRCA2 keeps its evaluation date"
    );
    assert_eq!(
        serde_json::to_string(&dosage).unwrap(),
        BRCA2_DOSAGE,
        "BRCA2 dosage round-trips byte for byte"
    );
}

#[test]
fn gene_dosage_records_round_trip_ar_not_yet_evaluated_and_ts_disease() {
    for (name, wire) in [
        ("AARS2", AARS2_DOSAGE),
        ("MAP1B", MAP1B_DOSAGE),
        ("APP", APP_DOSAGE),
    ] {
        let parsed: ClinGenDosage = serde_json::from_str(wire)
            .unwrap_or_else(|err| panic!("{name} dosage should parse: {err}"));
        assert_eq!(
            serde_json::to_string(&parsed).unwrap(),
            wire,
            "{name} dosage round-trips byte for byte"
        );
    }

    let aars2: ClinGenDosage = serde_json::from_str(AARS2_DOSAGE).unwrap();
    assert_eq!(
        aars2
            .haploinsufficiency
            .as_ref()
            .unwrap()
            .score
            .codings
            .as_ref(),
        &[FrameworkCode::ClingenDosageScore(
            ClingenDosageScoreCode::Thirty
        )],
        "AARS2 HI carries autosomal recessive code 30"
    );
    assert_eq!(
        aars2
            .triplosensitivity
            .as_ref()
            .unwrap()
            .score
            .codings
            .as_ref(),
        &[FrameworkCode::ClingenDosageScore(
            ClingenDosageScoreCode::NotYetEvaluated
        )],
        "AARS2 TS carries not_yet_evaluated"
    );

    let map1b: ClinGenDosage = serde_json::from_str(MAP1B_DOSAGE).unwrap();
    let map1b_hi = map1b.haploinsufficiency.as_ref().unwrap();
    assert_eq!(
        map1b_hi.score.codings.as_ref(),
        &[FrameworkCode::ClingenDosageScore(
            ClingenDosageScoreCode::NotYetEvaluated
        )],
        "MAP1B HI is not_yet_evaluated"
    );
    assert_eq!(
        map1b_hi.pmids.len(),
        4,
        "MAP1B keeps its 4 HI PMIDs alongside not_yet_evaluated"
    );
}

#[test]
fn region_records_embed_dosage_distinguish_absent_direction_and_keep_tbd_location() {
    let absent_hi: ClinGenRegion = serde_json::from_str(ISCA_46287_REGION).unwrap();
    assert_eq!(
        absent_hi.dosage.as_ref().unwrap().haploinsufficiency,
        None,
        "ISCA-46287 absent HI stays None, distinct from not_yet_evaluated and 0"
    );
    assert_eq!(
        absent_hi
            .dosage
            .as_ref()
            .unwrap()
            .triplosensitivity
            .as_ref()
            .unwrap()
            .disease_id
            .as_ref()
            .map(Curie::as_str),
        Some("MONDO:0005072"),
        "ISCA-46287 TS keeps MONDO:0005072"
    );
    assert_eq!(
        serde_json::to_string(&absent_hi).unwrap(),
        ISCA_46287_REGION,
        "ISCA-46287 round-trips byte for byte"
    );

    let isca_37400: ClinGenRegion = serde_json::from_str(ISCA_37400_REGION).unwrap();
    assert_eq!(
        serde_json::to_string(&isca_37400).unwrap(),
        ISCA_37400_REGION,
        "ISCA-37400 embedding dosage round-trips byte for byte"
    );

    let tbd_wire = json!({
        "id": "ISCA-46748",
        "location": "tbd",
        "dosage": {
            "haploinsufficiency": {
                "score": {"label": "Dosage sensitivity unlikely", "codings": [{"system": "clingen_dosage_score", "code": "40"}]}
            }
        }
    });
    let tbd: ClinGenRegion = serde_json::from_value(tbd_wire.clone()).unwrap();
    assert_eq!(
        tbd.location.as_ref().map(Text::as_str),
        Some("tbd"),
        "ClinGenRegion keeps tbd location as plain Text"
    );
    assert_eq!(
        serde_json::to_value(&tbd).unwrap(),
        tbd_wire,
        "ClinGenRegion with tbd location round-trips"
    );
}

#[test]
fn dosage_score_codes_parse_ftp_tsv_scores_and_wire_codes() {
    for (tsv, code, variant) in [
        ("0", "0", ClingenDosageScoreCode::Zero),
        ("1", "1", ClingenDosageScoreCode::One),
        ("2", "2", ClingenDosageScoreCode::Two),
        ("3", "3", ClingenDosageScoreCode::Three),
        ("30", "30", ClingenDosageScoreCode::Thirty),
        ("40", "40", ClingenDosageScoreCode::Forty),
        (
            "Not yet evaluated",
            "not_yet_evaluated",
            ClingenDosageScoreCode::NotYetEvaluated,
        ),
    ] {
        assert_eq!(
            ClingenDosageScoreCode::from_tsv_score(tsv),
            Ok(variant),
            "FTP TSV score {tsv:?} parses to expected code"
        );
        assert_eq!(variant.code(), code, "wire code for {tsv:?} matches {code}");
        assert_eq!(
            FrameworkCode::from_system_code("clingen_dosage_score", code),
            Ok(FrameworkCode::ClingenDosageScore(variant)),
            "clingen_dosage_score accepts wire code {code}"
        );
    }

    for bad in [
        "-1",
        "",
        "not_yet_evaluated",
        "not yet evaluated",
        " 3",
        "3 ",
        "03",
        "4",
        "5",
    ] {
        assert_eq!(
            ClingenDosageScoreCode::from_tsv_score(bad),
            Err(CodingError),
            "from_tsv_score refuses {bad:?}"
        );
    }
}

#[test]
fn dosage_score_codes_parse_csv_summary_labels_strictly() {
    for (label, variant) in [
        (
            "No Evidence for Haploinsufficiency",
            ClingenDosageScoreCode::Zero,
        ),
        (
            "No Evidence for Triplosensitivity",
            ClingenDosageScoreCode::Zero,
        ),
        (
            "Little Evidence for Haploinsufficiency",
            ClingenDosageScoreCode::One,
        ),
        (
            "Little Evidence for Triplosensitivity",
            ClingenDosageScoreCode::One,
        ),
        (
            "Emerging Evidence for Haploinsufficiency",
            ClingenDosageScoreCode::Two,
        ),
        (
            "Emerging Evidence for Triplosensitivity",
            ClingenDosageScoreCode::Two,
        ),
        (
            "Sufficient Evidence for Haploinsufficiency",
            ClingenDosageScoreCode::Three,
        ),
        (
            "Sufficient Evidence for Triplosensitivity",
            ClingenDosageScoreCode::Three,
        ),
        (
            "Gene Associated with Autosomal Recessive Phenotype",
            ClingenDosageScoreCode::Thirty,
        ),
        (
            "Dosage Sensitivity Unlikely for Haploinsufficiency",
            ClingenDosageScoreCode::Forty,
        ),
        (
            "Dosage Sensitivity Unlikely for Triplosensitivity",
            ClingenDosageScoreCode::Forty,
        ),
        ("Not yet evaluated", ClingenDosageScoreCode::NotYetEvaluated),
    ] {
        assert_eq!(
            ClingenDosageScoreCode::from_summary_label(label),
            Ok(variant),
            "CSV summary label {label:?} parses to expected code"
        );
    }

    for bad in [
        "-1",
        "",
        "0",
        "3",
        "Some evidence for dosage pathogenicity",
        "Not Yet Evaluated",
        "Emerging Evidence for Dosage",
    ] {
        assert_eq!(
            ClingenDosageScoreCode::from_summary_label(bad),
            Err(CodingError),
            "from_summary_label refuses {bad:?}"
        );
    }
}

#[test]
fn disease_curie_accepts_fus_omim_and_refuses_malformed_ids() {
    let fus_wire = json!({
        "score": {"label": "Little evidence for dosage pathogenicity", "codings": [{"system": "clingen_dosage_score", "code": "1"}]},
        "disease_id": "OMIM:1",
        "pmids": ["22863194", "38693247", "38540370"]
    });
    let fus: ClinGenDosageAssessment = serde_json::from_value(fus_wire.clone()).unwrap();
    assert_eq!(
        fus.disease_id.as_ref().map(Curie::as_str),
        Some("OMIM:1"),
        "FUS's OMIM:1 passes syntactic CURIE validation"
    );
    assert_eq!(
        serde_json::to_value(&fus).unwrap(),
        fus_wire,
        "FUS assessment round-trips"
    );

    for bad in ["", "MONDO", "not a curie", "MONDO:1:2", "MONDO:/1"] {
        let wire = json!({
            "score": {"label": "Little evidence for dosage pathogenicity"},
            "disease_id": bad
        });
        assert!(
            serde_json::from_value::<ClinGenDosageAssessment>(wire).is_err(),
            "disease_id must refuse malformed CURIE {bad:?}"
        );
    }
}

#[test]
fn dosage_date_reads_tsv_days_and_csv_timestamps_without_shifting_the_day() {
    let tsv = PublisherDate::from_date_or_timestamp("2021-07-14");
    let csv = PublisherDate::from_date_or_timestamp("2021-07-14T12:56:45-04:00");
    assert_eq!(tsv, csv, "TSV day and CSV timestamp read to the same day");
    assert_eq!(
        serde_json::to_value(&csv).unwrap(),
        json!("2021-07-14"),
        "CSV timestamp serializes as the written calendar day"
    );

    // Late-evening offset timestamp must keep the written day without converting to UTC.
    let late = PublisherDate::from_date_or_timestamp("2025-06-27T23:30:00-04:00");
    assert_eq!(
        serde_json::to_value(&late).unwrap(),
        json!("2025-06-27"),
        "timestamp keeps its written day without shifting across midnight"
    );

    let mut dosage = ClinGenDosage::default();
    dosage.dosage_date = Some(PublisherDate::from_date_or_timestamp("not a date"));
    let wire = serde_json::to_value(&dosage).unwrap();
    assert_eq!(
        wire["dosage_date"],
        json!({"kind": "source_text", "value": "not a date"}),
        "unreadable date text stays marked unread"
    );
    assert_eq!(
        serde_json::from_value::<ClinGenDosage>(wire).unwrap(),
        dosage,
        "unreadable dosage_date round-trips"
    );
}

#[test]
fn strict_readers_refuse_all_nine_malformed_ftp_tsv_rows() {
    // 1. VCAN: TS score "-1" and empty description "".
    assert_eq!(
        ClingenDosageScoreCode::from_tsv_score("-1"),
        Err(CodingError),
        "VCAN TS score -1 is refused"
    );
    assert!(
        "".parse::<Text>().is_err(),
        "VCAN empty TS description is refused by Text"
    );
    assert!(
        serde_json::from_value::<ClinGenDosageAssessment>(json!({
            "score": {"label": "", "codings": [{"system": "clingen_dosage_score", "code": "-1"}]}
        }))
        .is_err(),
        "VCAN malformed TS assessment is refused on wire"
    );

    // 2-8. Seven gene rows and 9. region ISCA-37430 with non-Pmid cells.
    let malformed_pmids = [
        ("WAS PMID1", "28901403\u{200b}"),
        ("WAS PMID3", "23264593\u{200b}"),
        ("WAS PMID4", "35874699\u{200b}"),
        ("BARD1 PMID3", "21344236; 25994375"),
        ("ENG PMID2", "9366572; 10545596; 10749981"),
        ("ENG PMID4", "23399955; 35487791"),
        (
            "CREBBP PMID3",
            "18792986 18792986 20689175 30892814 30633342",
        ),
        ("RERE PMID2", "29330883 41427030"),
        ("SCN2A PMID3", "28379373, 29655203"),
        ("SYNGAP1 PMID3", "21237447  19196676"),
        (
            "ISCA-37430 PMID1",
            "3391613, 1671808,  1879837,  7634541, 19584063, 12621583",
        ),
    ];
    for (case, raw) in malformed_pmids {
        assert!(
            raw.parse::<Pmid>().is_err(),
            "{case}: Pmid refuses malformed cell without guessing"
        );
        let wire = json!({
            "score": {"label": "Sufficient evidence for dosage pathogenicity", "codings": [{"system": "clingen_dosage_score", "code": "3"}]},
            "pmids": [raw]
        });
        assert!(
            serde_json::from_value::<ClinGenDosageAssessment>(wire).is_err(),
            "{case}: ClinGenDosageAssessment wire refuses malformed PMID cell"
        );
    }
}

#[test]
fn constructors_and_default_produce_expected_minimal_dosage_shapes() {
    let mut score = Term::new(
        "Sufficient Evidence for Haploinsufficiency"
            .parse()
            .unwrap(),
    );
    score.codings = [FrameworkCode::ClingenDosageScore(
        ClingenDosageScoreCode::from_summary_label(score.label.as_str()).unwrap(),
    )]
    .into();
    let assessment = ClinGenDosageAssessment::new(score);
    assert_eq!(
        assessment.disease_id, None,
        "new assessment starts without disease_id"
    );
    assert!(
        assessment.pmids.is_empty(),
        "new assessment starts without pmids"
    );

    let mut dosage = ClinGenDosage::default();
    dosage.haploinsufficiency = Some(assessment);
    dosage.dosage_date = Some(PublisherDate::from_date_or_timestamp(
        "2021-07-14T12:56:45-04:00",
    ));
    let wire = serde_json::to_value(&dosage).unwrap();
    assert_eq!(
        wire,
        json!({
            "haploinsufficiency": {
                "score": {
                    "label": "Sufficient Evidence for Haploinsufficiency",
                    "codings": [{"system": "clingen_dosage_score", "code": "3"}]
                }
            },
            "dosage_date": "2021-07-14"
        }),
        "CSV-sourced ClinGenDosage omits absent triplosensitivity, disease_id, and pmids"
    );
}
