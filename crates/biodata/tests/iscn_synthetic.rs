//! Cases composed from the public grammar without adapting a source example.
use biodata::{Outcome, iscn};

#[test]
fn synthetic_clone_preserves_count_events_and_cells() {
    let source = "49,XY,+8,+14,+18[113]";
    let Outcome::Parsed(value) = iscn::parse(source).outcome else {
        panic!("the grammar-composed clone parses");
    };
    assert_eq!(
        value.to_string(),
        source,
        "canonical rendering preserves the stated clone"
    );
    assert_eq!(value.clones.len(), 1, "the source states one clone");
    let encoded = serde_json::to_value(&value).unwrap();
    assert_eq!(
        encoded["clones"].as_array().unwrap().len(),
        1,
        "the wire preserves the clone count"
    );
    assert_eq!(
        encoded["clones"][0]["events"].as_array().unwrap().len(),
        3,
        "the wire preserves the three written events"
    );
}

#[test]
fn synthetic_clone_refuses_missing_sex_and_trailing_text() {
    for source in ["49,,+8,+14,+18[113]", "49,XY,+8,+14,+18[113] trailing"] {
        assert!(
            !matches!(iscn::parse(source).outcome, Outcome::Parsed(_)),
            "the whole clone must follow the grammar"
        );
    }
}

fn round_trip(source: &str) -> Result<iscn::Karyotype, String> {
    let Outcome::Parsed(value) = iscn::parse(source).outcome else {
        return Err(format!("expected a karyotype for {source}"));
    };
    let rendered = value.to_string();
    assert_eq!(rendered, source, "preserve the written karyotype");
    let Outcome::Parsed(reparsed) = iscn::parse(&rendered).outcome else {
        return Err(format!("could not read rendered {rendered}"));
    };
    assert_eq!(reparsed, value, "{source}");
    Ok(value)
}

