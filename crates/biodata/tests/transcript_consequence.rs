//! Computed and publisher transcript consequences, protein states and new SO terms.
use biodata::{
    Attribution, ConsequenceError, FrameworkCode, GeneRef, HgvsText, Position1, Program,
    ProteinState, Region, RegionKind, SoCode, SoTerm, Strand, Text, TranscriptConsequence,
};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

const MISSENSE_EXON_END: &str = r#"{"transcript":"NM_000059.4","gene":{"label":"BRCA2"},"strand":"+","consequences":[{"system":"so","code":"SO:0001583"},{"system":"so","code":"SO:0001630"}],"coding_hgvs":"NM_000059.4:c.7007G>A","protein_hgvs":"NP_000050.3:p.(Arg2336His)","protein_state":{"kind":"known"},"region":{"kind":"exon","number":13,"total":27,"bases_to_start":69,"bases_to_end":0},"computed_by":{"name":"example-program","version":"1.4.0"}}"#;
const START_LOSS: &str = r#"{"transcript":"NM_000059.4","gene":{"label":"BRCA2"},"strand":"+","consequences":[{"system":"so","code":"SO:0002012"}],"coding_hgvs":"NM_000059.4:c.3G>A","protein_hgvs":"NP_000050.3:p.(Met1?)","protein_state":{"kind":"unknown"},"region":{"kind":"exon","number":2,"total":27,"bases_to_start":41,"bases_to_end":64},"computed_by":{"name":"example-program","version":"1.4.0"}}"#;
const INTRON_SPLICE: &str = r#"{"transcript":"NM_000059.4","gene":{"label":"BRCA2"},"strand":"+","consequences":[{"system":"so","code":"SO:0001630"}],"coding_hgvs":"NM_000059.4:c.68-7T>A","protein_state":{"kind":"absent"},"region":{"kind":"intron","number":2,"total":26,"bases_to_start":2543,"bases_to_end":7},"computed_by":{"name":"example-program","version":"1.4.0"}}"#;
const ACROSS_EXONS: &str = r#"{"transcript":"NM_000059.4","gene":{"label":"BRCA2"},"strand":"+","consequences":[{"system":"so","code":"SO:0001822"}],"coding_hgvs":"NM_000059.4:c.67_69del","protein_hgvs":"NP_000050.3:p.(Asp23del)","protein_state":{"kind":"known"},"computed_by":{"name":"example-program","version":"1.4.0"}}"#;
const PROMOTER: &str = r#"{"transcript":"NM_198253.3","gene":{"label":"TERT"},"strand":"-","consequences":[{"system":"so","code":"SO:0001631"}],"protein_state":{"kind":"absent"},"computed_by":{"name":"example-program","version":"1.4.0"}}"#;
const REFUSED_PROTEIN: &str = r#"{"transcript":"NM_020469.2","gene":{"label":"ABO"},"strand":"-","consequences":[],"coding_hgvs":"NM_020469.2:c.262A>G","protein_state":{"kind":"refused","code":"other_bases"},"region":{"kind":"exon","number":6,"total":7},"computed_by":{"name":"example-program","version":"1.4.0"}}"#;

fn program_json() -> Value {
    json!({"name": "example-program", "version": "1.4.0"})
}

fn example_program() -> Result<Program, biodata::Error> {
    Ok(Program::new(
        Text::new("example-program")?,
        Text::new("1.4.0")?,
    ))
}

fn so(term: SoTerm) -> FrameworkCode {
    FrameworkCode::So(SoCode::Consequence(term))
}

fn gene(label: &str) -> Result<GeneRef, Box<dyn std::error::Error>> {
    Ok(GeneRef::new(None, None, None, label.parse()?)?)
}

fn region(
    kind: RegionKind,
    number: u32,
    total: u32,
    to_start: Option<u32>,
    to_end: Option<u32>,
) -> Result<Region, Box<dyn std::error::Error>> {
    let base = Region::new(kind, Position1::new(number)?, Position1::new(total)?)
        .ok_or("valid test region")?;
    Ok(base
        .with_distances(to_start, to_end)
        .ok_or("valid test distances")?)
}

