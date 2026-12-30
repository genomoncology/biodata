//! Synthetic examples written for this test, licensed under MIT.
use biodata::{
    Outcome,
    hgvs::{self, Departure, LengthCheck, LooseHgvs},
};
use proptest::prelude::*;

#[expect(
    clippy::panic,
    reason = "a refused test example must fail the assertion"
)]
fn read(source: &str, spelling: &str) -> LooseHgvs {
    let result = hgvs::parse_loose(source);
    assert_eq!(&*result.source, source, "preserve the original source");
    let Outcome::Parsed(value) = result.outcome else {
        panic!("{result:?}")
    };
    assert_eq!(
        value.spelling(),
        spelling,
        "rewrite only the identified spelling in {source}"
    );
    let Outcome::Parsed(strict) = hgvs::parse(spelling).outcome else {
        panic!("invalid spelling {spelling}")
    };
    assert_eq!(
        value.hgvs(),
        &strict,
        "return the strict value for {spelling}"
    );
    value
}

#[test]
fn keeps_stated_lengths_and_marks_unknown_distance() {
    for (source, spelling, length) in [
        ("g.43_45del3", "g.43_45del", 3),
        ("n.43dup1", "n.43dup", 1),
        ("c.-2_1inv3", "c.-2_1inv", 3),
        ("c.(43+2_43+4del3insCA)", "c.(43+2_43+4delinsCA)", 3),
    ] {
        assert_eq!(
            read(source, spelling).departure(),
            Some(&Departure::Length {
                stated_length: length,
                check: LengthCheck::Checked
            })
        );
    }
    assert_eq!(
        read("c.43_*2del8", "c.43_*2del").departure(),
        Some(&Departure::Length {
            stated_length: 8,
            check: LengthCheck::Unchecked
        })
    );
}

#[test]
fn preserves_sequences_and_reports_each_departure() {
    use LengthCheck::{Checked, Unchecked};
    assert_eq!(
        read("g.13nr[2]", "g.13NR[2]").departure(),
        Some(&Departure::DnaCase)
    );
    assert_eq!(
        read("g.23_25invCGT", "g.23_25inv").departure(),
        Some(&Departure::InversionBases {
            bases: "CGT".into(),
            check: Checked
        })
    );
    assert_eq!(
        read("c.23_*2invCGT", "c.23_*2inv").departure(),
        Some(&Departure::InversionBases {
            bases: "CGT".into(),
            check: Unchecked
        })
    );
    assert_eq!(
        read("g.23_25CGT>A", "g.23_25delCGTinsA").departure(),
        Some(&Departure::RangeReplacement { check: Checked })
    );
    assert_eq!(
        read("r.23_*2cgu>a", "r.23_*2delcguinsa").departure(),
        Some(&Departure::RangeReplacement { check: Unchecked })
    );
    for molecule in ["g", "c", "n", "m", "o"] {
        assert_eq!(
            read(&format!("{molecule}.41a>g"), &format!("{molecule}.41A>G")).departure(),
            Some(&Departure::DnaCase)
        );
    }
    assert_eq!(
        read(
            "NM_123456.2:c.(17_18delaTinsgc)",
            "NM_123456.2:c.(17_18delATinsGC)"
        )
        .departure(),
        Some(&Departure::DnaCase)
    );
    assert_eq!(
        read("p.(G7S))", "p.(G7S)").departure(),
        Some(&Departure::ClosingParenthesis)
    );
    assert_eq!(
        read("p.(G7_S9>Ala)", "p.(G7_S9delinsAla)").departure(),
        Some(&Departure::ProteinReplacement)
    );
    assert_eq!(
        read("p.G7_S9delGlyASer", "p.G7_S9del").departure(),
        Some(&Departure::DeletedResidues {
            residues: "GlyASer".into()
        })
    );
}

#[test]
fn refuses_conflicts_and_competing_range_readings() {
    for source in [
        "g.41del2",
        "n.4_6dup2",
        "g.4_6inv4",
        "c.4_6del1insT",
        "g.4_6invTA",
        "g.4_6TA>C",
        "p.G7_S9delGS",
        "p.G7_S9delAAS",
        "p.G7_S9delGAA",
        "g.10_11ACG=",
        "c.10_11inva",
        "c.10inv2",
        "c.10_10invAC",
    ] {
        let Outcome::Invalid(error) = hgvs::parse_loose(source).outcome else {
            panic!("{source}")
        };
        assert_eq!(
            error.code.name(),
            "hgvs.claim_contradiction.invalid",
            "{source}"
        );
    }
    let Outcome::Invalid(error) = hgvs::parse_loose("g.4_6a>t").outcome else {
        panic!("ambiguous range")
    };
    assert_eq!(error.code.name(), "hgvs.ambiguous_rewrite.invalid");
}

