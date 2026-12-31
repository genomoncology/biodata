//! Evidence criteria with a typed rule and the strength that was changed (ticket 0120).
//!
//! `CLINGEN` holds every spelling in the met and not-met columns of ClinGen's Evidence Repository
//! (`https://erepo.clinicalgenome.org/evrepo/api/classifications/all?format=tabbed`, CC0-1.0,
//! 14,379 rows, read on 2026-12-31). `CA199322` is a public record in it. Unlisted and refused cases are synthetic.
use biodata::{
    AcmgAmp2015CriterionCode, AppliedCriterion, AssertionDetail, Error, EvidenceStrength,
    FrameworkCode, Statement, Term, Text,
};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

const SYSTEM: &str = "acmg_amp_2015_criterion";

const CLINGEN: [&str; 74] = [
    "BA1",
    "BP1",
    "BP1_Strong",
    "BP2",
    "BP2_Strong",
    "BP3",
    "BP4",
    "BP4_Stand Alone",
    "BP4_Strong",
    "BP5",
    "BP5_Stand Alone",
    "BP5_Strong",
    "BP7",
    "BP7_Strong",
    "BS1",
    "BS1_Stand Alone",
    "BS1_Supporting",
    "BS2",
    "BS2_Stand Alone",
    "BS2_Supporting",
    "BS3",
    "BS3_Supporting",
    "BS4",
    "BS4_Supporting",
    "PM1",
    "PM1_Strong",
    "PM1_Supporting",
    "PM2",
    "PM2_Strong",
    "PM2_Supporting",
    "PM3",
    "PM3_Strong",
    "PM3_Supporting",
    "PM3_Very Strong",
    "PM4",
    "PM4_Strong",
    "PM4_Supporting",
    "PM5",
    "PM5_Strong",
    "PM5_Supporting",
    "PM6",
    "PM6_Strong",
    "PM6_Supporting",
    "PM6_Very Strong",
    "PP1",
    "PP1_Moderate",
    "PP1_Strong",
    "PP2",
    "PP2_Moderate",
    "PP3",
    "PP3_Moderate",
    "PP3_Strong",
    "PP4",
    "PP4_Moderate",
    "PP4_Strong",
    "PS1",
    "PS1_Moderate",
    "PS1_Supporting",
    "PS2",
    "PS2_Moderate",
    "PS2_Supporting",
    "PS2_Very Strong",
    "PS3",
    "PS3_Moderate",
    "PS3_Supporting",
    "PS3_Very Strong",
    "PS4",
    "PS4_Moderate",
    "PS4_Supporting",
    "PS4_Very Strong",
    "PVS1",
    "PVS1_Moderate",
    "PVS1_Strong",
    "PVS1_Supporting",
];

const CODES: [&str; 28] = [
    "PVS1", "PS1", "PS2", "PS3", "PS4", "PM1", "PM2", "PM3", "PM4", "PM5", "PM6", "PP1", "PP2",
    "PP3", "PP4", "PP5", "BA1", "BS1", "BS2", "BS3", "BS4", "BP1", "BP2", "BP3", "BP4", "BP5",
    "BP6", "BP7",
];

/// ClinGen's word, BioData's word and its value.
fn strengths() -> [(&'static str, &'static str, EvidenceStrength); 5] {
    [
        ("Stand Alone", "stand_alone", EvidenceStrength::StandAlone),
        ("Very Strong", "very_strong", EvidenceStrength::VeryStrong),
        ("Strong", "strong", EvidenceStrength::Strong),
        ("Moderate", "moderate", EvidenceStrength::Moderate),
        ("Supporting", "supporting", EvidenceStrength::Supporting),
    ]
}

fn coded(code: &str) -> Value {
    json!({"label": code, "codings": [{"system": SYSTEM, "code": code}]})
}

fn rule(code: &str) -> Result<Term, Box<dyn std::error::Error>> {
    Ok(serde_json::from_value(coded(code))?)
}