#[test]
fn marker_and_ring_labels_are_distinct_from_counts_and_copies() -> Result<(), String> {
    round_trip("52,XY,+13,+mar13,+r13,+3r,+mar4294967295[227]")?;
    let value = round_trip("57,XX,+mar37x4,+r29x2,+5mar[173]")?;
    let events = &value.clones[0].events;
    assert_eq!(
        serde_json::to_string(&events[0]).unwrap(),
        r#"{"sign":"plus","copies":4,"item":{"numbered_marker":37}}"#,
        "marker label and copies"
    );
    assert_eq!(
        serde_json::to_string(&events[1]).unwrap(),
        r#"{"sign":"plus","copies":2,"item":{"numbered_ring":29}}"#,
        "ring label and copies"
    );
    assert_eq!(
        serde_json::to_string(&events[2]).unwrap(),
        r#"{"sign":"plus","prefix_count":{"exact":5},"item":"marker"}"#,
        "counted marker retains its count"
    );
    for source in [
        "51,XY,+5mar37[179]",
        "47,XY,+r0[223]",
        "47,XY,+mar013[223]",
        "47,XY,+r4294967296[223]",
        "51,XY,+5r29[179]",
        "47,XY,+r29(18)(p13q24)[179]",
        "47,XY,+mar37x0[179]",
    ] {
        assert!(
            matches!(iscn::parse(source).outcome, Outcome::Invalid(_)),
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn unnumbered_marker_and_ring_keep_their_wire_forms() -> Result<(), String> {
    let value = round_trip("48,XY,+mar,+r[157]")?;
    let events = &value.clones[0].events;
    assert_eq!(
        serde_json::to_string(&events[0].item).unwrap(),
        r#""marker""#,
        "plain marker retains its tag"
    );
    assert_eq!(
        serde_json::to_string(&events[1].item).unwrap(),
        r#"{"rearrangement":{"kind":"ring","parts":[]}}"#,
        "plain ring remains a rearrangement"
    );
    Ok(())
}

#[test]
fn ring_keeps_both_unknowns_for_a_segment_of_unknown_origin() -> Result<(), String> {
    round_trip("46,XX,dic r(11;?)(p14q23;?)[167]")?;
    round_trip("46,XX,trc r(11;?;9)(p14q23;?;p12q31)[163]")?;
    let value = round_trip("47,XY,+r(18;?)(p13q24;?)[181]")?;
    let iscn::Item::Rearrangement(ring) = &value.clones[0].events[0].item else {
        panic!("expected a structural ring");
    };
    let part = &ring.parts[1];
    assert_eq!(
        part.chromosome,
        iscn::Chromosome::Unknown,
        "segment of unknown origin"
    );
    assert_eq!(part.breakpoints.len(), 1, "segment of unknown origin");
    assert_eq!(
        part.breakpoints[0].site.location,
        iscn::SiteKind::Unknown,
        "segment of unknown origin"
    );
    for source in [
        "47,XY,+r(18)(p13)[181]",
        "47,XY,+r(18)(?)[181]",
        "47,XY,+r(?)(q24)[181]",
    ] {
        assert!(
            matches!(iscn::parse(source).outcome, Outcome::Invalid(_)),
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn clone_references_require_a_predecessor() -> Result<(), String> {
    for term in ["idem", "sl", "sl17", "sdl", "sdl13"] {
        let source = format!("48,{term},+16[191]");
        let Outcome::Invalid(reason) = iscn::parse(&source).outcome else {
            panic!("first clone accepted {term}");
        };
        assert_eq!(reason.code.name(), "iscn.clone_base.invalid", "{term}");
        let span = reason.span.unwrap();
        assert_eq!(
            &source[span.start as usize..span.end as usize],
            term,
            "{term}"
        );
        round_trip(&format!("47,XX,+7[193]/{source}"))?;
    }
    Ok(())
}

#[test]
fn alternatives_distinguish_whole_events_from_bands_and_pairs() -> Result<(), String> {
    let source = "47,XY,+13 or +17[197]";
    let Outcome::Unsupported(reason) = iscn::parse(source).outcome else {
        panic!("expected unsupported whole events");
    };
    assert_eq!(
        reason.code.name(),
        "iscn.alternative.unsupported",
        "whole-event alternative"
    );
    let span = reason.span.unwrap();
    assert_eq!(
        &source[span.start as usize..span.end as usize],
        " or ",
        "{source}"
    );
    round_trip("46,XY,del(17)(q21 or q24)[199]")?;
    for source in [
        "46,XY,del(17)(q21q23 or q24q25)[199]",
        "47,XY,+13 or +17junk[197]",
    ] {
        assert!(
            matches!(iscn::parse(source).outcome, Outcome::Invalid(_)),
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn alteration_shares_structural_events_and_the_alternative_refusal() {
    use biodata::alteration;
    for source in ["+mar37x4", "+r29x2", "r(18;?)(p13q24;?)"] {
        let Outcome::Parsed(value) = alteration::parse(source).outcome else {
            panic!("expected an alteration for {source}");
        };
        assert_eq!(value.to_string(), source, "{source}");
    }
    let Outcome::Unsupported(reason) = alteration::parse("+mar37 or +r29").outcome else {
        panic!("expected unsupported alternative events");
    };
    assert_eq!(
        reason.code.name(),
        "iscn.alternative.unsupported",
        "whole-event alternative"
    );
}

#[test]
fn alternatives_require_complete_events_in_their_own_reader() {
    use biodata::alteration;
    for source in [
        "+13 or +r293 (somatic)",
        "+r293 or +13 ",
        "−19 or +mar317 or +r293",
    ] {
        let Outcome::Unsupported(reason) = alteration::parse(source).outcome else {
            panic!("expected an unsupported alternative for {source}");
        };
        assert_eq!(reason.code.name(), "iscn.alternative.unsupported");
        let span = reason.span.unwrap();
        assert_eq!(span.start as usize, source.find(" or ").unwrap());
        assert_eq!(&source[span.start as usize..span.end as usize], " or ");
    }
    for source in [
        "+mar317 or +r293[211]",
        "+mar317 or +r293,+13",
        "+mar317 or +r293.extra",
        "+mar317 or +r293 (other)",
        "+mar317 or +r293 or nonsense",
    ] {
        assert!(
            matches!(alteration::parse(source).outcome, Outcome::Invalid(_)),
            "{source}"
        );
    }
    for source in [
        "49,XX,+mar317 or +r293 (somatic)",
        "49,XX,+mar317 or +r293 ",
        "49,XX,+mar317 or +r293[211]junk",
    ] {
        assert!(
            matches!(iscn::parse(source).outcome, Outcome::Invalid(_)),
            "{source}"
        );
    }
}

#[test]
fn everyday_spellings_stay_out_of_the_karyotype_reader() {
    use biodata::alteration;
    for event in [
        "t(11;19)(q23; p13.1)",
        "t(6;9)(p21-22;q34)",
        "dup(7)(q34)",
        "t(9;22)(q34;q)",
        "inv(16)(p13q)",
    ] {
        assert!(
            matches!(alteration::parse(event).outcome, Outcome::Parsed(_)),
            "the alteration reader takes {event}"
        );
        let source = format!("46,XY,{event}[5]");
        assert!(
            matches!(iscn::parse(&source).outcome, Outcome::Invalid(_)),
            "the karyotype reader refuses {source}"
        );
    }
    for event in ["t(9;22)", "inv(16)"] {
        assert!(
            matches!(alteration::parse(event).outcome, Outcome::Parsed(_)),
            "the alteration reader takes {event}"
        );
        let source = format!("46,XY,{event}[5]");
        assert!(
            matches!(iscn::parse(&source).outcome, Outcome::Unsupported(_)),
            "the karyotype reader refuses short form {source}"
        );
    }
}