#[test]
fn otherwise_preserves_the_original_refusal() {
    for source in [
        "r.+0",
        "r.0+0",
        "r.0-0",
        "r.(+0)",
        "r.(0+0)",
        "r.(0-0)",
        "r.41A>G",
        "g.41",
        "p.G7",
        "g.41a>g)",
        "g.41del2ins!",
        "g.41inv1",
        "g.41invA",
        "g.?inv",
        "c.270_270insA",
        "c.270_270del1",
        "c.270_270deltt",
        "c.215c>c",
        "c.5N>N",
        "c.5R>R",
        "c.5Y>Y",
        "c.5S>S",
        "c.5W>W",
        "c.5K>K",
        "c.5M>M",
        "c.5B>B",
        "c.5D>D",
        "c.5H>H",
        "c.5V>V",
        "r.5n>n",
        "r.5r>r",
        "r.5y>y",
        "r.5s>s",
        "r.5w>w",
        "r.5k>k",
        "r.5m>m",
        "r.5b>b",
        "r.5d>d",
        "r.5h>h",
        "r.5v>v",
        "p.Xaa12Xaa",
        "p.Asx12Asx",
        "p.Glx12Glx",
        "p.B12B",
        "p.Z12Z",
        "p.Gly12Gly)",
        "c.76_8del",
        "o.76_8del",
        "c.7-2_5+2del",
        "c.7+2_6-2del",
        "c.7-2_7-3del",
        "c.7-2_6+2del2",
        "g.10_11ac=",
        "g.10_11AZ=",
        "n.-2inv",
        "g.41_42invZ",
        "p.G7delG",
        "p.G7_S9del!",
        "g.41AA>G",
        "g.41A>G))",
        "g.[41A>G]",
    ] {
        match (
            hgvs::parse(source).outcome,
            hgvs::parse_loose(source).outcome,
        ) {
            (Outcome::Invalid(a), Outcome::Invalid(b))
            | (Outcome::Unsupported(a), Outcome::Unsupported(b)) => assert_eq!(a, b, "{source}"),
            pair => panic!("{source} {pair:?}"),
        }
    }
}

proptest! {
    #[test]
    fn strict_success_always_wins(source in prop_oneof![any::<String>(), "(g|r|c|n|m|o)\\.[1-9][0-9]{0,4}(_99999)?(A>G|del|dup|=|u>a)", "p\\.G[1-9][0-9]{0,3}(S|del|=)"]) {
        if let Outcome::Parsed(strict) = hgvs::parse(&source).outcome {
            let value = read(&source,&source);
            prop_assert_eq!(value.hgvs(),&strict);
            prop_assert_eq!(value.departure(),None);
        }
    }
}

