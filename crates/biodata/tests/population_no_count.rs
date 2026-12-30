//! Reasons a population frequency record carries no count, with optional coverage depth.
//!
//! Public gnomAD v4.1 variant counts, filters, `faf95`, and coverage medians (exome coverage
//! release `4.0`; genome coverage release `3.0.1`) were queried from the public gnomAD GraphQL API
//! (<https://gnomad.broadinstitute.org/api>, dataset `gnomad_r4`, CC0-1.0); GRCh38 reference bases
//! were verified from UCSC (<https://api.genome.ucsc.edu/getData/sequence>, `hg38`).

use biodata::{
    Attribution, Build, Error, FiniteNumber, Fraction, NoCountReason, PopulationDataType,
    PopulationFrequency, Sequence, Text, VariantRef, is_delins,
};
use serde_json::{Value, json};

fn gnomad_base(subject: VariantRef, data_type: &str) -> Value {
    json!({
        "subject": subject,
        "build": "GRCh38",
        "dataset": "gnomad",
        "dataset_version": "4.1",
        "data_type": data_type,
        "attribution": {"source": "gnomad"}
    })
}

#[expect(
    clippy::unwrap_used,
    reason = "construct a fixed public variant fixture for tests"
)]
fn braf_v600k() -> VariantRef {
    VariantRef::allele_hgvs("NM_004333.6:c.1798_1799delinsAA".parse().unwrap())
}

#[test]
fn braf_v600k_unlisted_kind_differs_from_not_in_data_set() {
    let mut unlisted = gnomad_base(braf_v600k(), "exomes");
    unlisted["no_count"] = json!("kind_not_in_data_set");

    let mut absent = gnomad_base(braf_v600k(), "exomes");
    absent["no_count"] = json!("not_in_data_set");

    let unlisted_value: PopulationFrequency = serde_json::from_value(unlisted.clone()).unwrap();
    let absent_value: PopulationFrequency = serde_json::from_value(absent.clone()).unwrap();

    assert_ne!(
        unlisted_value, absent_value,
        "BRAF V600K as kind_not_in_data_set must not equal not_in_data_set"
    );
    assert_eq!(
        serde_json::to_value(&unlisted_value).unwrap(),
        unlisted,
        "kind_not_in_data_set survives the JSON round trip"
    );
    assert_eq!(
        serde_json::to_value(&absent_value).unwrap(),
        absent,
        "not_in_data_set survives the JSON round trip"
    );
}