fn computed_base(protein_hgvs: Option<&str>, protein_state: Option<Value>) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("transcript".into(), json!("NM_000059.4"));
    map.insert("consequences".into(), json!([]));
    if let Some(hgvs) = protein_hgvs {
        map.insert("protein_hgvs".into(), json!(hgvs));
    }
    if let Some(state) = protein_state {
        map.insert("protein_state".into(), state);
    }
    map.insert("computed_by".into(), program_json());
    Value::Object(map)
}

enum ExpectedState {
    Known,
    Unknown,
    Absent,
    Refused(&'static str),
}

impl ExpectedState {
    fn to_state(&self) -> Result<ProteinState, biodata::Error> {
        Ok(match self {
            Self::Known => ProteinState::Known,
            Self::Unknown => ProteinState::Unknown,
            Self::Absent => ProteinState::Absent,
            Self::Refused(code) => ProteinState::Refused {
                code: Text::new(code)?,
            },
        })
    }
}

type ExpectedRegion = (RegionKind, u32, u32, Option<u32>, Option<u32>);

struct ExpectedExample {
    label: &'static str,
    raw: &'static str,
    transcript: &'static str,
    gene_label: &'static str,
    strand: Strand,
    terms: &'static [SoTerm],
    coding_hgvs: Option<&'static str>,
    protein_hgvs: Option<&'static str>,
    protein_state: ExpectedState,
    region: Option<ExpectedRegion>,
}

const REVIEW_EXAMPLES: [ExpectedExample; 6] = [
    ExpectedExample {
        label: "missense last base of exon 13",
        raw: MISSENSE_EXON_END,
        transcript: "NM_000059.4",
        gene_label: "BRCA2",
        strand: Strand::Plus,
        terms: &[SoTerm::Missense, SoTerm::SpliceRegion],
        coding_hgvs: Some("NM_000059.4:c.7007G>A"),
        protein_hgvs: Some("NP_000050.3:p.(Arg2336His)"),
        protein_state: ExpectedState::Known,
        region: Some((RegionKind::Exon, 13, 27, Some(69), Some(0))),
    },
    ExpectedExample {
        label: "start loss",
        raw: START_LOSS,
        transcript: "NM_000059.4",
        gene_label: "BRCA2",
        strand: Strand::Plus,
        terms: &[SoTerm::StartLost],
        coding_hgvs: Some("NM_000059.4:c.3G>A"),
        protein_hgvs: Some("NP_000050.3:p.(Met1?)"),
        protein_state: ExpectedState::Unknown,
        region: Some((RegionKind::Exon, 2, 27, Some(41), Some(64))),
    },
    ExpectedExample {
        label: "intron splice region",
        raw: INTRON_SPLICE,
        transcript: "NM_000059.4",
        gene_label: "BRCA2",
        strand: Strand::Plus,
        terms: &[SoTerm::SpliceRegion],
        coding_hgvs: Some("NM_000059.4:c.68-7T>A"),
        protein_hgvs: None,
        protein_state: ExpectedState::Absent,
        region: Some((RegionKind::Intron, 2, 26, Some(2543), Some(7))),
    },
    ExpectedExample {
        label: "across exons 2 and 3",
        raw: ACROSS_EXONS,
        transcript: "NM_000059.4",
        gene_label: "BRCA2",
        strand: Strand::Plus,
        terms: &[SoTerm::InframeDeletion],
        coding_hgvs: Some("NM_000059.4:c.67_69del"),
        protein_hgvs: Some("NP_000050.3:p.(Asp23del)"),
        protein_state: ExpectedState::Known,
        region: None,
    },
    ExpectedExample {
        label: "promoter",
        raw: PROMOTER,
        transcript: "NM_198253.3",
        gene_label: "TERT",
        strand: Strand::Minus,
        terms: &[SoTerm::UpstreamGene],
        coding_hgvs: None,
        protein_hgvs: None,
        protein_state: ExpectedState::Absent,
        region: None,
    },
    ExpectedExample {
        label: "refused protein",
        raw: REFUSED_PROTEIN,
        transcript: "NM_020469.2",
        gene_label: "ABO",
        strand: Strand::Minus,
        terms: &[],
        coding_hgvs: Some("NM_020469.2:c.262A>G"),
        protein_hgvs: None,
        protein_state: ExpectedState::Refused("other_bases"),
        region: Some((RegionKind::Exon, 6, 7, None, None)),
    },
];

#[test]
fn review_examples_round_trip_byte_for_byte_and_field_by_field() -> Check {
    let expected_program = example_program()?;
    for ex in &REVIEW_EXAMPLES {
        let parsed: TranscriptConsequence = serde_json::from_str(ex.raw)?;
        assert_eq!(
            serde_json::to_string(&parsed)?,
            ex.raw,
            "byte-for-byte JSON mismatch for {}",
            ex.label
        );
        let built = build_review_example(ex, &expected_program)?;
        assert_example_fields(&parsed, ex, &expected_program)?;
        assert_eq!(
            built, parsed,
            "constructor value matches JSON for {}",
            ex.label
        );
        assert_eq!(
            serde_json::to_string(&built)?,
            ex.raw,
            "constructor JSON matches review example for {}",
            ex.label
        );
    }
    Ok(())
}

fn build_review_example(
    ex: &ExpectedExample,
    expected_program: &Program,
) -> Result<TranscriptConsequence, Box<dyn std::error::Error>> {
    let expected_terms: Vec<FrameworkCode> = ex.terms.iter().copied().map(so).collect();
    let expected_gene = gene(ex.gene_label)?;
    let expected_coding = ex.coding_hgvs.map(str::parse::<HgvsText>).transpose()?;
    let expected_protein = ex.protein_hgvs.map(str::parse::<HgvsText>).transpose()?;
    let expected_state = ex.protein_state.to_state()?;
    let expected_region = ex
        .region
        .map(|(k, n, t, s, e)| region(k, n, t, s, e))
        .transpose()?;
    Ok(TranscriptConsequence::computed(
        ex.transcript.parse()?,
        expected_terms,
        expected_program.clone(),
    )?
    .with_gene(Some(expected_gene))
    .with_strand(Some(ex.strand))
    .with_coding_hgvs(expected_coding)
    .with_protein(expected_protein, Some(expected_state))?
    .with_region(expected_region))
}

fn assert_example_fields(
    parsed: &TranscriptConsequence,
    ex: &ExpectedExample,
    expected_program: &Program,
) -> Check {
    let expected_terms: Vec<FrameworkCode> = ex.terms.iter().copied().map(so).collect();
    let expected_gene = gene(ex.gene_label)?;
    let expected_coding = ex.coding_hgvs.map(str::parse::<HgvsText>).transpose()?;
    let expected_protein = ex.protein_hgvs.map(str::parse::<HgvsText>).transpose()?;
    let expected_state = ex.protein_state.to_state()?;
    let expected_region = ex
        .region
        .map(|(k, n, t, s, e)| region(k, n, t, s, e))
        .transpose()?;

    assert_eq!(
        parsed.transcript().to_string(),
        ex.transcript,
        "transcript for {}",
        ex.label
    );
    assert_eq!(parsed.gene(), Some(&expected_gene), "gene for {}", ex.label);
    assert_eq!(parsed.strand(), Some(ex.strand), "strand for {}", ex.label);
    assert_eq!(
        parsed.consequences(),
        expected_terms.as_slice(),
        "consequences for {}",
        ex.label
    );
    assert_eq!(
        parsed.coding_hgvs(),
        expected_coding.as_ref(),
        "coding_hgvs for {}",
        ex.label
    );
    assert_eq!(
        parsed.protein_hgvs(),
        expected_protein.as_ref(),
        "protein_hgvs for {}",
        ex.label
    );
    assert_eq!(
        parsed.protein_state(),
        Some(&expected_state),
        "protein_state for {}",
        ex.label
    );
    assert_eq!(parsed.region(), expected_region, "region for {}", ex.label);
    assert_eq!(
        parsed.attribution(),
        None,
        "attribution must be None for {}",
        ex.label
    );
    assert_eq!(
        parsed.computed_by(),
        Some(expected_program),
        "computed_by for {}",
        ex.label
    );
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn origin_xor_and_review_examples_match_schema() -> Check {
    let schema = schemars::schema_for!(TranscriptConsequence).to_value();
    let validator = jsonschema::validator_for(&schema)?;

    for ex in &REVIEW_EXAMPLES {
        let value: Value = serde_json::from_str(ex.raw)?;
        assert!(
            validator.is_valid(&value),
            "schema must accept review example: {}",
            ex.label
        );
    }

    for valid in [
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "attribution": {"source": "synthetic source"}}),
        json!({"transcript": "NM_000059.4", "consequences": [], "computed_by": program_json()}),
    ] {
        assert!(validator.is_valid(&valid), "schema should accept {valid}");
        serde_json::from_value::<TranscriptConsequence>(valid)?;
    }

