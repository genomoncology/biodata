//! Checked whole chromosome arms, cytoband parts and containment.
use biodata::iscn::Arm;
use biodata::{Chromosome, ChromosomeArm, Cytoband, Error};
use std::collections::HashSet;

type Check = Result<(), Box<dyn std::error::Error>>;

const UCSC_CYTOBAND: &str = include_str!("corpora/ucsc-hg38/cytoBand.txt");

#[test]
fn chromosome_arm_accepts_all_nuclear_autosomes_x_and_y() -> Check {
    let mut seen = HashSet::new();
    for number in 1_u8..=24 {
        let chromosome = Chromosome::new(number).ok_or("nuclear chromosome 1..=24")?;
        for arm in [Arm::P, Arm::Q] {
            let expected = format!("{chromosome}{arm}");
            let from_parts = ChromosomeArm::new(chromosome, arm)?;
            let parsed: ChromosomeArm = expected.parse()?;
            let via_parse = ChromosomeArm::parse(&expected)?;
            assert_eq!(
                from_parts, parsed,
                "typed and parsed arms match: {expected}"
            );
            assert_eq!(via_parse, parsed, "parse and FromStr match: {expected}");
            assert_eq!(
                parsed.chromosome(),
                chromosome,
                "chromosome part: {expected}"
            );
            assert_eq!(parsed.arm(), arm, "arm part: {expected}");
            assert_eq!(parsed.to_string(), expected, "display spelling: {expected}");

            let json = serde_json::to_string(&parsed)?;
            assert_eq!(
                json,
                serde_json::to_string(&expected)?,
                "JSON is the plain text spelling: {expected}"
            );
            assert_eq!(
                serde_json::from_str::<ChromosomeArm>(&json)?,
                parsed,
                "JSON roundtrip preserves arm: {expected}"
            );
            assert!(
                seen.insert(parsed),
                "all 48 nuclear arms are distinct: {expected}"
            );
        }
    }
    assert_eq!(seen.len(), 48, "22 autosomes plus X and Y give 48 arms");
    Ok(())
}

#[test]
fn chromosome_arm_refuses_bands_prefixes_mitochondrial_unknown_and_missing_arm() -> Check {
    let mt = Chromosome::parse("MT")?;
    for arm in [Arm::P, Arm::Q] {
        assert_eq!(
            ChromosomeArm::new(mt, arm),
            Err(Error::ChromosomeArmInvalid),
            "typed constructor refuses mitochondrial chromosome"
        );
    }

    let rejected = [
        // bands
        "7q34", "17p13.1", "Xp21.2", "Yq11.221", // chr prefix
        "chr1p", "chr7q", "chrXp", "chrMTp", // mitochondrial chromosome
        "MTp", "MTq", "Mp", "Mq", // unknown or non-canonical chromosome
        "?p", "?q", "0p", "01p", "+1p", "23p", "24q", "25p", "99q", "Zp", "xp", "yq",
        // missing or invalid arm
        "", "5", "22", "X", "Y", "p", "q", "5r", "5P", "5Q", "5pq", "5p?", "5pter", "5cen",
        // whitespace
        " 5q", "5q ", "5 q",
    ];
    for text in rejected {
        let err = text
            .parse::<ChromosomeArm>()
            .err()
            .ok_or_else(|| format!("expected refusal for {text:?}"))?;
        assert_eq!(
            err,
            Error::ChromosomeArmInvalid,
            "stable refusal code for {text:?}"
        );
        assert_eq!(
            err.code(),
            "chromosome_arm.invalid",
            "stable refusal string for {text:?}"
        );
        assert_eq!(
            err.to_string(),
            "chromosome_arm.invalid",
            "display carries no input text for {text:?}"
        );
        assert!(
            serde_json::from_str::<ChromosomeArm>(&serde_json::to_string(text)?).is_err(),
            "JSON refuses {text:?}"
        );
    }
    for json in ["null", "1", "{}", "[]"] {
        assert!(
            serde_json::from_str::<ChromosomeArm>(json).is_err(),
            "non-string JSON is refused: {json}"
        );
    }
    Ok(())
}