#[test]
fn gnomad_browser_five_cases_round_trip() {
    // 1. Seen allele: BRAF V600E (7-140753336-A-T) in gnomAD 4.1 exomes (CC0-1.0).
    let mut seen = gnomad_base(
        VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap()),
        "exomes",
    );
    seen["allele_count"] = json!(2);
    seen["allele_number"] = json!(1_460_618);
    seen["allele_frequency"] = json!(1.369283412911521e-6);
    seen["homozygote_count"] = json!(0);
    seen["hemizygote_count"] = json!(0);
    seen["median_depth"] = json!(30.0);
    seen["median_depth_release"] = json!("4.0");

    // 2. Count of 0: 7-140753253-G-T in gnomAD 4.1 exomes (AC=0, AN=1,417,298, filter AC0; CC0-1.0).
    let mut zero = gnomad_base(
        VariantRef::allele_hgvs("NC_000007.14:g.140753253G>T".parse().unwrap()),
        "exomes",
    );
    zero["allele_count"] = json!(0);
    zero["allele_number"] = json!(1_417_298);
    zero["allele_frequency"] = json!(0.0);
    zero["filters"] = json!(["AC0"]);

    // 3. No record at a well-read place: 7-140753336-A-C in exomes and 7-140753336-A-T in genomes
    // (genome AN = joint 1,612,922 - exomes 1,460,618 = 152,304; genome median_approx=32 from 3.0.1).
    let mut absent_exome = gnomad_base(
        VariantRef::allele_hgvs("NC_000007.14:g.140753336A>C".parse().unwrap()),
        "exomes",
    );
    absent_exome["allele_number"] = json!(1_460_618);
    absent_exome["no_count"] = json!("not_in_data_set");
    absent_exome["median_depth"] = json!(30.0);
    absent_exome["median_depth_release"] = json!("4.0");

    let mut absent_genome = gnomad_base(
        VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap()),
        "genomes",
    );
    absent_genome["allele_number"] = json!(152_304);
    absent_genome["no_count"] = json!("not_in_data_set");
    absent_genome["median_depth"] = json!(32.0);
    absent_genome["median_depth_release"] = json!("3.0.1");

    // 4. Uncovered place: BRAF intronic site chr7:140754500 (GRCh38 ref T) in exomes.
    let mut uncovered = gnomad_base(
        VariantRef::allele_hgvs("NC_000007.14:g.140754500T>C".parse().unwrap()),
        "exomes",
    );
    uncovered["no_count"] = json!("not_covered");

    // 5. Unlisted kind: BRAF V600K (NM_004333.6:c.1798_1799delinsAA; CC0-1.0).
    let mut unlisted = gnomad_base(braf_v600k(), "exomes");
    unlisted["no_count"] = json!("kind_not_in_data_set");

    for (label, wire) in [
        ("seen", seen),
        ("zero", zero),
        ("absent_exome", absent_exome),
        ("absent_genome", absent_genome),
        ("uncovered", uncovered),
        ("unlisted", unlisted),
    ] {
        let parsed: PopulationFrequency = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(&parsed).unwrap(),
            wire,
            "{label} preserves its exact JSON"
        );
    }
}

#[test]
fn chr1_1668523_exomes_without_coverage_row_is_never_not_covered() {
    // gnomAD 4.1 exomes at chr1:1668523: no coverage row, AN = 1,461,768 (CC0-1.0).
    let subject = VariantRef::allele_hgvs("NC_000001.11:g.1668523A>T".parse().unwrap());
    let mut valid = gnomad_base(subject.clone(), "exomes");
    valid["allele_number"] = json!(1_461_768);
    valid["no_count"] = json!("not_in_data_set");

    let parsed: PopulationFrequency = serde_json::from_value(valid.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(&parsed).unwrap(),
        valid,
        "well-read site with no coverage row records not_in_data_set and allele_number"
    );

    let mut invalid = gnomad_base(subject, "exomes");
    invalid["allele_number"] = json!(1_461_768);
    invalid["no_count"] = json!("not_covered");
    assert!(
        serde_json::from_value::<PopulationFrequency>(invalid).is_err(),
        "not_covered beside allele_number 1,461,768 must be refused"
    );
}

#[test]
fn no_count_refuses_counts_and_frequencies() {
    let nuclear = VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap());
    let mt = VariantRef::allele_hgvs("NC_012920.1:m.1A>G".parse().unwrap());

    for (field, value) in [
        ("allele_count", json!(0)),
        ("allele_frequency", json!(0.0)),
        ("homozygote_count", json!(0)),
        ("hemizygote_count", json!(0)),
        ("heterozygote_count", json!(0)),
        ("faf95", json!(0.0)),
        ("grpmax_group", json!("nfe")),
        ("filters", json!(["AC0"])),
    ] {
        for reason in ["kind_not_in_data_set", "not_covered", "not_in_data_set"] {
            let mut wire = gnomad_base(nuclear.clone(), "exomes");
            wire["no_count"] = json!(reason);
            wire[field] = value.clone();
            assert!(
                serde_json::from_value::<PopulationFrequency>(wire).is_err(),
                "{reason} beside {field} must be refused"
            );
        }
    }

    let mut empty_filters = gnomad_base(nuclear, "exomes");
    empty_filters["no_count"] = json!("not_in_data_set");
    empty_filters["filters"] = json!([]);
    assert!(
        serde_json::from_value::<PopulationFrequency>(empty_filters).is_ok(),
        "empty filters list beside no_count stays accepted"
    );

    for (field, value) in [
        ("homoplasmic_count", json!(0)),
        ("heteroplasmic_count", json!(0)),
        ("homoplasmic_frequency", json!(0.0)),
        ("heteroplasmic_frequency", json!(0.0)),
    ] {
        let mut wire = gnomad_base(mt.clone(), "genomes");
        wire["no_count"] = json!("not_in_data_set");
        wire[field] = value;
        assert!(
            serde_json::from_value::<PopulationFrequency>(wire).is_err(),
            "no_count beside mitochondrial {field} must be refused"
        );
    }
}