    for refused in [
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}]}),
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "attribution": {"source": "synthetic source"}, "computed_by": program_json()}),
        json!({"transcript": "NM_000059.4", "consequences": [], "attribution": {"source": "synthetic source"}, "computed_by": program_json()}),
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "protein_hgvs": "NP_000050.3:p.(Arg2336His)", "protein_state": {"kind": "known"}, "attribution": {"source": "synthetic source"}, "computed_by": program_json()}),
    ] {
        assert!(
            !validator.is_valid(&refused),
            "schema must refuse {refused}"
        );
        let err = serde_json::from_value::<TranscriptConsequence>(refused.clone())
            .expect_err("type must refuse both or neither origin");
        assert!(
            err.to_string().contains(ConsequenceError::Origin.code()),
            "expected {} for {refused}, got {err}",
            ConsequenceError::Origin.code()
        );
    }

    for refused in [
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "attribution": null}),
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "computed_by": null}),
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "attribution": {"source": "synthetic source"}, "computed_by": null}),
        json!({"transcript": "NM_000059.4", "consequences": [], "attribution": null, "computed_by": program_json()}),
        json!({"transcript": "NM_000059.4", "consequences": [], "computed_by": {"name": "example-program"}}),
        json!({"transcript": "NM_000059.4", "consequences": [], "computed_by": {"name": "", "version": "1.4.0"}}),
        json!({"transcript": "NM_000059.4", "consequences": [], "computed_by": {"name": "example-program", "version": "1.4.0", "extra": 1}}),
    ] {
        assert!(
            !validator.is_valid(&refused),
            "schema must refuse {refused}"
        );
        assert!(
            serde_json::from_value::<TranscriptConsequence>(refused.clone()).is_err(),
            "type must refuse {refused}"
        );
    }

    assert!(
        serde_json::from_value::<ProteinState>(json!(["known"])).is_err(),
        "ProteinState refuses positional arrays"
    );
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn schema_enforces_publisher_strictness_and_computed_protein_state_rules() -> Check {
    let schema = schemars::schema_for!(TranscriptConsequence).to_value();
    let validator = jsonschema::validator_for(&schema)?;

    for accepted in [
        computed_base(None, None),
        computed_base(None, Some(Value::Null)),
        computed_base(
            Some("NP_000050.3:p.(Arg2336His)"),
            Some(json!({"kind": "known"})),
        ),
        computed_base(
            Some("NP_000050.3:p.(Met1?)"),
            Some(json!({"kind": "unknown"})),
        ),
        computed_base(None, Some(json!({"kind": "unknown"}))),
        computed_base(None, Some(json!({"kind": "absent"}))),
        computed_base(
            None,
            Some(json!({"kind": "refused", "code": "other_bases"})),
        ),
    ] {
        assert!(
            validator.is_valid(&accepted),
            "schema must accept {accepted}"
        );
        serde_json::from_value::<TranscriptConsequence>(accepted)?;
    }

    for refused in [
        json!({"transcript": "NM_000059.4", "consequences": [], "attribution": {"source": "synthetic source"}}),
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "protein_hgvs": "NP_000050.3:p.(Arg2336His)", "protein_state": {"kind": "known"}, "attribution": {"source": "synthetic source"}}),
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "protein_state": {"kind": "unknown"}, "attribution": {"source": "synthetic source"}}),
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "protein_state": {"kind": "absent"}, "attribution": {"source": "synthetic source"}}),
        json!({"transcript": "NM_000059.4", "consequences": [{"system": "so", "code": "SO:0001583"}], "protein_state": {"kind": "refused", "code": "other_bases"}, "attribution": {"source": "synthetic source"}}),
        computed_base(None, Some(json!({"kind": "known"}))),
        json!({"transcript": "NM_000059.4", "consequences": [], "protein_hgvs": null, "protein_state": {"kind": "known"}, "computed_by": program_json()}),
        computed_base(
            Some("NP_000050.3:p.(Arg2336His)"),
            Some(json!({"kind": "absent"})),
        ),
        computed_base(
            Some("NP_000050.3:p.(Arg2336His)"),
            Some(json!({"kind": "refused", "code": "other_bases"})),
        ),
        computed_base(None, Some(json!({"kind": "refused"}))),
        computed_base(None, Some(json!({"kind": "refused", "code": ""}))),
        computed_base(
            None,
            Some(json!({"kind": "refused", "code": "other_bases", "extra": 1})),
        ),
        computed_base(None, Some(json!({"kind": "known", "code": "extra"}))),
        computed_base(None, Some(json!({"kind": "absent", "extra": 1}))),
    ] {
        assert!(
            !validator.is_valid(&refused),
            "schema must refuse {refused}"
        );
        assert!(
            serde_json::from_value::<TranscriptConsequence>(refused.clone()).is_err(),
            "type must refuse {refused}"
        );
    }
    Ok(())
}