#[test]
fn cytoband_exposes_parts_and_keeps_spelling_and_arm_refusal() -> Check {
    let cases = [
        ("7q34", "7", Arm::Q, "7q", "34"),
        ("17p13.1", "17", Arm::P, "17p", "13.1"),
        ("Xp21.2", "X", Arm::P, "Xp", "21.2"),
        ("Yq11.221", "Y", Arm::Q, "Yq", "11.221"),
        ("4q21.05", "4", Arm::Q, "4q", "21.05"),
        ("12p11.003", "12", Arm::P, "12p", "11.003"),
    ];
    for (text, chr_text, arm, arm_text, digits) in cases {
        let band: Cytoband = text.parse()?;
        let expected_chr = Chromosome::parse(chr_text)?;
        let expected_arm: ChromosomeArm = arm_text.parse()?;
        assert_eq!(band.chromosome(), expected_chr, "chromosome of {text}");
        assert_eq!(band.arm(), arm, "arm of {text}");
        assert_eq!(band.chromosome_arm(), expected_arm, "whole arm of {text}");
        assert_eq!(band.band(), digits, "band digits of {text}");
        assert_eq!(
            format!("{}{}{}", band.chromosome(), band.arm(), band.band()),
            text,
            "parts write the same text: {text}"
        );
        assert_eq!(band.as_str(), text, "as_str unchanged: {text}");
        assert_eq!(
            serde_json::to_string(&band)?,
            serde_json::to_string(text)?,
            "JSON unchanged: {text}"
        );
    }

    for whole_arm in ["1p", "5q", "7q", "Xp", "Yq"] {
        assert_eq!(
            whole_arm.parse::<Cytoband>(),
            Err(Error::CytobandInvalid),
            "Cytoband keeps refusing whole arm {whole_arm}"
        );
    }
    Ok(())
}

#[test]
fn arm_containment_checks_chromosome_and_arm() -> Check {
    let arm_7q: ChromosomeArm = "7q".parse()?;
    let arm_7p: ChromosomeArm = "7p".parse()?;
    let arm_8q: ChromosomeArm = "8q".parse()?;
    let arm_xp: ChromosomeArm = "Xp".parse()?;
    let arm_yq: ChromosomeArm = "Yq".parse()?;

    let band_7q34: Cytoband = "7q34".parse()?;
    let band_7p15: Cytoband = "7p15".parse()?;
    let band_8q24: Cytoband = "8q24".parse()?;
    let band_xp21: Cytoband = "Xp21.2".parse()?;
    let band_yq11: Cytoband = "Yq11.221".parse()?;

    assert!(arm_7q.contains(&band_7q34), "arm contains band on same arm");
    assert!(
        !arm_7q.contains(&band_7p15),
        "arm excludes band on other arm"
    );
    assert!(
        !arm_7p.contains(&band_7q34),
        "short arm excludes long arm band"
    );
    assert!(
        !arm_7q.contains(&band_8q24),
        "arm excludes band on another chromosome"
    );
    assert!(
        !arm_8q.contains(&band_7q34),
        "other chromosome excludes band"
    );
    assert!(arm_xp.contains(&band_xp21), "Xp contains Xp21.2");
    assert!(arm_yq.contains(&band_yq11), "Yq contains Yq11.221");
    assert!(!arm_xp.contains(&band_yq11), "Xp excludes Yq11.221");
    Ok(())
}

