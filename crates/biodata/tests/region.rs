//! Region distances to exon and intron ends along the transcript.
use biodata::{Position1, Region, RegionKind};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

fn pos(value: u32) -> Result<Position1, biodata::CoordinateError> {
    Position1::new(value)
}

fn round_trip(wire: Value) -> Result<Region, serde_json::Error> {
    let parsed: Region = serde_json::from_value(wire.clone())?;
    let written = serde_json::to_value(parsed)?;
    assert_eq!(written, wire, "written JSON matches input for {wire}");
    let reread: Region = serde_json::from_value(written)?;
    assert_eq!(reread, parsed, "round-tripped Region stays equal");
    Ok(parsed)
}

// Synthetic two-exon, one-intron transcripts of 10 bp per exon and 10 bp intron:
//   + strand: exon 1 = 101..=110, intron 1 = 111..=120, exon 2 = 121..=130
//   - strand: exon 1 = 300..=291 (5'->3'), intron 1 = 290..=281, exon 2 = 280..=271
// Counted along the transcript (5'->3'), each case has the same distances on both strands.
const STRAND_CASES: [(&str, RegionKind, &str, u32, u32, u32, u32); 16] = [
    (
        "plus exon first base (101)",
        RegionKind::Exon,
        "exon",
        1,
        2,
        0,
        9,
    ),
    (
        "minus exon first base (300)",
        RegionKind::Exon,
        "exon",
        1,
        2,
        0,
        9,
    ),
    (
        "plus exon last base (110)",
        RegionKind::Exon,
        "exon",
        1,
        2,
        9,
        0,
    ),
    (
        "minus exon last base (291)",
        RegionKind::Exon,
        "exon",
        1,
        2,
        9,
        0,
    ),
    (
        "plus intron first base (111)",
        RegionKind::Intron,
        "intron",
        1,
        1,
        1,
        10,
    ),
    (
        "minus intron first base (290)",
        RegionKind::Intron,
        "intron",
        1,
        1,
        1,
        10,
    ),
    (
        "plus intron last base (120)",
        RegionKind::Intron,
        "intron",
        1,
        1,
        10,
        1,
    ),
    (
        "minus intron last base (281)",
        RegionKind::Intron,
        "intron",
        1,
        1,
        10,
        1,
    ),
    (
        "plus exon 3-base deletion (103..=105)",
        RegionKind::Exon,
        "exon",
        1,
        2,
        2,
        5,
    ),
    (
        "minus exon 3-base deletion (298..=296)",
        RegionKind::Exon,
        "exon",
        1,
        2,
        2,
        5,
    ),
    (
        "plus intron 3-base deletion (113..=115)",
        RegionKind::Intron,
        "intron",
        1,
        1,
        3,
        6,
    ),
    (
        "minus intron 3-base deletion (288..=286)",
        RegionKind::Intron,
        "intron",
        1,
        1,
        3,
        6,
    ),
    (
        "plus exon insertion (104_105insA)",
        RegionKind::Exon,
        "exon",
        1,
        2,
        4,
        6,
    ),
    (
        "minus exon insertion (297_296insT)",
        RegionKind::Exon,
        "exon",
        1,
        2,
        4,
        6,
    ),
    (
        "plus intron insertion (111_112insA)",
        RegionKind::Intron,
        "intron",
        1,
        1,
        2,
        10,
    ),
    (
        "minus intron insertion (290_289insT)",
        RegionKind::Intron,
        "intron",
        1,
        1,
        2,
        10,
    ),
];