#[test]
fn publisher_records_stay_strict_and_allow_optional_strand() -> Check {
    let empty_terms = json!({
        "transcript": "NM_000059.4",
        "consequences": [],
        "attribution": {"source": "synthetic source"}
    });
    let err = serde_json::from_value::<TranscriptConsequence>(empty_terms)
        .expect_err("publisher record without terms must be refused");
    assert!(
        err.to_string().contains(ConsequenceError::Empty.code()),
        "unexpected error: {err}"
    );

    let publisher = TranscriptConsequence::new(
        "NM_000059.4".parse()?,
        None,
        vec![so(SoTerm::Missense)],
        None,
        None,
        None,
        Attribution::new(Text::new("synthetic source")?),
    )?;
    assert_eq!(
        publisher
            .clone()
            .with_protein(
                Some("NP_000050.3:p.(Arg2336His)".parse()?),
                Some(ProteinState::Known),
            )
            .unwrap_err(),
        ConsequenceError::ProteinState,
        "publisher builder refuses protein_state"
    );

    for (protein_hgvs, state) in [
        (Some("NP_000050.3:p.(Arg2336His)"), json!({"kind": "known"})),
        (Some("NP_000050.3:p.(Met1?)"), json!({"kind": "unknown"})),
        (None, json!({"kind": "absent"})),
        (None, json!({"kind": "refused", "code": "other_bases"})),
    ] {
        let mut wire = json!({
            "transcript": "NM_000059.4",
            "consequences": [{"system": "so", "code": "SO:0001583"}],
            "protein_state": state,
            "attribution": {"source": "synthetic source"}
        });
        if let Some(hgvs) = protein_hgvs {
            wire["protein_hgvs"] = json!(hgvs);
        }
        let err = serde_json::from_value::<TranscriptConsequence>(wire.clone())
            .expect_err("publisher record with protein_state must be refused");
        assert!(
            err.to_string()
                .contains(ConsequenceError::ProteinState.code()),
            "unexpected error for {wire}: {err}"
        );
    }

    let with_strand = r#"{"transcript":"NM_000059.4","strand":"+","consequences":[{"system":"so","code":"SO:0001583"}],"attribution":{"source":"synthetic source"}}"#;
    let parsed: TranscriptConsequence = serde_json::from_str(with_strand)?;
    assert_eq!(
        parsed,
        publisher.with_strand(Some(Strand::Plus)),
        "publisher record with strand matches builder"
    );
    assert_eq!(
        serde_json::to_string(&parsed)?,
        with_strand,
        "publisher record with strand round-trips byte-for-byte"
    );
    Ok(())
}