#[test]
fn no_count_refuses_conflicting_allele_number_depth_and_words() {
    let nuclear = VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap());

    for an in [0_u64, 1_460_618] {
        let mut wire = gnomad_base(braf_v600k(), "exomes");
        wire["no_count"] = json!("kind_not_in_data_set");
        wire["allele_number"] = json!(an);
        assert!(
            serde_json::from_value::<PopulationFrequency>(wire).is_err(),
            "kind_not_in_data_set beside allele_number {an} must be refused"
        );
    }

    let mut covered_zero = gnomad_base(nuclear.clone(), "exomes");
    covered_zero["no_count"] = json!("not_covered");
    covered_zero["allele_number"] = json!(0);
    assert!(
        serde_json::from_value::<PopulationFrequency>(covered_zero).is_ok(),
        "not_covered beside allele_number 0 is allowed"
    );

    let mut covered_pos = gnomad_base(nuclear.clone(), "exomes");
    covered_pos["no_count"] = json!("not_covered");
    covered_pos["allele_number"] = json!(1);
    assert!(
        serde_json::from_value::<PopulationFrequency>(covered_pos).is_err(),
        "not_covered beside allele_number > 0 must be refused"
    );

    let mut covered_depth = gnomad_base(nuclear.clone(), "exomes");
    covered_depth["no_count"] = json!("not_covered");
    covered_depth["median_depth"] = json!(0.0);
    assert!(
        serde_json::from_value::<PopulationFrequency>(covered_depth).is_err(),
        "not_covered beside median_depth must be refused"
    );

    let mut absent_zero = gnomad_base(nuclear.clone(), "exomes");
    absent_zero["no_count"] = json!("not_in_data_set");
    absent_zero["allele_number"] = json!(0);
    assert!(
        serde_json::from_value::<PopulationFrequency>(absent_zero).is_err(),
        "not_in_data_set beside allele_number 0 must be refused"
    );

    for word in ["seen", "zero", "not_seen", "unknown"] {
        let mut wire = gnomad_base(nuclear.clone(), "exomes");
        wire["no_count"] = json!(word);
        assert!(
            serde_json::from_value::<PopulationFrequency>(wire).is_err(),
            "unknown no_count word {word} must be refused"
        );
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "construct a fixed public attribution fixture for tests"
)]
fn attribution() -> Attribution {
    Attribution::new(Text::new("gnomad").unwrap())
}