#[test]
fn exon_last_base_is_zero_and_next_intron_base_is_one() -> Check {
    // BRCA2 NM_000059.4 (+ strand): exon 13 is 70 bp (chr13:32346827..=32346896),
    // intron 13 is 7,964 bp (chr13:32346897..=32354860).
    let exon_end = round_trip(json!({
        "kind": "exon",
        "number": 13,
        "total": 27,
        "bases_to_start": 69,
        "bases_to_end": 0
    }))?;
    let intron_start = round_trip(json!({
        "kind": "intron",
        "number": 13,
        "total": 26,
        "bases_to_start": 1,
        "bases_to_end": 7964
    }))?;
    assert_eq!(
        exon_end,
        Region::new(RegionKind::Exon, pos(13)?, pos(27)?)
            .expect("valid exon")
            .with_distances(Some(69), Some(0))
            .expect("exon allows 0")
    );
    assert_eq!(exon_end.bases_to_start(), Some(69));
    assert_eq!(exon_end.bases_to_end(), Some(0));
    assert_eq!(
        intron_start,
        Region::new(RegionKind::Intron, pos(13)?, pos(26)?)
            .expect("valid intron")
            .with_distances(Some(1), Some(7964))
            .expect("intron allows 1")
    );
    assert_eq!(intron_start.bases_to_start(), Some(1));
    assert_eq!(intron_start.bases_to_end(), Some(7964));
    Ok(())
}

#[test]
fn exon_intron_ends_deletions_and_insertions_round_trip_on_both_strands() -> Check {
    for (label, kind, kind_wire, number, total, to_start, to_end) in STRAND_CASES {
        let built = Region::new(kind, pos(number)?, pos(total)?)
            .expect("valid region")
            .with_distances(Some(to_start), Some(to_end))
            .expect("valid distances");
        let wire = json!({
            "kind": kind_wire,
            "number": number,
            "total": total,
            "bases_to_start": to_start,
            "bases_to_end": to_end
        });
        let parsed = round_trip(wire)?;
        assert_eq!(parsed, built, "{label}");
        assert_eq!(parsed.bases_to_start(), Some(to_start), "{label}");
        assert_eq!(parsed.bases_to_end(), Some(to_end), "{label}");
    }
    Ok(())
}

#[test]
fn region_without_distances_keeps_existing_value_and_json() -> Check {
    let wire = json!({"kind": "exon", "number": 6, "total": 7});
    let expected = Region::new(RegionKind::Exon, pos(6)?, pos(7)?).expect("valid region");
    assert_eq!(expected.bases_to_start(), None);
    assert_eq!(expected.bases_to_end(), None);
    let parsed = round_trip(wire.clone())?;
    assert_eq!(parsed, expected);
    assert_eq!(serde_json::to_value(expected)?, wire);
    Ok(())
}

#[test]
fn distances_are_independently_optional() -> Check {
    let start_only =
        round_trip(json!({"kind": "exon", "number": 2, "total": 27, "bases_to_start": 41}))?;
    assert_eq!(start_only.bases_to_start(), Some(41));
    assert_eq!(start_only.bases_to_end(), None);

    let end_only =
        round_trip(json!({"kind": "intron", "number": 2, "total": 26, "bases_to_end": 7}))?;
    assert_eq!(end_only.bases_to_start(), None);
    assert_eq!(end_only.bases_to_end(), Some(7));

    let explicit_null: Region = serde_json::from_value(json!({
        "kind": "exon",
        "number": 6,
        "total": 7,
        "bases_to_start": null,
        "bases_to_end": null
    }))?;
    assert_eq!(
        explicit_null,
        Region::new(RegionKind::Exon, pos(6)?, pos(7)?).expect("valid")
    );
    assert_eq!(
        serde_json::to_value(explicit_null)?,
        json!({"kind": "exon", "number": 6, "total": 7})
    );
    Ok(())
}