#[test]
fn computed_protein_state_table_accepts_valid_combinations() -> Check {
    for (label, wire) in [
        (
            "known with protein_hgvs",
            computed_base(
                Some("NP_000050.3:p.(Arg2336His)"),
                Some(json!({"kind": "known"})),
            ),
        ),
        (
            "unknown with protein_hgvs",
            computed_base(
                Some("NP_000050.3:p.(Met1?)"),
                Some(json!({"kind": "unknown"})),
            ),
        ),
        (
            "unknown without protein_hgvs",
            computed_base(None, Some(json!({"kind": "unknown"}))),
        ),
        (
            "absent without protein_hgvs",
            computed_base(None, Some(json!({"kind": "absent"}))),
        ),
        (
            "refused with code and without protein_hgvs",
            computed_base(
                None,
                Some(json!({"kind": "refused", "code": "other_bases"})),
            ),
        ),
        (
            "omitted protein_state with protein_hgvs",
            computed_base(Some("NP_000050.3:p.(Arg2336His)"), None),
        ),
        (
            "omitted protein_state without protein_hgvs",
            computed_base(None, None),
        ),
    ] {
        let parsed: TranscriptConsequence = serde_json::from_value(wire.clone())?;
        assert_eq!(
            serde_json::to_value(parsed)?,
            wire,
            "accepted combination must round-trip: {label}"
        );
    }
    Ok(())
}

