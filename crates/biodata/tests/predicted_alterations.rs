//! A coding change the writer marks as predicted never reads as the unqualified change: the
//! alteration reader refuses it with its own code.
use biodata::{Outcome, alteration};

const PAIRS: [(&str, &str); 5] = [
    ("TEST1 c.(42A>G)", "TEST1 c.42A>G"),
    ("TEST1 Promoter (c.(-124C>T))", "TEST1 Promoter (c.-124C>T)"),
    ("TEST1 A1V c.(42A>G)", "TEST1 A1V c.42A>G"),
    ("TEST1 c.(42A>G) A1V", "TEST1 c.42A>G A1V"),
    (
        "TEST1 c.((90_100)_(99_110)del)",
        "TEST1 c.(90_100)_(99_110)del",
    ),
];

#[test]
fn a_predicted_coding_change_is_refused_with_its_own_code() {
    for (predicted, _) in PAIRS {
        let Outcome::Unsupported(refusal) = alteration::parse(predicted).outcome else {
            panic!("{predicted}: a predicted change must not read as a value");
        };
        assert_eq!(
            refusal.code.name(),
            "alteration.predicted.unsupported",
            "{predicted}: the refusal names the predicted form"
        );
    }
}

#[test]
fn the_unqualified_changes_including_an_uncertain_range_still_read() {
    for (_, unqualified) in PAIRS {
        let Outcome::Parsed(value) = alteration::parse(unqualified).outcome else {
            panic!("{unqualified}: the unqualified change reads");
        };
        let rendered = value.to_string();
        let Outcome::Parsed(again) = alteration::parse(&rendered).outcome else {
            panic!("{unqualified}: its rendering {rendered} reads");
        };
        assert_eq!(
            again, value,
            "{unqualified}: renders and reads back unchanged"
        );
    }
}

#[test]
fn predicted_protein_changes_keep_their_mark_and_stay_apart_from_observed() {
    let parse_ok = |text: &str| match alteration::parse(text).outcome {
        Outcome::Parsed(value) => value,
        other => panic!("{text}: expected parsed, got {other:?}"),
    };
    let observed = parse_ok("BRAF V600E");
    let predicted = parse_ok("BRAF (V600E)");
    assert_ne!(
        observed, predicted,
        "predicted never collapses into observed"
    );
    assert_eq!(
        predicted.to_string(),
        "BRAF (V600E)",
        "predicted renders with parentheses"
    );
    assert_eq!(
        parse_ok("BRAF p.(V600E)"),
        predicted,
        "p. prefix is optional for predicted protein changes"
    );
    let paired = parse_ok("BRAF c.1799T>A (V600E) (somatic)");
    assert_eq!(
        paired.to_string(),
        "BRAF (V600E) c.1799T>A (somatic)",
        "paired predicted protein keeps parentheses and origin"
    );
    assert_eq!(
        parse_ok(&paired.to_string()),
        paired,
        "paired predicted protein round-trips"
    );
    let same_protein = parse_ok("BRAF p.(=)");
    assert_eq!(
        same_protein.to_string(),
        "BRAF p.(=)",
        "predicted identity keeps p. prefix to stay distinct from (=) event"
    );
    let synonymous_event = parse_ok("BRAF (=)");
    assert_ne!(
        same_protein, synonymous_event,
        "predicted protein identity differs from synonymous gene event"
    );
    assert_eq!(
        parse_ok(&same_protein.to_string()),
        same_protein,
        "predicted protein identity round-trips"
    );
    for (detail, start, end) in [
        ("FLT3 ITD ((Y599_E604dup))", 10, 11),
        ("FLT3 ITD (p.(Y599_E604dup))", 12, 13),
        ("BRAF ((V600E))", 5, 6),
    ] {
        let Outcome::Unsupported(refusal) = alteration::parse(detail).outcome else {
            panic!("{detail}: parenthesized detail or double parens must be refused");
        };
        assert_eq!(
            refusal.code.name(),
            "alteration.multiplicity.unsupported",
            "{detail}"
        );
        assert_eq!(
            refusal.span.map(|s| (s.start, s.end)),
            Some((start, end)),
            "{detail}"
        );
    }
}