#[cfg(feature = "serde")]
#[test]
fn departure_json_names_each_claim_and_check() -> serde_json::Result<()> {
    for (source, expected) in [
        (
            "g.43_45del3",
            r#"{"length":{"stated_length":3,"check":"checked"}}"#,
        ),
        (
            "c.23_*2invCGT",
            r#"{"inversion_bases":{"bases":"CGT","check":"unchecked"}}"#,
        ),
        (
            "g.23_25CGT>A",
            r#"{"range_replacement":{"check":"checked"}}"#,
        ),
        (
            "g.10_11AC=",
            r#"{"range_identity_bases":{"bases":"AC","check":"checked"}}"#,
        ),
        (
            "c.23_*2CG=",
            r#"{"range_identity_bases":{"bases":"CG","check":"unchecked"}}"#,
        ),
        ("c.270_270dup", r#""equal_endpoints""#),
        ("c.215C>C", r#""unchanged_substitution""#),
        ("p.G12G", r#""unchanged_substitution""#),
        ("c.7-2_6+2del", r#""reversed_intron""#),
        ("c.10_10inv", r#""single_base_inversion""#),
        ("c.10inv", r#""single_base_inversion""#),
        (
            "g.23_25invcGt",
            r#"{"inversion_bases":{"bases":"cGt","check":"checked"}}"#,
        ),
        ("n.-6del", r#""outside_transcript""#),
        ("g.41a>g", r#""dna_case""#),
        ("p.(G7S))", r#""closing_parenthesis""#),
        ("p.G38X", r#""legacy_stop""#),
        ("p.(G7_S9>Ala)", r#""protein_replacement""#),
        (
            "p.G7_S9delGlyASer",
            r#"{"deleted_residues":{"residues":"GlyASer"}}"#,
        ),
    ] {
        let Outcome::Parsed(value) = hgvs::parse_loose(source).outcome else {
            panic!("{source}")
        };
        let json = serde_json::to_value(&value)?;
        assert_eq!(
            json.get("departure"),
            Some(&serde_json::from_str(expected)?),
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn reads_positions_before_a_noncoding_transcript() {
    for text in [
        "n.-6del",
        "n.-9A>G",
        "n.-8_-6del",
        "n.-8_-6delACT",
        "n.-8_-6dupACT",
        "n.-4_-3insG",
        "n.-3_2dup",
        "n.(?_-7)_12del",
        "n.(-8_3del)",
    ] {
        let Outcome::Invalid(error) = hgvs::parse(text).outcome else {
            panic!("{text}")
        };
        assert_eq!(error.code.name(), "hgvs.negative_position.invalid");
        let Outcome::Parsed(value) = hgvs::parse_loose(text).outcome else {
            panic!("{text}")
        };
        assert_eq!(value.departure(), Some(&Departure::OutsideTranscript));
        assert_eq!(value.spelling(), text);
        assert_eq!(value.hgvs().to_string(), text);
    }
}

#[test]
fn refuses_other_anchors_and_combined_departures() {
    for text in [
        "g.+1799T>A",
        "g.1799+0T>A",
        "c.+0T>A",
        "c.0+0T>A",
        "c.-1799+0T>A",
        "c.*1799+0T>A",
        "c.+-1799T>A",
        "c.+1799+0T>A",
        "c.+1799_1801+0del",
        "c.+1799+1T>A",
        "c.+7_9-0del",
        "c.7+0_9-0del",
        "c.+1799t>a",
        "c.1799-0del1",
        "c.1799+0+1T>A",
        "g.-9A>G",
        "m.-9A>G",
        "o.-9A>G",
        "n.*5",
        "n.*5del",
        "n.-9a>g",
        "n.-9del1",
        "n.-9A>G)",
        "n.-9_-8AC>G",
    ] {
        assert!(
            matches!(hgvs::parse(text).outcome, Outcome::Invalid(_)),
            "{text}"
        );
        assert!(
            matches!(hgvs::parse_loose(text).outcome, Outcome::Invalid(_)),
            "{text}"
        );
    }
}

#[test]
fn reads_one_departure_and_preserves_strict_uncertainty() {
    for (source, spelling) in [
        ("g.5986449_5986450CG=", "g.5986449_5986450="),
        ("c.(23_*2CG=)", "c.(23_*2=)"),
        ("c.270_270delT", "c.270delT"),
        ("c.(270_270dup)", "c.(270dup)"),
        ("c.7+2_7+2delinsGT", "c.7+2delinsGT"),
        ("c.270_270=", "c.270="),
        ("c.270_270A>G", "c.270A>G"),
        ("c.215C>C", "c.215C="),
        ("r.215c>c", "r.215c="),
        ("c.5T>T", "c.5T="),
        ("r.5u>u", "r.5u="),
        ("p.Ter12Ter", "p.Ter12="),
        ("p.Sec12Sec", "p.Sec12="),
        ("p.Pyl12Pyl", "p.Pyl12="),
        ("p.Gly12Gly", "p.Gly12="),
        ("p.G12G", "p.G12="),
        ("p.(Gly12Gly)", "p.(Gly12=)"),
        ("c.7-2_6+2del", "c.6+2_7-2del"),
        ("c.(7-3_6+4dup)", "c.(6+4_7-3dup)"),
        ("g.23_25invcGt", "g.23_25inv"),
    ] {
        assert!(
            !matches!(hgvs::parse(source).outcome, Outcome::Parsed(_)),
            "{source}"
        );
        assert!(read(source, spelling).departure().is_some());
    }
    assert_eq!(read("c.(100_101)del", "c.(100_101)del").departure(), None);
}

#[test]
fn one_base_inversions_keep_the_point_without_guessing_a_base() {
    for (source, spelling) in [
        ("c.10inv", "c.10inv"),
        ("c.10_10inv", "c.10inv"),
        ("c.(10_10inv)", "c.(10inv)"),
    ] {
        assert!(matches!(hgvs::parse(source).outcome, Outcome::Invalid(_)));
        let Outcome::Parsed(value) = hgvs::parse_loose(source).outcome else {
            panic!("{source}")
        };
        assert_eq!(value.spelling(), spelling);
        assert_eq!(value.hgvs().to_string(), spelling);
    }
}

#[test]
fn reads_leading_plus_on_transcript_positions() {
    for (source, spelling) in [
        ("c.+1799T>A", "c.1799T>A"),
        ("c.(+1799?)", "c.(1799?)"),
        ("c.+1799_+1801del", "c.1799_1801del"),
        ("c.+7_9+2del", "c.7_9+2del"),
        ("c.(1797_1799)_+1801del", "c.(1797_1799)_1801del"),
        ("n.+7_9del", "n.7_9del"),
        ("r.7_+9del", "r.7_9del"),
    ] {
        assert!(
            !matches!(hgvs::parse(source).outcome, Outcome::Parsed(_)),
            "{source}"
        );
        let value = read(source, spelling);
        assert!(value.departure().is_some(), "{source}");
        #[cfg(feature = "serde")]
        assert_eq!(
            serde_json::json!(value.departure()),
            serde_json::json!({"leading_plus": {"sign": "+"}})
        );
    }
}

#[test]
fn refuses_ambiguous_intron_range_ends() {
    let mut failures = Vec::new();
    for source in [
        "c.-28+1_+4del",
        "c.88+1_+100del",
        "c.4+2_+15del",
        "n.4+2_+15del",
        "r.4+2_+15del",
        "c.88+1_+4del",
        "c.4-2_+15dup",
        "c.(4+1_5-1)_+15del",
        "c.(4+1_5)_+15inv",
        "c.(4_5-1)_+15delinsA",
        "NM_123456.2:c.(4+2_+15del)",
        "c.4+2_+15insA",
        "c.4+2_+15A>T",
        "c.4+2_+15=",
        "c.4+2_+15?",
    ] {
        let result = hgvs::parse_loose(source);
        assert_eq!(&*result.source, source);
        if !matches!(result.outcome, Outcome::Invalid(error) if error.code.name() == "hgvs.ambiguous_rewrite.invalid")
        {
            failures.push(source);
        }
    }
    assert!(failures.is_empty(), "expected ambiguity for {failures:?}");
}

#[test]
fn reads_signed_zero_offsets_on_transcript_positions() {
    for (source, spelling, sign) in [
        ("c.1799+0T>A", "c.1799T>A", "+"),
        ("c.1799-0T>A", "c.1799T>A", "-"),
        ("n.7+0_9del", "n.7_9del", "+"),
        ("r.7_9-0del", "r.7_9del", "-"),
        ("c.7-0_9-0del", "c.7_9del", "-"),
    ] {
        assert!(
            !matches!(hgvs::parse(source).outcome, Outcome::Parsed(_)),
            "{source}"
        );
        let value = read(source, spelling);
        assert!(value.departure().is_some(), "{source} with {sign}");
        #[cfg(feature = "serde")]
        assert_eq!(
            serde_json::json!(value.departure()),
            serde_json::json!({"zero_offset": {"sign": sign}})
        );
    }
}

fn check_exact_endpoint(before: &str, base: &str, after: &str) {
    for molecule in ["c", "n", "r"] {
        let spelling = format!("{molecule}.{before}{base}{after}");
        for (position, departure) in [
            (format!("+{base}"), Departure::LeadingPlus { sign: '+' }),
            (format!("{base}+0"), Departure::ZeroOffset { sign: '+' }),
            (format!("{base}-0"), Departure::ZeroOffset { sign: '-' }),
        ] {
            let source = format!("{molecule}.{before}{position}{after}");
            assert!(
                matches!(hgvs::parse(&source).outcome, Outcome::Invalid(_)),
                "{source}"
            );
            assert_eq!(
                read(&source, &spelling).departure(),
                Some(&departure),
                "{source}"
            );
        }
    }
}

#[test]
fn reads_signed_positions_before_unknown_edits() {
    check_exact_endpoint("", "1799", "?");
    check_exact_endpoint("1799_", "1801", "?");
}

#[test]
fn reads_signed_positions_after_uncertain_bounds() {
    check_exact_endpoint("(1797_1799)_", "1801", "del");
    check_exact_endpoint("", "1799", "_(1801_1802)del");
}

#[test]
fn keeps_strict_position_meanings() {
    for text in [
        "c.-1799T>A",
        "c.*1799T>A",
        "c.1799+1T>A",
        "c.1799-1T>A",
        "c.-28-5_-3del",
        "c.88+1_100del",
        "c.88+1_88+4del",
    ] {
        assert_eq!(read(text, text).departure(), None, "{text}");
    }
}