#[test]
fn computed_protein_state_table_refuses_invalid_combinations() -> Check {
    for (label, wire, expected_code) in [
        (
            "known without protein_hgvs",
            computed_base(None, Some(json!({"kind": "known"}))),
            Some(ConsequenceError::ProteinState.code()),
        ),
        (
            "absent with protein_hgvs",
            computed_base(
                Some("NP_000050.3:p.(Arg2336His)"),
                Some(json!({"kind": "absent"})),
            ),
            Some(ConsequenceError::ProteinState.code()),
        ),
        (
            "refused with protein_hgvs",
            computed_base(
                Some("NP_000050.3:p.(Arg2336His)"),
                Some(json!({"kind": "refused", "code": "other_bases"})),
            ),
            Some(ConsequenceError::ProteinState.code()),
        ),
        (
            "refused without code",
            computed_base(None, Some(json!({"kind": "refused"}))),
            None,
        ),
        (
            "refused with empty code",
            computed_base(None, Some(json!({"kind": "refused", "code": ""}))),
            None,
        ),
        (
            "refused with blank code",
            computed_base(None, Some(json!({"kind": "refused", "code": "   "}))),
            None,
        ),
        (
            "known with stray code",
            computed_base(
                Some("NP_000050.3:p.(Arg2336His)"),
                Some(json!({"kind": "known", "code": "extra"})),
            ),
            None,
        ),
    ] {
        let err = serde_json::from_value::<TranscriptConsequence>(wire)
            .expect_err("combination must be refused");
        if let Some(code) = expected_code {
            assert!(
                err.to_string().contains(code),
                "{label}: expected {code}, got {err}"
            );
        }
    }
    Ok(())
}

#[test]
fn computed_builder_refuses_invalid_protein_states() -> Check {
    let base = TranscriptConsequence::computed("NM_000059.4".parse()?, vec![], example_program()?)?;
    assert_eq!(
        base.clone()
            .with_protein(None, Some(ProteinState::Known))
            .unwrap_err(),
        ConsequenceError::ProteinState,
        "builder refuses known without protein_hgvs"
    );
    assert_eq!(
        base.clone()
            .with_protein(
                Some("NP_000050.3:p.(Arg2336His)".parse()?),
                Some(ProteinState::Absent)
            )
            .unwrap_err(),
        ConsequenceError::ProteinState,
        "builder refuses absent with protein_hgvs"
    );
    assert_eq!(
        base.with_protein(
            Some("NP_000050.3:p.(Arg2336His)".parse()?),
            Some(ProteinState::Refused {
                code: Text::new("other_bases")?
            }),
        )
        .unwrap_err(),
        ConsequenceError::ProteinState,
        "builder refuses refused with protein_hgvs"
    );
    Ok(())
}