#[test]
fn is_delins_identifies_unlisted_gnomad_kinds_using_flank_trimming() {
    let check = |reference: &str, alternate: &str, expected: bool, label: &str| {
        let r: Sequence = reference.parse().unwrap();
        let a: Sequence = alternate.parse().unwrap();
        assert_eq!(
            is_delins(r.as_slice(), a.as_slice()),
            expected,
            "{label}: {reference} -> {alternate}"
        );
    };

    // Unlisted kinds: bases remain on both sides after trimming, and not 1-for-1.
    check("A", "TT", true, "one base replaced by two");
    check("CA", "CTT", true, "padded one base replaced by two");
    check(
        "AC",
        "TT",
        true,
        "BRAF V600K genomic two neighboring bases replaced by two",
    );
    check(
        "GT",
        "AA",
        true,
        "BRAF V600K coding two neighboring bases replaced by two",
    );
    check(
        "CACG",
        "CTTG",
        true,
        "padded two neighboring bases replaced by two",
    );
    check("AC", "T", true, "two bases replaced by one");
    check("AC", "TTT", true, "two bases replaced by three");
    check("ACA", "TCT", true, "three bases with shared middle base");

    // Listed kinds (and unchanged alleles): SNVs, pure insertions, pure deletions.
    check("A", "T", false, "single-base substitution");
    check("CAT", "CTT", false, "padded single-base substitution");
    check(
        "ACG",
        "TCG",
        false,
        "suffix-padded single-base substitution",
    );
    check("A", "AT", false, "padded 1bp insertion");
    check("A", "ATG", false, "padded 2bp insertion");
    check("", "AT", false, "unpadded insertion");
    check("T", "GGT", false, "suffix-padded insertion");
    check("AT", "A", false, "padded 1bp deletion");
    check("ATG", "A", false, "padded 2bp deletion");
    check("AT", "", false, "unpadded deletion");
    let long_del = format!("A{}", "C".repeat(313));
    check(
        &long_del,
        "A",
        false,
        "313-base pure deletion is not a delins",
    );
    check("AC", "AC", false, "unchanged multi-base allele");
    check("", "", false, "empty unchanged allele");
}

#[test]
fn code_constructors_build_seen_record_with_frequency_and_depth() {
    // Seen allele with frequency, top group and faf95: TP53 R175H (17-7675088-C-T) in gnomAD 4.1 exomes (CC0-1.0).
    let tp53 = VariantRef::allele_hgvs("NC_000017.11:g.7675088C>T".parse().unwrap());
    let seen = PopulationFrequency::new(
        tp53,
        Build::GRCh38,
        Text::new("gnomad").unwrap(),
        Text::new("4.1").unwrap(),
        attribution(),
    )
    .with_stratum(Some(PopulationDataType::Exomes), None, None, None)
    .unwrap()
    .with_counts(Some(6), Some(1_461_858), Some(0), Some(0))
    .unwrap()
    .with_frequency(
        Some(Fraction::try_from(4.104365813916263e-6).unwrap()),
        Some(Text::new("nfe").unwrap()),
        Some(Fraction::try_from(1.94e-6).unwrap()),
    )
    .unwrap()
    .with_median_depth(FiniteNumber::new(35.0).unwrap(), Text::new("4.0").unwrap())
    .unwrap();
    assert_eq!(seen.no_count(), None, "seen allele has no no_count reason");
    assert_eq!(
        seen.grpmax_group().map(Text::as_str),
        Some("nfe"),
        "with_frequency sets grpmax_group"
    );
    assert_eq!(
        seen.faf95().map(f64::from),
        Some(1.94e-6),
        "with_frequency sets faf95"
    );
    assert_eq!(
        seen.median_depth().map(FiniteNumber::get),
        Some(35.0),
        "with_median_depth sets median_depth"
    );
    assert_eq!(
        seen.median_depth_release().map(Text::as_str),
        Some("4.0"),
        "with_median_depth sets median_depth_release"
    );
    let wire = serde_json::to_value(&seen).unwrap();
    assert_eq!(
        serde_json::from_value::<PopulationFrequency>(wire).unwrap(),
        seen,
        "code-built seen record round-trips through JSON"
    );
}

#[test]
fn without_count_builds_absent_record_with_genome_depth_release() {
    let absent = PopulationFrequency::without_count(
        VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap()),
        Build::GRCh38,
        Text::new("gnomad").unwrap(),
        Text::new("4.1").unwrap(),
        attribution(),
        NoCountReason::NotInDataSet,
        Some(152_304),
    )
    .unwrap()
    .with_stratum(Some(PopulationDataType::Genomes), None, None, None)
    .unwrap()
    .with_median_depth(
        FiniteNumber::new(32.0).unwrap(),
        Text::new("3.0.1").unwrap(),
    )
    .unwrap();
    assert_eq!(
        absent.no_count(),
        Some(NoCountReason::NotInDataSet),
        "without_count sets no_count"
    );
    assert_eq!(
        absent.allele_number(),
        Some(152_304),
        "without_count sets allele_number"
    );
    assert_eq!(
        absent.median_depth_release().map(Text::as_str),
        Some("3.0.1"),
        "genome depth keeps release 3.0.1"
    );
}

