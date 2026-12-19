//! Fusion names. Synthetic examples, MIT.
use biodata::Outcome;
use biodata::fusion::{self, Separator};

#[test]
fn double_colon_keeps_both_symbols_and_leaves_details_unread() {
    let Outcome::Parsed(value) = fusion::parse("Aa-B::C-D (exon 1::2)").outcome else {
        panic!("expected a valid fusion name");
    };
    assert_eq!(value.separator(), Separator::DoubleColon);
    assert_eq!(value.candidates().len(), 1);
    let (left, right) = &value.candidates()[0];
    assert_eq!((left.as_str(), right.as_str()), ("Aa-B", "C-D"));
    assert_eq!(value.unread(), " (exon 1::2)");
    assert_eq!(fusion::SO_CODE, "SO:0001565");
}

#[test]
fn hyphens_offer_all_valid_splits_and_only_unique_known_pairs_resolve() {
    let Outcome::Parsed(value) = fusion::parse("AAA-BBB-CCC-1(exon 3)").outcome else {
        panic!("expected a valid fusion name");
    };
    assert_eq!(value.separator(), Separator::Hyphen);
    assert_eq!(value.unread(), "(exon 3)");
    let pairs: Vec<_> = value
        .candidates()
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    assert_eq!(pairs, [("AAA", "BBB-CCC-1"), ("AAA-BBB", "CCC-1")]);
    assert_eq!(value.unique_known(|g| g.as_str() == "AAA"), None);
    assert_eq!(
        value.unique_known(|g| matches!(g.as_str(), "AAA-BBB" | "CCC-1")),
        Some(&value.candidates()[1])
    );
    assert_eq!(value.unique_known(|_| true), None);
}

#[test]
fn malformed_or_unsplittable_names_have_stable_refusals() {
    for (text, code) in [
        ("AAA", "fusion.separator.invalid"),
        ("NKX2-1", "fusion.partner.invalid"),
        ("::BBB", "fusion.partner.invalid"),
        ("AAA::", "fusion.partner.invalid"),
        ("-BBB", "fusion.partner.invalid"),
        ("AAA-", "fusion.partner.invalid"),
        ("AAA::BBB::CCC", "fusion.count.invalid"),
    ] {
        let result = fusion::parse(text);
        assert_eq!(&*result.source, text);
        let Outcome::Invalid(reason) = result.outcome else {
            panic!("accepted {text}")
        };
        assert_eq!(reason.code.name(), code, "{text}");
    }
}
