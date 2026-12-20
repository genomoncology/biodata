//! Synthetic cases written for these readers, licensed under MIT.
use biodata::{Outcome, alteration, hgvs};

#[test]
fn invalid_spellings_identify_the_offending_text() -> Result<(), String> {
    for (text, code, token) in [
        ("g.-8C>T", "hgvs.negative_position.invalid", "-"),
        ("m.(-8_3del)", "hgvs.negative_position.invalid", "-"),
        ("g.(?_-7)_12del", "hgvs.negative_position.invalid", "-"),
        ("o.-7dup", "hgvs.negative_position.invalid", "-"),
        ("n.-6del", "hgvs.negative_position.invalid", "-"),
        (
            "LRG_827:c.92+3A>T",
            "hgvs.lrg_transcript.invalid",
            "LRG_827",
        ),
        (
            "LRG_827(ABC):c.92del",
            "hgvs.lrg_transcript.invalid",
            "LRG_827",
        ),
        (
            "LRG_827p2:c.92del",
            "hgvs.lrg_transcript.invalid",
            "LRG_827p2",
        ),
        ("p.(Met1Serext-8)", "hgvs.start_extension.invalid", "Ser"),
        ("p.M1Sext-?", "hgvs.start_extension.invalid", "S"),
        ("p.Gly38X", "hgvs.single_x.invalid", "X"),
        ("p.Xaa38_A39insXaaX", "hgvs.single_x.invalid", "X"),
        ("p.(G38X)", "hgvs.single_x.invalid", "X"),
        ("p.G38_A39insSerX", "hgvs.single_x.invalid", "X"),
    ] {
        let Outcome::Invalid(error) = hgvs::parse(text).outcome else {
            return Err(text.into());
        };
        assert_eq!(error.code.name(), code, "{text}");
        if token != "X" && !text.starts_with("n.") {
            assert!(
                matches!(hgvs::parse_loose(text).outcome, Outcome::Invalid(e) if e == error),
                "{text}"
            );
        }
        let span = error.span.ok_or(text)?;
        assert_eq!(span.start as usize, text.rfind(token).ok_or(text)?);
        assert_eq!(
            text.get(span.start as usize..span.end as usize),
            Some(token)
        );
    }
    Ok(())
}

#[test]
fn valid_neighbors_and_shorthand_keep_their_meaning() -> Result<(), String> {
    for text in [
        "g.8C>T",
        "m.8delC",
        "o.7_8dupAG",
        "n.6-1del",
        "c.-6del",
        "r.-6del",
        "LRG_827t2:c.92+3A>T",
        "LRG_827:g.92del",
        "p.Met1ext-8",
        "LRG_827(NM_123456.1):c.92del",
        "g.(7_9)_12del",
        "p.Ter38SerextTer8",
        "p.Gly38Xaa",
        "p.(G38Xaa)",
        "p.G38_A39insXaaSer",
        "p.Xaa38Ser",
    ] {
        assert!(
            matches!(hgvs::parse(text).outcome, Outcome::Parsed(_)),
            "{text}"
        );
        assert!(
            matches!(hgvs::parse_loose(text).outcome, Outcome::Parsed(v) if v.departure().is_none()),
            "{text}"
        );
    }
    let Outcome::Parsed(short) = alteration::parse("ABC G38X").outcome else {
        return Err("shorthand".into());
    };
    assert!(
        matches!(alteration::parse("ABC G38Xaa").outcome, Outcome::Parsed(long) if long == short)
    );
    Ok(())
}

#[test]
fn only_a_substitution_can_repair_a_stop() -> Result<(), String> {
    for (text, spelling) in [
        ("p.Gly38X", "p.Gly38Ter"),
        ("p.G38X", "p.G38Ter"),
        ("p.(Gly38X)", "p.(Gly38Ter)"),
        ("p.(G38X)", "p.(G38Ter)"),
        ("XP_123456.1:p.G38X", "XP_123456.1:p.G38Ter"),
    ] {
        let parsed = hgvs::parse_loose(text);
        assert_eq!(&*parsed.source, text);
        let Outcome::Parsed(value) = parsed.outcome else {
            return Err(text.into());
        };
        assert_eq!(value.spelling(), spelling);
        assert!(
            matches!(hgvs::parse(spelling).outcome, Outcome::Parsed(strict) if &strict == value.hgvs())
        );
        assert_eq!(value.departure(), Some(&hgvs::Departure::LegacyStop));
    }
    for text in [
        "p.X38G",
        "p.G38Xfs",
        "p.G38delinsX",
        "p.G38_A39insSerX",
        "p.G38_A39>X",
        "p.G38_A40delGXA",
    ] {
        let Outcome::Invalid(error) = hgvs::parse_loose(text).outcome else {
            return Err(text.into());
        };
        assert_eq!(error.code.name(), "hgvs.ambiguous_rewrite.invalid");
    }
    Ok(())
}

#[test]
fn repairs_cannot_bypass_strict_checks() {
    for text in ["g.-8c>t", "LRG_827:c.92del1", "p.M1Sext-8)"] {
        assert!(
            matches!(hgvs::parse_loose(text).outcome, Outcome::Invalid(_)),
            "{text}"
        );
    }
}