#[test]
fn without_count_refuses_conflicting_allele_numbers() {
    let v600e = VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap());
    let ds = || Text::new("gnomad").unwrap();
    let ver = || Text::new("4.1").unwrap();

    assert_eq!(
        PopulationFrequency::without_count(
            braf_v600k(),
            Build::GRCh38,
            ds(),
            ver(),
            attribution(),
            NoCountReason::KindNotInDataSet,
            Some(100),
        ),
        Err(Error::PopulationNoCountConflict),
        "without_count refuses kind_not_in_data_set beside an allele number"
    );
    assert_eq!(
        PopulationFrequency::without_count(
            v600e.clone(),
            Build::GRCh38,
            ds(),
            ver(),
            attribution(),
            NoCountReason::NotCovered,
            Some(1),
        ),
        Err(Error::PopulationNoCountConflict),
        "without_count refuses not_covered beside allele number > 0"
    );
    assert_eq!(
        PopulationFrequency::without_count(
            v600e,
            Build::GRCh38,
            ds(),
            ver(),
            attribution(),
            NoCountReason::NotInDataSet,
            Some(0),
        ),
        Err(Error::PopulationNoCountConflict),
        "without_count refuses not_in_data_set beside allele number 0"
    );
}

#[test]
fn code_builders_enforce_refusals_after_construction() {
    let v600e = VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap());
    let ds = || Text::new("gnomad").unwrap();
    let ver = || Text::new("4.1").unwrap();

    let uncovered = PopulationFrequency::without_count(
        v600e.clone(),
        Build::GRCh38,
        ds(),
        ver(),
        attribution(),
        NoCountReason::NotCovered,
        Some(0),
    )
    .unwrap();
    assert_eq!(
        uncovered
            .clone()
            .with_median_depth(FiniteNumber::new(10.0).unwrap(), Text::new("4.0").unwrap()),
        Err(Error::PopulationNoCountConflict),
        "with_median_depth refuses not_covered"
    );
    assert_eq!(
        uncovered.clone().with_counts(Some(0), None, None, None),
        Err(Error::PopulationNoCountConflict),
        "with_counts refuses adding a count beside no_count"
    );
    assert_eq!(
        uncovered
            .clone()
            .with_frequency(Some(Fraction::try_from(0.0).unwrap()), None, None),
        Err(Error::PopulationNoCountConflict),
        "with_frequency refuses adding a frequency beside no_count"
    );
    assert_eq!(
        uncovered
            .clone()
            .with_frequency(None, Some(Text::new("nfe").unwrap()), None),
        Err(Error::PopulationNoCountConflict),
        "with_frequency refuses adding grpmax_group beside no_count"
    );
    assert_eq!(
        uncovered
            .clone()
            .with_filters(Box::new([Text::new("AC0").unwrap()])),
        Err(Error::PopulationNoCountConflict),
        "with_filters refuses non-empty filters beside no_count"
    );
    assert!(
        uncovered.with_filters(Box::default()).is_ok(),
        "with_filters accepts an empty filter list beside no_count"
    );

    let base = PopulationFrequency::new(v600e, Build::GRCh38, ds(), ver(), attribution());
    assert_eq!(
        base.clone()
            .with_stratum(None, Some(Text::new("nfe").unwrap()), None, None)
            .unwrap()
            .with_frequency(None, Some(Text::new("afr").unwrap()), None),
        Err(Error::PopulationGrpmaxMisplaced),
        "with_frequency enforces grpmax_group vs ancestry_group"
    );
    assert_eq!(
        base.clone()
            .with_median_depth(FiniteNumber::new(-0.5).unwrap(), Text::new("4.0").unwrap()),
        Err(Error::CountNegative),
        "with_median_depth refuses negative depth"
    );
    assert!(
        base.with_filters(Box::new([Text::new("AC0").unwrap()]))
            .is_ok(),
        "with_filters accepts filters when no_count is absent"
    );
}