#[test]
fn impossible_distances_are_refused() -> Check {
    let intron = Region::new(RegionKind::Intron, pos(2)?, pos(26)?).expect("valid intron");
    assert_eq!(intron.with_distances(Some(0), None), None);
    assert_eq!(intron.with_distances(None, Some(0)), None);
    assert_eq!(intron.with_distances(Some(0), Some(7)), None);
    assert_eq!(intron.with_distances(Some(2543), Some(0)), None);

    for wire in [
        json!({"kind": "exon", "number": 1, "total": 2, "bases_to_start": -1}),
        json!({"kind": "exon", "number": 1, "total": 2, "bases_to_end": -1}),
        json!({"kind": "intron", "number": 1, "total": 2, "bases_to_start": -1}),
        json!({"kind": "intron", "number": 1, "total": 2, "bases_to_end": -1}),
    ] {
        assert!(
            serde_json::from_value::<Region>(wire.clone()).is_err(),
            "negative distance must be refused: {wire}"
        );
    }
    for wire in [
        json!({"kind": "intron", "number": 2, "total": 26, "bases_to_start": 0}),
        json!({"kind": "intron", "number": 2, "total": 26, "bases_to_end": 0}),
        json!({"kind": "intron", "number": 2, "total": 26, "bases_to_start": 0, "bases_to_end": 7}),
        json!({"kind": "intron", "number": 2, "total": 26, "bases_to_start": 2543, "bases_to_end": 0}),
    ] {
        let error = serde_json::from_value::<Region>(wire.clone())
            .expect_err("zero in an intron must be refused");
        assert!(
            error.to_string().contains("transcript.region.distance"),
            "expected transcript.region.distance for {wire}, got: {error}"
        );
    }
    let bad_number = serde_json::from_value::<Region>(json!({
        "kind": "exon",
        "number": 3,
        "total": 2
    }))
    .expect_err("number beyond total must still be refused");
    assert!(
        bad_number.to_string().contains("transcript.region.number"),
        "expected transcript.region.number, got: {bad_number}"
    );
    Ok(())
}

#[test]
fn real_variants_match_exon_and_intron_end_distances() -> Check {
    // 1. BRCA2 NM_000059.4:c.7007G>A (+ strand, exon 13/27, chr13:32346827..=32346896, len 70).
    let brca2_exon = round_trip(json!({
        "kind": "exon",
        "number": 13,
        "total": 27,
        "bases_to_start": 69,
        "bases_to_end": 0
    }))?;
    assert_eq!(brca2_exon.bases_to_end(), Some(0));

    // 2. BRCA2 NM_000059.4:c.68-7T>A (+ strand, intron 2/26, chr13:32316528..=32319076, len 2549).
    let brca2_intron = round_trip(json!({
        "kind": "intron",
        "number": 2,
        "total": 26,
        "bases_to_start": 2543,
        "bases_to_end": 7
    }))?;
    assert_eq!(brca2_intron.bases_to_start(), Some(2543));
    assert_eq!(brca2_intron.bases_to_end(), Some(7));

    // 3. BRCA1 NM_007294.4:c.68_69del (- strand, exon 2/23, chr17:43124017..=43124115, len 99;
    //    deleted bases chr17:43124029 (5'-most) and chr17:43124028 (3'-most)).
    let brca1_del = round_trip(json!({
        "kind": "exon",
        "number": 2,
        "total": 23,
        "bases_to_start": 86,
        "bases_to_end": 11
    }))?;
    assert_eq!(brca1_del.bases_to_start(), Some(86));
    assert_eq!(brca1_del.bases_to_end(), Some(11));
    Ok(())
}

#[test]
fn duplication_counts_from_3prime_hgvs_bases() -> Check {
    // BRCA1 NM_007294.4:c.5266dup (exon 19/23, 84 bp): placed as far 3' as HGVS puts it -> 72 and 11.
    let wire = json!({
        "kind": "exon",
        "number": 19,
        "total": 23,
        "bases_to_start": 72,
        "bases_to_end": 11
    });
    let parsed = round_trip(wire)?;
    let built = Region::new(RegionKind::Exon, pos(19)?, pos(23)?)
        .expect("valid exon")
        .with_distances(Some(72), Some(11))
        .expect("valid exon distances");
    assert_eq!(parsed, built, "duplication distances match constructor");
    assert_eq!(parsed.bases_to_start(), Some(72), "bases_to_start is 72");
    assert_eq!(parsed.bases_to_end(), Some(11), "bases_to_end is 11");
    Ok(())
}