/// Read one spelling, check its JSON, and check that the JSON reads back as the same value.
fn reads(text: &str, wire: Value) -> Check {
    let read = AppliedCriterion::parse_clingen(text).map_err(|error| format!("{text}: {error}"))?;
    assert_eq!(serde_json::to_value(&read)?, wire, "{text}");
    assert_eq!(
        serde_json::from_value::<AppliedCriterion>(wire.clone())?,
        read,
        "{text}"
    );
    #[cfg(feature = "schema")]
    assert!(schema_accepts(&wire)?, "{text}");
    Ok(())
}

#[cfg(feature = "schema")]
fn schema_accepts(wire: &Value) -> Result<bool, Box<dyn std::error::Error>> {
    let schema = schemars::schema_for!(AppliedCriterion);
    Ok(jsonschema::draft202012::new(schema.as_value())?.is_valid(wire))
}

/// Rust, JSON and the schema refuse the pair for the same reason.
fn refused(rule: Term, strength: EvidenceStrength, error: Error) -> Check {
    let wire = json!({"rule": rule, "strength": strength});
    assert_eq!(
        AppliedCriterion::new(rule, Some(strength)),
        Err(error),
        "{wire}"
    );
    let from_json = serde_json::from_value::<AppliedCriterion>(wire.clone())
        .err()
        .ok_or_else(|| format!("JSON accepted {wire}"))?;
    assert!(from_json.to_string().contains(error.code()), "{from_json}");
    #[cfg(feature = "schema")]
    assert!(!schema_accepts(&wire)?, "schema accepted {wire}");
    Ok(())
}

#[test]
fn every_clingen_spelling_reads_as_a_known_rule_and_strength() -> Check {
    for text in CLINGEN {
        let (code, word) = text
            .split_once('_')
            .map_or((text, None), |(code, word)| (code, Some(word)));
        assert!(CODES.contains(&code), "{text}");
        let mut wire = json!({"rule": coded(code)});
        if let Some(word) = word {
            let (_, name, _) = strengths()
                .into_iter()
                .find(|(clingen, _, _)| *clingen == word)
                .ok_or(text)?;
            wire["strength"] = name.into();
        }
        reads(text, wire)?;
    }
    Ok(())
}

#[test]
fn a_bare_rule_states_no_strength() -> Check {
    let bare = AppliedCriterion::parse_clingen("PM3")?;
    assert_eq!(bare.strength(), None);
    assert_eq!(
        bare.rule().codings.as_ref(),
        [FrameworkCode::AcmgAmp2015Criterion(
            AcmgAmp2015CriterionCode::Pm3
        )]
    );
    let changed = AppliedCriterion::parse_clingen("PM3_Very Strong")?;
    assert_eq!(changed.strength(), Some(&EvidenceStrength::VeryStrong));
    assert_eq!(changed.rule(), bare.rule());
    Ok(())
}

#[test]
fn an_unknown_strength_or_rule_is_kept_word_for_word() -> Check {
    for word in [
        "PointBased",
        "Very",
        "Stand",
        "STRONG",
        "Very_Strong",
        " Strong",
    ] {
        let text = format!("PM3_{word}");
        reads(&text, json!({"rule": coded("PM3"), "strength": word}))?;
        let read = AppliedCriterion::parse_clingen(&text)?;
        assert!(
            read.strength().is_some_and(EvidenceStrength::is_unknown),
            "{text}"
        );
    }
    // Neither part is known, so nothing says that the suffix is a strength.
    reads("ACMG4_X1", json!({"rule": {"label": "ACMG4_X1"}}))?;
    reads("PM7", json!({"rule": {"label": "PM7"}}))?;
    // A known strength marks where an unknown rule ends.
    reads(
        "SBVS1_Strong",
        json!({"rule": {"label": "SBVS1"}, "strength": "strong"}),
    )?;
    reads(
        "ACMG4_X1_Very Strong",
        json!({"rule": {"label": "ACMG4_X1"}, "strength": "very_strong"}),
    )?;
    // Without a known rule no pair is known to contradict.
    reads(
        "OS2_Stand Alone",
        json!({"rule": {"label": "OS2"}, "strength": "stand_alone"}),
    )
}