#[test]
fn band_containment_compares_sub_band_digits_as_text() -> Check {
    let pairs = [
        // same band
        ("9p21", "9p21", true),
        ("9p21.3", "9p21.3", true),
        ("Yq11.221", "Yq11.221", true),
        // major band and sub-bands
        ("9p21", "9p21.3", true),
        ("9p21", "9p21.31", true),
        ("9p21.3", "9p21", false),
        ("9p21.3", "9p21.31", true),
        ("9p21.31", "9p21.3", false),
        ("9p21.3", "9p21.2", false),
        ("9p21.31", "9p21.32", false),
        // deeper sub-bands
        ("Yq11", "Yq11.221", true),
        ("Yq11.2", "Yq11.22", true),
        ("Yq11.2", "Yq11.221", true),
        ("Yq11.22", "Yq11.221", true),
        ("Yq11.221", "Yq11.22", false),
        // leading zeros compare digit by digit as text
        ("4q21", "4q21.05", true),
        ("4q21", "4q21.5", true),
        ("4q21.5", "4q21.05", false),
        ("4q21.05", "4q21.5", false),
        ("4q21.0", "4q21.05", true),
        ("4q21.05", "4q21.051", true),
        ("4q21.051", "4q21.05", false),
        // different major band, arm, or chromosome
        ("7q31", "7q32", false),
        ("7q31", "7q32.1", false),
        ("7p31", "7q31", false),
        ("7q31", "8q31", false),
    ];
    for (outer_text, inner_text, expected) in pairs {
        let outer: Cytoband = outer_text.parse()?;
        let inner: Cytoband = inner_text.parse()?;
        assert_eq!(
            outer.contains(&inner),
            expected,
            "{outer_text}.contains({inner_text}) should be {expected}"
        );
    }
    Ok(())
}

#[test]
fn ucsc_grch38_cytoband_table_roundtrips_parts_and_lies_on_one_arm() -> Check {
    let mut all_arms = Vec::with_capacity(48);
    for number in 1_u8..=24 {
        let chromosome = Chromosome::new(number).ok_or("nuclear chromosome 1..=24")?;
        all_arms.push(ChromosomeArm::new(chromosome, Arm::P)?);
        all_arms.push(ChromosomeArm::new(chromosome, Arm::Q)?);
    }

    let mut total = 0_usize;
    let mut usable = 0_usize;
    let mut skipped = 0_usize;
    let mut hit_arms = HashSet::new();

    for line in UCSC_CYTOBAND.lines() {
        total += 1;
        let mut columns = line.split('\t');
        let chrom = columns.next().ok_or("missing chrom column")?;
        let _start = columns.next().ok_or("missing start column")?;
        let _end = columns.next().ok_or("missing end column")?;
        let band_col = columns.next().ok_or("missing band column")?;
        let _stain = columns.next().ok_or("missing stain column")?;
        assert!(columns.next().is_none(), "expected 5 tab-separated columns");

        if band_col.is_empty() {
            skipped += 1;
            let stripped = chrom.strip_prefix("chr").unwrap_or(chrom);
            let is_primary_nuclear = Chromosome::parse(stripped).is_ok_and(|c| c.number() <= 24);
            assert!(
                !is_primary_nuclear,
                "primary nuclear chromosome row unexpectedly lacked a band: {line}"
            );
            continue;
        }

        let stripped = chrom
            .strip_prefix("chr")
            .ok_or_else(|| format!("expected chr prefix on {chrom}"))?;
        let full = format!("{stripped}{band_col}");
        let band: Cytoband = full.parse()?;
        assert_eq!(
            format!("{}{}{}", band.chromosome(), band.arm(), band.band()),
            full,
            "parts write back the same text for {full}"
        );
        assert_eq!(
            format!("{}{}", band.chromosome_arm(), band.band()),
            full,
            "arm and band digits write back the same text for {full}"
        );

        let containing: Vec<ChromosomeArm> = all_arms
            .iter()
            .copied()
            .filter(|arm| arm.contains(&band))
            .collect();
        assert_eq!(
            containing,
            vec![band.chromosome_arm()],
            "{full} must lie on exactly one nuclear arm"
        );
        assert!(band.contains(&band), "{full} contains itself");
        hit_arms.insert(band.chromosome_arm());
        usable += 1;
    }

    assert_eq!(total, 1549, "UCSC hg38 cytoBand row count");
    assert_eq!(usable, 862, "UCSC hg38 usable cytoBand count");
    assert_eq!(skipped, 687, "UCSC hg38 skipped rows without a usable band");
    assert_eq!(hit_arms.len(), 48, "all 48 nuclear chromosome arms covered");
    Ok(())
}
