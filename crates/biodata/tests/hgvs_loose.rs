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
        "r.41A>G",
        "g.41",
        "p.G7",
        "g.41a>g)",
        "g.41del2ins!",
        "g.41inv1",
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