#[test]
fn four_new_so_terms_read_and_write_while_unlisted_stay_refused() -> Check {
    for (term, code) in [
        (SoTerm::StopRetained, "SO:0001567"),
        (SoTerm::UpstreamGene, "SO:0001631"),
        (SoTerm::DownstreamGene, "SO:0001632"),
        (SoTerm::ComplexTranscript, "SO:0001577"),
    ] {
        assert_eq!(
            (term.system(), term.code()),
            ("so", code),
            "SoTerm identity for {code}"
        );
        let parsed = FrameworkCode::from_system_code("so", code)?;
        assert_eq!(parsed, so(term), "FrameworkCode matches SoTerm for {code}");
        let wire = json!({"system": "so", "code": code});
        assert_eq!(
            serde_json::to_value(parsed)?,
            wire,
            "SO code {code} writes back identically"
        );
        assert_eq!(
            serde_json::from_value::<FrameworkCode>(wire.clone())?,
            parsed,
            "SO code {code} reads back identically"
        );
        let record = json!({
            "transcript": "NM_000059.4",
            "consequences": [wire],
            "attribution": {"source": "synthetic source"}
        });
        let consequence: TranscriptConsequence = serde_json::from_value(record.clone())?;
        assert_eq!(
            serde_json::to_value(consequence)?,
            record,
            "TranscriptConsequence round-trips {code}"
        );
    }

    for unknown in ["SO:0001582", "SO:9999999"] {
        assert!(
            FrameworkCode::from_system_code("so", unknown).is_err(),
            "unlisted SO code {unknown} must stay refused"
        );
        assert!(
            serde_json::from_value::<FrameworkCode>(json!({"system": "so", "code": unknown}))
                .is_err(),
            "unlisted SO code {unknown} must stay refused over JSON"
        );
    }
    let edit_code = json!({
        "transcript": "NM_000059.4",
        "consequences": [{"system": "so", "code": "SO:0000159"}],
        "attribution": {"source": "synthetic source"}
    });
    let err = serde_json::from_value::<TranscriptConsequence>(edit_code)
        .expect_err("SO edit term must stay refused in consequences");
    assert!(
        err.to_string().contains(ConsequenceError::NotSo.code()),
        "unexpected error for SO edit term: {err}"
    );
    Ok(())
}

#[test]
fn existing_publisher_records_keep_exact_value_and_json() -> Check {
    let cases: Vec<Value> = serde_json::from_str(include_str!("fixtures/variant/joint.json"))?;
    let fixture = cases
        .iter()
        .find(|case| case["name"] == "joint-transcript-consequence-control")
        .expect("joint transcript consequence fixture exists");
    let value = &fixture["value"];
    let parsed: TranscriptConsequence = serde_json::from_value(value.clone())?;
    assert_eq!(
        serde_json::to_value(&parsed)?,
        *value,
        "joint fixture JSON stays identical"
    );
    assert_eq!(parsed.strand(), None, "joint fixture has no strand");
    assert_eq!(
        parsed.protein_state(),
        None,
        "joint fixture has no protein_state"
    );
    assert_eq!(
        parsed.computed_by(),
        None,
        "joint fixture has no computed_by"
    );
    assert!(
        parsed.attribution().is_some(),
        "joint fixture has attribution"
    );

    let minimal = r#"{"transcript":"NM_000001.1","consequences":[{"system":"so","code":"SO:0001583"}],"attribution":{"source":"synthetic source"}}"#;
    let parsed_min: TranscriptConsequence = serde_json::from_str(minimal)?;
    assert_eq!(
        serde_json::to_string(&parsed_min)?,
        minimal,
        "minimal publisher record JSON stays byte-for-byte identical"
    );
    Ok(())
}