#[test]
fn existing_records_keep_value_and_json() {
    let nuclear = VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap());
    let existing = json!({
        "subject": nuclear,
        "build": "GRCh38",
        "dataset": "gnomad",
        "dataset_version": "4.1",
        "data_type": "exomes",
        "allele_count": 2,
        "allele_number": 1_460_618,
        "allele_frequency": 1.369283412911521e-6,
        "attribution": {"source": "gnomad"}
    });
    let parsed: PopulationFrequency = serde_json::from_value(existing.clone()).unwrap();
    assert_eq!(
        parsed.no_count(),
        None,
        "existing record leaves no_count None"
    );
    assert_eq!(
        parsed.median_depth(),
        None,
        "existing record leaves median_depth None"
    );
    assert_eq!(
        parsed.median_depth_release(),
        None,
        "existing record leaves median_depth_release None"
    );
    assert_eq!(
        serde_json::to_value(&parsed).unwrap(),
        existing,
        "existing record serializes to identical JSON"
    );
}

#[test]
fn median_depth_requires_release_and_nonnegative_value() {
    let nuclear = VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap());

    // median_depth and median_depth_release must appear together, using one error code for both.
    let mut depth_without_release = gnomad_base(nuclear.clone(), "genomes");
    depth_without_release["median_depth"] = json!(32.0);
    let depth_err = serde_json::from_value::<PopulationFrequency>(depth_without_release)
        .expect_err("median_depth without median_depth_release must be refused");

    let mut dangling_release = gnomad_base(nuclear.clone(), "genomes");
    dangling_release["median_depth_release"] = json!("3.0.1");
    let release_err = serde_json::from_value::<PopulationFrequency>(dangling_release)
        .expect_err("median_depth_release without median_depth must be refused");

    assert!(
        depth_err
            .to_string()
            .contains("population.median_depth.incomplete"),
        "median_depth without release uses population.median_depth.incomplete: {depth_err}"
    );
    assert!(
        release_err
            .to_string()
            .contains("population.median_depth.incomplete"),
        "release without median_depth uses the same code: {release_err}"
    );

    // Negative median_depth is refused by both parser and schema.
    let mut negative_depth = gnomad_base(nuclear, "genomes");
    negative_depth["median_depth"] = json!(-1.0);
    negative_depth["median_depth_release"] = json!("3.0.1");
    let err = serde_json::from_value::<PopulationFrequency>(negative_depth.clone()).unwrap_err();
    assert!(
        err.to_string().contains("count.negative"),
        "negative median_depth uses count.negative: {err}"
    );
    #[cfg(feature = "schema")]
    {
        let schema = schemars::schema_for!(PopulationFrequency).to_value();
        let validator = jsonschema::validator_for(&schema).unwrap();
        assert!(
            !validator.is_valid(&negative_depth),
            "schema also refuses negative median_depth"
        );
    }
}

#[cfg(feature = "schema")]
#[test]
fn no_count_schema_description_states_order_and_writer_responsibility() {
    let schema = schemars::schema_for!(PopulationFrequency).to_value();
    let description = schema
        .pointer("/properties/no_count/description")
        .and_then(Value::as_str)
        .expect("no_count schema property carries a description");
    let kind_at = description
        .find("`kind_not_in_data_set`")
        .expect("description names kind_not_in_data_set");
    let covered_at = description
        .find("`not_covered`")
        .expect("description names not_covered");
    let absent_at = description
        .find("`not_in_data_set`")
        .expect("description names not_in_data_set");
    assert!(
        kind_at < covered_at && covered_at < absent_at,
        "description states order kind_not_in_data_set before not_covered before not_in_data_set: {description}"
    );
    assert!(
        description.contains("BioData") && description.contains("writer"),
        "description states BioData cannot verify the choice and the writer answers for it: {description}"
    );
}