#[test]
fn a_known_word_kept_as_unknown_becomes_the_known_strength() -> Check {
    for (_, name, strength) in strengths() {
        let made = AppliedCriterion::new(
            Term::new(Text::new("OS2")?),
            Some(EvidenceStrength::Unknown(name.into())),
        )?;
        assert_eq!(made.strength(), Some(&strength));
    }
    assert_eq!(
        AppliedCriterion::parse_clingen("PM3_stand_alone"),
        Err(Error::CriterionStrengthMismatch)
    );
    Ok(())
}

#[test]
fn an_empty_part_is_refused() -> Check {
    for text in ["", "  ", "_", "PM3_", "PM3_ ", "_Strong", "ACMG4_"] {
        assert_eq!(
            AppliedCriterion::parse_clingen(text),
            Err(Error::CriterionPartEmpty),
            "{text:?}"
        );
    }
    assert_eq!(Error::CriterionPartEmpty.code(), "criterion.part.empty");
    for blank in ["", " "] {
        refused(
            rule("PM3")?,
            EvidenceStrength::Unknown(blank.into()),
            Error::CriterionPartEmpty,
        )?;
    }
    Ok(())
}

#[test]
fn only_a_pair_known_to_contradict_is_refused() -> Check {
    assert_eq!(
        Error::CriterionStrengthMismatch.code(),
        "criterion.strength.mismatch"
    );
    for code in CODES {
        for (word, name, strength) in strengths() {
            let forbidden = if code.starts_with('P') {
                EvidenceStrength::StandAlone
            } else {
                EvidenceStrength::VeryStrong
            };
            let text = format!("{code}_{word}");
            if strength == forbidden {
                assert_eq!(
                    AppliedCriterion::parse_clingen(&text),
                    Err(Error::CriterionStrengthMismatch),
                    "{text}"
                );
                refused(rule(code)?, strength, Error::CriterionStrengthMismatch)?;
            } else {
                reads(&text, json!({"rule": coded(code), "strength": name}))?;
            }
        }
    }
    Ok(())
}

#[test]
fn criteria_lists_hold_applied_criteria_and_leave_empty_lists_out() -> Check {
    // CA199322 lists `BS2_Stand Alone, BS1` as met.
    let met = json!([
        {"rule": coded("BS2"), "strength": "stand_alone"},
        {"rule": coded("BS1")}
    ]);
    let not_met = json!([{"rule": coded("PM3"), "strength": "PointBased"}]);
    let bare = json!({
        "subject": {"level": "allele", "id": "CA199322"},
        "proposition": "pathogenicity",
        "classification": {"label": "Benign"},
        "attribution": {"source": "erepo"}
    });
    let statement: Statement = serde_json::from_value(bare.clone())?;
    assert_eq!(serde_json::to_value(&statement)?, bare);
    let mut full = bare;
    full["criteria"] = met.clone();
    full["criteria_not_met"] = not_met.clone();
    let statement: Statement = serde_json::from_value(full.clone())?;
    assert_eq!(serde_json::to_value(&statement)?, full);

    let empty: AssertionDetail = serde_json::from_value(json!({}))?;
    assert_eq!(serde_json::to_value(&empty)?, json!({}));
    let full = json!({"met_criteria": met, "unmet_criteria": not_met});
    let detail: AssertionDetail = serde_json::from_value(full.clone())?;
    assert_eq!(serde_json::to_value(&detail)?, full);

    assert!(serde_json::from_value::<AssertionDetail>(json!({"met_criteria": ["BS1"]})).is_err());
    Ok(())
}
