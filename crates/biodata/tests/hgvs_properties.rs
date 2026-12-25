//! Generated canonical HGVS descriptions preserve their spelling and value.
#![allow(
    clippy::indexing_slicing,
    reason = "the generated indices stay inside the four literal DNA bases"
)]
use biodata::{Outcome, alteration, hgvs, iscn};
use proptest::prelude::*;

#[expect(
    clippy::disallowed_methods,
    reason = "the test alone reads its case-count setting"
)]
fn cases() -> u32 {
    std::env::var("HGVS_PROPERTY_CASES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(32)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases()))]
    #[test]
    fn canonical_hgvs_parse_then_format_returns_the_input(
        position in 1u32..100_000,
        from_index in 0usize..4,
        to_offset in 1usize..4,
        accession in prop_oneof![Just("NC_000007.14"), Just("NM_004333.6")],
    ) {
        let bases = ['A', 'C', 'G', 'T'];
        let from = bases[from_index];
        let to = bases[(from_index + to_offset) % bases.len()];
        let molecule = if accession.starts_with("NC_") { 'g' } else { 'c' };
        let input = format!("{accession}:{molecule}.{position}{from}>{to}");
        let Outcome::Parsed(parsed) = hgvs::parse(&input).outcome else {
            prop_assert!(false, "generated canonical HGVS must parse: {input}");
            return Ok(());
        };
        prop_assert_eq!(parsed.to_string(), input);
    }
}

#[test]
fn canonical_hgvs_law_detects_a_broken_renderer() {
    let input = "NC_000007.14:g.1A>T";
    let Outcome::Parsed(parsed) = hgvs::parse(input).outcome else {
        panic!("canonical witness must parse");
    };
    let broken = parsed.to_string().replace("A>T", "A>G");
    assert_ne!(
        broken, input,
        "one changed allele is a minimal counterexample"
    );
}

fn parse_alteration(input: &str) -> Result<alteration::Alteration, TestCaseError> {
    match alteration::parse(input).outcome {
        Outcome::Parsed(value) => Ok(value),
        other => Err(TestCaseError::fail(format!(
            "expected parsed alteration for {input:?}, got {other:?}"
        ))),
    }
}

fn to_json(value: &alteration::Alteration) -> Result<serde_json::Value, TestCaseError> {
    serde_json::to_value(value).map_err(|err| TestCaseError::fail(err.to_string()))
}

const ORIGINS: [&str; 3] = ["", " (somatic)", " (germline)"];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases()))]

    #[test]
    fn everyday_predicted_protein_unknown_coding_and_identity_round_trip(
        pos in 1u32..5000,
        cpos in 1u32..20_000,
        from_aa in 0usize..20,
        to_offset in 1usize..20,
        from_base in 0usize..4,
        to_base_offset in 1usize..4,
        origin_idx in 0usize..3,
    ) {
        let aas = ['A','R','N','D','C','Q','E','G','H','I','L','K','M','F','P','S','T','W','Y','V'];
        let bases = ['A', 'C', 'G', 'T'];
        let a1 = aas[from_aa];
        let a2 = aas[(from_aa + to_offset) % aas.len()];
        let b1 = bases[from_base];
        let b2 = bases[(from_base + to_base_offset) % bases.len()];
        let orig = ORIGINS[origin_idx];

        // Form 1: predicted protein alone, with p., and after a coding change.
        let observed = parse_alteration(&format!("GENE {a1}{pos}{a2}{orig}"))?;
        let predicted = parse_alteration(&format!("GENE ({a1}{pos}{a2}){orig}"))?;
        let with_p = parse_alteration(&format!("GENE p.({a1}{pos}{a2}){orig}"))?;
        prop_assert_ne!(&observed, &predicted);
        prop_assert_eq!(&predicted, &with_p);
        prop_assert_eq!(predicted.to_string(), format!("GENE ({a1}{pos}{a2}){orig}"));
        prop_assert_eq!(&parse_alteration(&predicted.to_string())?, &predicted);
        let obs_json = to_json(&observed)?;
        let pred_json = to_json(&predicted)?;
        prop_assert!(
            obs_json["kind"]["gene"]["change"]["protein"]
                .get("predicted")
                .is_none(),
            "observed protein JSON must omit predicted"
        );
        prop_assert_eq!(
            pred_json["kind"]["gene"]["change"]["protein"]["predicted"].as_bool(),
            Some(true)
        );

        let paired = parse_alteration(&format!("GENE c.{cpos}{b1}>{b2} ({a1}{pos}{a2}){orig}"))?;
        prop_assert_eq!(paired.to_string(), format!("GENE ({a1}{pos}{a2}) c.{cpos}{b1}>{b2}{orig}"));
        prop_assert_eq!(&parse_alteration(&paired.to_string())?, &paired);

        // Form 2: unknown coding change before protein and alone, plus `=` forms.
        let unknown_coding = parse_alteration(&format!("GENE c.? ({a1}{pos}{a2}){orig}"))?;
        prop_assert_eq!(unknown_coding.to_string(), format!("GENE ({a1}{pos}{a2}) c.?{orig}"));
        prop_assert_eq!(&parse_alteration(&unknown_coding.to_string())?, &unknown_coding);

        for text in [
            format!("GENE c.?{orig}"),
            format!("GENE c.={orig}"),
            format!("GENE p.={orig}"),
            format!("GENE p.(=){orig}"),
            format!("GENE (=){orig}"),
            format!("GENE ({a1}{pos}=){orig}"),
        ] {
            let value = parse_alteration(&text)?;
            prop_assert_eq!(&parse_alteration(&value.to_string())?, &value);
        }
        prop_assert_ne!(
            parse_alteration(&format!("GENE p.(=){orig}"))?,
            parse_alteration(&format!("GENE (=){orig}"))?
        );
    }

    #[test]
    fn everyday_predicted_frameshift_del_dup_and_bare_insertion_round_trip(
        pos in 1u32..5000,
        cpos in 1u32..20_000,
        from_aa in 0usize..20,
        to_offset in 1usize..20,
        stop_dist in 2u32..200,
        origin_idx in 0usize..3,
    ) {
        let aas = ['A','R','N','D','C','Q','E','G','H','I','L','K','M','F','P','S','T','W','Y','V'];
        let a1 = aas[from_aa];
        let a2 = aas[(from_aa + to_offset) % aas.len()];
        let next_pos = pos + 1;
        let next_cpos = cpos + 1;
        let orig = ORIGINS[origin_idx];

        // Frameshifts, deletions and duplications in parentheses keep predicted distinct.
        for change in [
            format!("{a1}{pos}fs"),
            format!("{a1}{pos}{a2}fs*{stop_dist}"),
            format!("*{pos}fs"),
            format!("*{pos}{a2}fs*{stop_dist}"),
            format!("{a1}{pos}del"),
            format!("{a1}{pos}_{a2}{next_pos}del"),
            format!("{a1}{pos}dup"),
            format!("{a1}{pos}_{a2}{next_pos}dup"),
        ] {
            let obs = parse_alteration(&format!("GENE {change}{orig}"))?;
            let pred = parse_alteration(&format!("GENE ({change}){orig}"))?;
            prop_assert_ne!(&obs, &pred);
            prop_assert_eq!(pred.to_string(), format!("GENE ({change}){orig}"));
            prop_assert_eq!(&parse_alteration(&pred.to_string())?, &pred);
        }

        // Form 3: insertion without bases beside a protein change.
        let bare_ins = parse_alteration(&format!(
            "GENE c.{cpos}_{next_cpos}ins ({a1}{pos}_{a2}{next_pos}ins{a1}){orig}"
        ))?;
        prop_assert_eq!(
            bare_ins.to_string(),
            format!("GENE ({a1}{pos}_{a2}{next_pos}ins{a1}) c.{cpos}_{next_cpos}ins{orig}")
        );
        prop_assert_eq!(&parse_alteration(&bare_ins.to_string())?, &bare_ins);
        let ins_json = to_json(&bare_ins)?;
        prop_assert!(
            ins_json["kind"]["gene"]["change"]["protein"]["coding"]["body"]["edit"]["edit"]
                ["insertion"]
                .is_null(),
            "bare insertion JSON must encode null bases"
        );
        let bare_alone = format!("GENE c.{cpos}_{next_cpos}ins");
        prop_assert!(
            matches!(alteration::parse(&bare_alone).outcome, Outcome::Invalid(_)),
            "bare insertion alone must stay refused: {bare_alone}"
        );
        let strict_bare = format!("c.{cpos}_{next_cpos}ins");
        prop_assert!(
            matches!(hgvs::parse(&strict_bare).outcome, Outcome::Invalid(_)),
            "strict HGVS must refuse bare insertion: {strict_bare}"
        );
    }

    #[test]
    fn everyday_stop_codon_and_star_allele_forms_round_trip(
        pos in 1u32..5000,
        cpos in 1u32..20_000,
        aa_idx in 0usize..20,
        stop_dist in 2u32..200,
        star1 in 1u16..200,
        star2 in 1u16..200,
        sub1 in 1u16..999,
        sub2 in 1u16..999,
        letter_idx in 0usize..26,
        origin_idx in 0usize..3,
    ) {
        let aas = ['A','R','N','D','C','Q','E','G','H','I','L','K','M','F','P','S','T','W','Y','V'];
        let aa = aas[aa_idx];
        let letter = char::from(b'A' + (letter_idx as u8));
        let orig = ORIGINS[origin_idx];

        // Form 4: frameshift starting at stop codon.
        let fs_short = parse_alteration(&format!("GENE *{pos}fs{orig}"))?;
        prop_assert_eq!(fs_short.to_string(), format!("GENE *{pos}fs{orig}"));
        prop_assert_eq!(&parse_alteration(&fs_short.to_string())?, &fs_short);
        let fs_full = parse_alteration(&format!("GENE *{pos}{aa}fs*{stop_dist}{orig}"))?;
        prop_assert_eq!(fs_full.to_string(), format!("GENE *{pos}{aa}fs*{stop_dist}{orig}"));
        prop_assert_eq!(&parse_alteration(&fs_full.to_string())?, &fs_full);
        let strict_fs = format!("p.*{pos}fs");
        prop_assert!(
            matches!(hgvs::parse(&strict_fs).outcome, Outcome::Invalid(_)),
            "strict HGVS must refuse stop frameshift: {strict_fs}"
        );

        // Form 5: `*<n><letter>` stays refused everywhere (alone, parenthesized, or beside coding).
        for ambiguous in [
            format!("GENE *{pos}{aa}{orig}"),
            format!("GENE (*{pos}{aa}){orig}"),
            format!("GENE c.{cpos}A>T (*{pos}{aa}){orig}"),
            format!("GENE c.{cpos}A>T *{pos}{aa}{orig}"),
            format!("GENE (*{pos}{aa}) c.{cpos}A>T{orig}"),
            format!("GENE *{pos}{aa} c.{cpos}A>T{orig}"),
        ] {
            let Outcome::Invalid(refusal) = alteration::parse(&ambiguous).outcome else {
                prop_assert!(false, "ambiguous star/stop must be refused: {ambiguous}");
                return Ok(());
            };
            prop_assert_eq!(refusal.code.name(), "alteration.star_or_stop.invalid");
            prop_assert!(
                refusal
                    .expected
                    .is_some_and(|msg| msg.contains("*2A allele") && msg.contains("*394Qext*?")),
                "ambiguous star/stop refusal must name clear spellings: {refusal:?}"
            );
        }

        let full_ext = parse_alteration(&format!("GENE *{pos}{aa}ext*?{orig}"))?;
        let ter_ext = parse_alteration(&format!("GENE Ter{pos}{aa}{orig}"))?;
        let p_ext = parse_alteration(&format!("GENE p.*{pos}{aa}{orig}"))?;
        prop_assert_eq!(&ter_ext, &full_ext);
        prop_assert_eq!(&p_ext, &full_ext);
        let pred_ext = parse_alteration(&format!("GENE (*{pos}{aa}ext*?){orig}"))?;
        let p_pred_ext = parse_alteration(&format!("GENE p.(*{pos}{aa}){orig}"))?;
        prop_assert_eq!(&p_pred_ext, &pred_ext);
        let paired_p_ext = parse_alteration(&format!("GENE c.{cpos}A>T p.(*{pos}{aa}){orig}"))?;
        prop_assert_eq!(
            paired_p_ext.to_string(),
            format!("GENE (*{pos}{aa}ext*?) c.{cpos}A>T{orig}")
        );
        prop_assert_eq!(&parse_alteration(&paired_p_ext.to_string())?, &paired_p_ext);
        let strict_ext = format!("p.*{pos}{aa}");
        prop_assert!(
            matches!(hgvs::parse(&strict_ext).outcome, Outcome::Invalid(_)),
            "strict HGVS must refuse stop substitution without ext: {strict_ext}"
        );

        // Star alleles round-trip with optional origin suffixes.
        for star_text in [
            format!("GENE *{star1} allele{orig}"),
            format!("GENE *{star1}{letter} allele{orig}"),
            format!("GENE *{star1}.{sub1:03} allele{orig}"),
            format!("GENE *{star1}/*{star2}{orig}"),
            format!("GENE *{star1}{letter}/*{star2}{letter}{orig}"),
            format!("GENE *{star1}.{sub1:03}/*{star2}.{sub2:03}{orig}"),
        ] {
            let parsed = parse_alteration(&star_text)?;
            prop_assert_eq!(parsed.to_string(), star_text);
            prop_assert_eq!(&parse_alteration(&parsed.to_string())?, &parsed);
        }
    }

    #[test]
    fn everyday_cytogenetic_and_coding_span_forms_round_trip(
        c1 in 1u8..=22,
        c2 in 1u8..=22,
        arm_idx in 0usize..2,
        low in 0u16..500,
        delta in 1u16..500,
        c_first in 1u32..10_000,
        c_delta in 1u32..10_000,
        origin_idx in 0usize..3,
    ) {
        let arm = ['p', 'q'][arm_idx];
        let orig = ORIGINS[origin_idx];

        // Form 6: rearrangements without bands and with an unnamed arm (t and inv only).
        let t_no_bands = parse_alteration(&format!("t({c1};{c2}){orig}"))?;
        prop_assert_eq!(t_no_bands.to_string(), format!("t({c1};{c2}){orig}"));
        prop_assert_eq!(&parse_alteration(&t_no_bands.to_string())?, &t_no_bands);
        let der_t = parse_alteration(&format!("der({c1})t({c1};{c2}){orig}"))?;
        prop_assert_eq!(der_t.to_string(), format!("der({c1})t({c1};{c2}){orig}"));
        prop_assert_eq!(&parse_alteration(&der_t.to_string())?, &der_t);
        let strict_short = format!("46,XY,t({c1};{c2})[5]");
        prop_assert!(
            matches!(iscn::parse(&strict_short).outcome, Outcome::Unsupported(_)),
            "strict ISCN must refuse short form: {strict_short}"
        );

        let inv_no_bands = parse_alteration(&format!("inv({c1}){orig}"))?;
        prop_assert_eq!(inv_no_bands.to_string(), format!("inv({c1}){orig}"));
        prop_assert_eq!(&parse_alteration(&inv_no_bands.to_string())?, &inv_no_bands);

        let t_arm = parse_alteration(&format!("t({c1};{c2})(q34;{arm}){orig}"))?;
        let t_arm_q = parse_alteration(&format!("t({c1};{c2})(q34;{arm}?){orig}"))?;
        prop_assert_eq!(&t_arm, &t_arm_q);
        prop_assert_eq!(t_arm.to_string(), format!("t({c1};{c2})(q34;{arm}?){orig}"));
        prop_assert_eq!(&parse_alteration(&t_arm.to_string())?, &t_arm);
        let strict_arm = format!("46,XY,t({c1};{c2})(q34;{arm})[5]");
        prop_assert!(
            matches!(iscn::parse(&strict_arm).outcome, Outcome::Invalid(_)),
            "strict ISCN must refuse bare arm: {strict_arm}"
        );
        for refused in [
            format!("StrucLoss({c1})({arm})"),
            format!("del({c1})({arm})"),
            format!("del({c1})"),
            format!("fra({c1})"),
        ] {
            prop_assert!(
                !matches!(alteration::parse(&refused).outcome, Outcome::Parsed(_)),
                "non-t/inv omitted or unnamed band must stay refused: {refused}"
            );
        }

        // Form 7: count ranges with spaces around the hyphen.
        let high = low + delta;
        let spaced_count = parse_alteration(&format!("StrucVarCount {low} - {high}{orig}"))?;
        let plain_count = parse_alteration(&format!("StrucVarCount {low}-{high}{orig}"))?;
        prop_assert_eq!(&spaced_count, &plain_count);
        prop_assert_eq!(spaced_count.to_string(), format!("StrucVarCount {low}-{high}{orig}"));
        let reversed_count = format!("StrucVarCount {high} - {low}");
        prop_assert!(
            matches!(alteration::parse(&reversed_count).outcome, Outcome::Invalid(_)),
            "backwards count range must stay refused: {reversed_count}"
        );

        // Form 8: tilde vs hyphen in coding intervals.
        let c_last = c_first + c_delta;
        let tilde_span = parse_alteration(&format!("GENE c.{c_first}~c.{c_last} Mutation{orig}"))?;
        let hyphen_span = parse_alteration(&format!("GENE c.{c_first}-c.{c_last} Mutation{orig}"))?;
        prop_assert_ne!(&tilde_span, &hyphen_span);
        prop_assert_eq!(tilde_span.to_string(), format!("GENE c.{c_first}~c.{c_last} Mutation{orig}"));
        prop_assert_eq!(&parse_alteration(&tilde_span.to_string())?, &tilde_span);
    }

    #[test]
    fn everyday_event_fusion_and_spacing_forms_round_trip(
        seg_idx in 0usize..4,
        dot_major in 1u16..999,
        dot_minor in 1u16..99,
        spaces in 2usize..5,
        origin_idx in 0usize..3,
    ) {
        let seg = ['V', 'D', 'J', 'C'][seg_idx];
        let pad = " ".repeat(spaces);
        let orig = ORIGINS[origin_idx];

        // Form 9: Synonymous equals (=).
        let syn_word = parse_alteration(&format!("GENE Synonymous{orig}"))?;
        let syn_sign = parse_alteration(&format!("GENE (=){orig}"))?;
        prop_assert_eq!(&syn_word, &syn_sign);
        prop_assert_eq!(syn_word.to_string(), format!("GENE (=){orig}"));

        // Form 10: immunoglobulin segment on gene event.
        let with_seg = parse_alteration(&format!("IGH ({seg}) Somatic Hypermutation{orig}"))?;
        let no_seg = parse_alteration(&format!("IGH Somatic Hypermutation{orig}"))?;
        prop_assert_ne!(&with_seg, &no_seg);
        prop_assert_eq!(with_seg.to_string(), format!("IGH ({seg}) Somatic Hypermutation{orig}"));
        prop_assert_eq!(&parse_alteration(&with_seg.to_string())?, &with_seg);

        // Form 11: dot in first gene of a fusion or rearrangement only.
        for category in ["Fusion", "Rearrangement"] {
            let fusion = parse_alteration(&format!("RP{dot_major}.{dot_minor}-ALK {category}{orig}"))?;
            prop_assert_eq!(fusion.to_string(), format!("RP{dot_major}.{dot_minor}-ALK {category}{orig}"));
            prop_assert_eq!(&parse_alteration(&fusion.to_string())?, &fusion);
        }
        let non_fusion = format!("CLDN{dot_major}.{dot_minor}-High Expression");
        prop_assert!(
            matches!(alteration::parse(&non_fusion).outcome, Outcome::Invalid(_)),
            "dotted hyphenated name before Expression must stay refused: {non_fusion}"
        );

        // Form 13: extra ASCII spaces between parts collapse canonically everywhere.
        let multi = parse_alteration(&format!("BRAF{pad}V600E{pad}c.1799T>A{orig}"))?;
        let single = parse_alteration(&format!("BRAF V600E c.1799T>A{orig}"))?;
        prop_assert_eq!(&multi, &single);
        prop_assert_eq!(multi.to_string(), format!("BRAF V600E c.1799T>A{orig}"));
        let multi_expr = parse_alteration(&format!("ERBB2{pad}High{pad}Expression{orig}"))?;
        let single_expr = parse_alteration(&format!("ERBB2 High Expression{orig}"))?;
        prop_assert_eq!(&multi_expr, &single_expr);
        prop_assert_eq!(multi_expr.to_string(), format!("ERBB2 High Expression{orig}"));
        let multi_pos = parse_alteration(&format!("ERBB2{pad}Expression{pad}Positive{orig}"))?;
        let single_pos = parse_alteration(&format!("ERBB2 Positive{orig}"))?;
        prop_assert_eq!(&multi_pos, &single_pos);
        prop_assert!(
            matches!(alteration::parse("BRAF V600E\tc.1799T>A").outcome, Outcome::Invalid(_)),
            "tabs between parts must stay refused"
        );
    }
}

#[test]
fn form_12_ihc_grade_refusals_remain_unchanged() {
    for (input, expected_char) in [
        ("ERBB2 Expression (IHC = 2)", ")"),
        ("ERBB2 Expression (IHC = 0+)", "+"),
    ] {
        let Outcome::Invalid(refusal) = alteration::parse(input).outcome else {
            panic!("{input}: expected invalid");
        };
        assert_eq!(refusal.code.name(), "alteration.score.invalid", "{input}");
        let span = refusal.span.expect("span present");
        assert_eq!(
            &input[span.start as usize..span.end as usize],
            expected_char,
            "{input}"
        );
    }
}
