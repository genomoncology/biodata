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