#[test]
fn border_insertion_omits_neighbor_outside_region() -> Check {
    // BRCA2 NM_000059.4:c.7007_7007+1insA lies on the exon 13 / intron 13 border.
    // In exon 13: the neighbor farther from the start lies in intron 13, so bases_to_start is left out.
    let in_exon = round_trip(json!({
        "kind": "exon",
        "number": 13,
        "total": 27,
        "bases_to_end": 0
    }))?;
    assert_eq!(
        in_exon.bases_to_start(),
        None,
        "exon border insertion omits bases_to_start"
    );
    assert_eq!(
        in_exon.bases_to_end(),
        Some(0),
        "exon border insertion has bases_to_end 0"
    );
    assert_eq!(
        in_exon,
        Region::new(RegionKind::Exon, pos(13)?, pos(27)?)
            .expect("valid exon")
            .with_distances(None, Some(0))
            .expect("valid exon distance"),
        "exon border insertion matches constructor"
    );

    // In intron 13: the neighbor farther from the end lies in exon 13, so bases_to_end is left out.
    let in_intron = round_trip(json!({
        "kind": "intron",
        "number": 13,
        "total": 26,
        "bases_to_start": 1
    }))?;
    assert_eq!(
        in_intron.bases_to_start(),
        Some(1),
        "intron border insertion has bases_to_start 1"
    );
    assert_eq!(
        in_intron.bases_to_end(),
        None,
        "intron border insertion omits bases_to_end"
    );
    assert_eq!(
        in_intron,
        Region::new(RegionKind::Intron, pos(13)?, pos(26)?)
            .expect("valid intron")
            .with_distances(Some(1), None)
            .expect("valid intron distance"),
        "intron border insertion matches constructor"
    );
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn region_schema_keeps_distances_optional_nonnegative_and_documented() -> Check {
    let schema = schemars::schema_for!(Region).to_value();
    let validator = jsonschema::validator_for(&schema)?;
    for valid in [
        json!({"kind": "exon", "number": 6, "total": 7}),
        json!({"kind": "exon", "number": 13, "total": 27, "bases_to_start": 69, "bases_to_end": 0}),
        json!({"kind": "intron", "number": 2, "total": 26, "bases_to_start": 2543, "bases_to_end": 7}),
        json!({"kind": "exon", "number": 1, "total": 2, "bases_to_start": null}),
    ] {
        assert!(validator.is_valid(&valid), "schema should accept {valid}");
    }
    for invalid in [
        json!({"kind": "exon", "number": 1, "total": 2, "bases_to_start": -1}),
        json!({"kind": "exon", "number": 1, "total": 2, "bases_to_end": -1}),
        json!({"kind": "exon", "number": 1, "total": 2, "bases_to_start": "0"}),
        json!({"kind": "exon", "number": 1, "total": 2, "extra": 1}),
    ] {
        assert!(
            !validator.is_valid(&invalid),
            "schema should refuse {invalid}"
        );
    }
    for field in ["bases_to_start", "bases_to_end"] {
        let description = schema["properties"][field]["description"]
            .as_str()
            .expect("field has description");
        assert!(
            description.contains('0'),
            "{field} description states exon rule"
        );
        assert!(
            description.contains('1'),
            "{field} description states intron rule"
        );
        assert!(
            description.contains("insertion"),
            "{field} description states insertion rule"
        );
        assert!(
            description.contains("A duplication or a repeat counts from the bases that its name gives, placed as far 3' as HGVS puts it."),
            "{field} description states duplication/repeat rule"
        );
        assert!(
            description.contains("An insertion's neighbor that lies outside the region isn't counted, and that field is left out."),
            "{field} description states border insertion rule"
        );
    }
    Ok(())
}
