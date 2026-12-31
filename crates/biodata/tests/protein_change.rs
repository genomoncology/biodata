//! Protein changes read back from their JSON and from bare text, and name a prediction's subject.
use biodata::hgvs::{self, Change, Distance, Extension, ProteinChange, ProteinRange, ProteinSite};
use biodata::{
    Attribution, FiniteNumber, Outcome, Position1, PredictorScore, Residue, SourceGeneRef, Text,
    VariantRef, alteration,
};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

const RESIDUES: [Residue; 5] = [
    Residue::Met,
    Residue::Ala,
    Residue::Gly,
    Residue::Ter,
    Residue::Xaa,
];

#[expect(clippy::unwrap_used, reason = "every tested position is above zero")]
fn site(residue: Residue, position: u32) -> ProteinSite {
    ProteinSite {
        residue,
        position: Position1::new(position).unwrap(),
    }
}

/// Every kind of change over a few sites, residues, sequences and distances, right and wrong.
fn every_kind() -> Vec<ProteinChange> {
    let sites: Vec<_> = RESIDUES
        .into_iter()
        .flat_map(|residue| [1, 2, 3].map(|position| site(residue, position)))
        .collect();
    let ranges: Vec<_> = sites
        .iter()
        .flat_map(|start| {
            std::iter::once(None)
                .chain(sites.iter().cloned().map(Some))
                .map(|end| ProteinRange {
                    start: start.clone(),
                    end,
                })
        })
        .collect();
    let sequences = [
        vec![],
        vec![Residue::Ala],
        vec![Residue::Ter],
        vec![Residue::Ala, Residue::Ter],
        vec![Residue::Ter, Residue::Ala],
    ];
    let mut changes = vec![
        ProteinChange::Same(None),
        ProteinChange::Unknown(None),
        ProteinChange::NoProtein,
    ];
    for range in &ranges {
        changes.push(ProteinChange::Deletion(range.clone()));
        changes.push(ProteinChange::Duplication(range.clone()));
        changes.push(ProteinChange::Same(Some(range.clone())));
        for inserted in &sequences {
            changes.push(ProteinChange::Delins {
                range: range.clone(),
                inserted: inserted.clone(),
            });
            if let Some(before) = &range.end {
                changes.push(ProteinChange::Insertion {
                    after: range.start.clone(),
                    before: before.clone(),
                    inserted: inserted.clone(),
                });
            }
        }
    }
    changes.extend(sites.iter().flat_map(kinds_at_one_site));
    changes
}

fn kinds_at_one_site(site: &ProteinSite) -> Vec<ProteinChange> {
    let distances = [
        Distance::Unknown,
        Distance::Known(0),
        Distance::Known(1),
        Distance::Known(2),
    ];
    let mut changes = Vec::new();
    changes.push(ProteinChange::Unknown(Some(site.clone())));
    for to in RESIDUES {
        changes.push(ProteinChange::Substitution {
            site: site.clone(),
            to,
        });
    }
    for to in std::iter::once(None).chain(RESIDUES.map(Some)) {
        for stop in std::iter::once(None).chain(distances.map(Some)) {
            changes.push(ProteinChange::Frameshift {
                site: site.clone(),
                to,
                stop,
            });
        }
        for distance in distances {
            changes.push(ProteinChange::Extension(Extension::Start {
                site: site.clone(),
                to,
                upstream: distance,
            }));
            if let Some(to) = to {
                changes.push(ProteinChange::Extension(Extension::Stop {
                    site: site.clone(),
                    to,
                    stop: distance,
                }));
            }
        }
    }
    changes
}

/// Whether the change's own name reads back to it.
fn is_named(change: &ProteinChange) -> bool {
    match hgvs::parse(&format!("p.{change}")).outcome {
        Outcome::Parsed(value) => value.change == Change::Protein(change.clone()),
        _ => false,
    }
}

/// Two forms that the reader of everyday names takes and strict HGVS does not.
fn is_everyday(change: &ProteinChange) -> bool {
    let valid = match change {
        ProteinChange::Frameshift { site, to, stop } => {
            site.residue == Residue::Ter
                && *to != Some(Residue::Ter)
                && !matches!(stop, Some(Distance::Known(0 | 1)))
        }
        ProteinChange::Extension(Extension::Start {
            site: start,
            to: Some(_),
            upstream,
        }) => *start == site(Residue::Met, 1) && *upstream != Distance::Known(0),
        _ => false,
    };
    if valid {
        let text = format!("BRAF p.{change}");
        assert!(
            matches!(alteration::parse(&text).outcome, Outcome::Parsed(_)),
            "the everyday reader takes {text}"
        );
    }
    valid
}

#[test]
fn every_kind_of_change_reads_back_exactly_when_a_reader_can_state_it() -> Check {
    let mut accepted = 0;
    for change in every_kind() {
        let wire = serde_json::to_value(&change)?;
        let from_value = serde_json::from_value::<ProteinChange>(wire.clone());
        let from_text = serde_json::from_str::<ProteinChange>(&wire.to_string());
        if is_named(&change) || is_everyday(&change) {
            accepted += 1;
            assert_eq!(from_value?, change, "{wire}");
            assert_eq!(from_text?, change, "{wire}");
        } else {
            assert!(from_value.is_err(), "{change:?} must be refused");
            assert!(from_text.is_err(), "{change:?} must be refused");
        }
        let gene: SourceGeneRef = serde_json::from_value(json!({"label":"SYNTH1"}))?;
        let reference = VariantRef::protein_change(gene, change.clone(), None);
        let wire = json!({"level":"protein","gene":{"label":"SYNTH1"},"change":wire});
        match reference {
            Ok(reference) => {
                assert!(is_named(&change) || is_everyday(&change), "{change:?}");
                assert_eq!(serde_json::to_value(&reference)?, wire);
                assert_eq!(serde_json::from_value::<VariantRef>(wire)?, reference);
            }
            Err(error) => {
                assert!(!is_named(&change) && !is_everyday(&change), "{change:?}");
                assert_eq!(error.code(), "variant.reference.invalid");
                assert!(serde_json::from_value::<VariantRef>(wire).is_err());
            }
        }
    }
    assert!(accepted > 100, "the generated changes include valid ones");
    Ok(())
}

#[test]
fn residues_distances_and_long_sequences_read_back() -> Check {
    for text in [
        "Ala", "Arg", "Asn", "Asp", "Cys", "Gln", "Glu", "Gly", "His", "Ile", "Leu", "Lys", "Met",
        "Phe", "Pro", "Ser", "Thr", "Trp", "Tyr", "Val", "Sec", "Pyl", "Ter", "Asx", "Glx", "Xaa",
    ] {
        let residue: Residue = serde_json::from_value(json!(text))?;
        assert_eq!(serde_json::to_value(residue)?, text);
    }
    for text in ["A", "ala", "*", "X", ""] {
        let error = serde_json::from_value::<Residue>(json!(text)).unwrap_err();
        assert_eq!(error.to_string(), "hgvs.protein_residue.invalid");
    }
    for distance in [
        Distance::Known(1),
        Distance::Known(u32::MAX),
        Distance::Unknown,
    ] {
        let wire = serde_json::to_value(distance)?;
        assert_eq!(serde_json::from_value::<Distance>(wire)?, distance);
    }
    // Longer than any text a reader takes, and still a value.
    let long = ProteinChange::Delins {
        range: site(Residue::Ala, 2).into(),
        inserted: vec![Residue::Gly; 20_000],
    };
    let wire = serde_json::to_value(&long)?;
    assert_eq!(serde_json::from_value::<ProteinChange>(wire)?, long);
    Ok(())
}

#[test]
fn a_refused_change_names_its_fault() {
    let refusal = |wire: Value| {
        serde_json::from_value::<ProteinChange>(wire)
            .unwrap_err()
            .to_string()
    };
    let arg = json!({"residue":"Arg","position":2336});
    assert_eq!(
        refusal(json!({"substitution":{"site":arg,"to":"Arg"}})),
        "hgvs.protein_edit.invalid"
    );
    let reversed = json!({"start":arg,"end":{"residue":"Ala","position":2}});
    for kind in ["deletion", "duplication", "same"] {
        assert_eq!(refusal(json!({kind:reversed})), "hgvs.protein_range.order");
    }
}

#[test]
fn bare_text_reads_as_the_same_change_as_its_hgvs_name() -> Check {
    for (text, canonical) in [
        ("V2L", "Val2Leu"),
        ("M1A", "Met1Ala"),
        ("R2336H", "Arg2336His"),
        ("Arg2336His", "Arg2336His"),
        ("p.Arg2336His", "Arg2336His"),
        ("R97*", "Arg97Ter"),
        ("E746_A750del", "Glu746_Ala750del"),
        ("D770_N771insSVD", "Asp770_Asn771insSerValAsp"),
        ("R97Pfs*23", "Arg97ProfsTer23"),
        ("A2=", "Ala2="),
        ("M1?", "Met1?"),
        ("0", "0"),
    ] {
        let parsed = ProteinChange::parse(text);
        assert_eq!(parsed.source.as_ref(), text);
        let Outcome::Parsed(change) = parsed.outcome else {
            return Err(format!("{text} must parse").into());
        };
        assert_eq!(change.to_string(), canonical);
        let wire = serde_json::to_value(&change)?;
        assert_eq!(serde_json::from_value::<ProteinChange>(wire)?, change);
    }
    // A prediction's parentheses, a reference and an ambiguous X hold more than a change can say.
    for text in [
        "",
        "p.",
        "p.(Arg2336His)",
        "(Arg2336His)",
        "NP_000050.3:p.Arg2336His",
        "R97X",
        "R97R",
        "r2336h",
    ] {
        assert!(
            !matches!(ProteinChange::parse(text).outcome, Outcome::Parsed(_)),
            "{text} must be refused"
        );
    }
    // The same text is refused for the same reason with and without `p.`.
    for text in ["R97X", "R97R", "Arg97[4]", "Trp24=/Cys", "Met1Valext-12"] {
        let refusal = |outcome| match outcome {
            Outcome::Invalid(refusal) => Some(("invalid", refusal.code)),
            Outcome::Unsupported(refusal) => Some(("unsupported", refusal.code)),
            _ => None,
        };
        let bare = refusal(ProteinChange::parse(text).outcome);
        let named = hgvs::parse(&format!("p.{text}")).outcome;
        let named = match named {
            Outcome::Invalid(refusal) => Some(("invalid", refusal.code)),
            Outcome::Unsupported(refusal) => Some(("unsupported", refusal.code)),
            _ => None,
        };
        assert!(bare.is_some(), "{text} must be refused");
        assert_eq!(bare, named, "{text}");
    }
    Ok(())
}

fn change(text: &str) -> Result<ProteinChange, Box<dyn std::error::Error>> {
    match ProteinChange::parse(text).outcome {
        Outcome::Parsed(change) => Ok(change),
        _ => Err(format!("{text} must parse").into()),
    }
}

// Protein and variant pairs from the AlphaMissense README of March 13, 2024 (CC BY 4.0),
// https://storage.googleapis.com/dm_alphamissense/README.pdf. SYNTH1 stands in for the gene,
// which the README does not give. The scores of the BRCA2 rows are synthetic.
#[test]
fn a_prediction_names_its_protein_and_its_change() -> Check {
    let r2336h = json!({"level":"protein","gene":{"label":"BRCA2"},"change":{"substitution":{"site":{"residue":"Arg","position":2336},"to":"His"}}});
    for (gene, protein, text, score) in [
        ("BRCA2", "P51587", "R2336H", 0.5),
        ("BRCA2", "P51587-2", "R2336H", 0.5),
        ("SYNTH1", "Q8NH21", "V2L", 0.2937),
        ("SYNTH1", "A0A024R1R8", "M1A", 0.4673),
    ] {
        let gene: SourceGeneRef = serde_json::from_value(json!({"label":gene}))?;
        let subject = VariantRef::protein_change(gene, change(text)?, None)?;
        assert_eq!(subject.protein_change_value(), Some(&change(text)?));
        assert_eq!((subject.hgvs(), subject.label()), (None, None));
        if text == "R2336H" {
            assert_eq!(serde_json::to_value(&subject)?, r2336h);
        }
        let mut prediction = PredictorScore::new(
            subject,
            Text::new("am_pathogenicity")?,
            FiniteNumber::new(score)?,
            Attribution::new(Text::new("AlphaMissense")?),
        );
        let without = serde_json::to_string(&prediction)?;
        assert!(!without.contains("\"protein\":"), "absent stays unwritten");
        prediction.protein = Some(protein.parse()?);
        let wire = serde_json::to_value(&prediction)?;
        assert_eq!(wire.get("protein"), Some(&json!(protein)));
        assert_eq!(
            serde_json::from_value::<PredictorScore>(wire.clone())?,
            prediction
        );
        assert_eq!(
            serde_json::from_str::<PredictorScore>(&wire.to_string())?,
            prediction
        );
    }
    for protein in ["NP_000050.3", "P51587-0"] {
        let wire = json!({"protein":protein,"subject":r2336h,"method":"am_pathogenicity","score":0.5,"attribution":{"source":"AlphaMissense"}});
        let error = serde_json::from_value::<PredictorScore>(wire).unwrap_err();
        assert_eq!(error.to_string(), "id.uniprot_isoform.invalid");
    }
    Ok(())
}

#[test]
fn a_protein_reference_states_its_change_in_one_place() -> Check {
    let gene: SourceGeneRef = serde_json::from_value(json!({"label":"BRCA2"}))?;
    let labeled =
        VariantRef::protein_change(gene.clone(), change("R2336H")?, Some(Text::new("R2336H")?))?;
    let wire = serde_json::to_value(&labeled)?;
    assert_eq!(wire.get("label"), Some(&json!("R2336H")));
    assert_eq!(serde_json::from_value::<VariantRef>(wire.clone())?, labeled);

    let mut both = wire;
    both["hgvs"] = json!("NP_000050.3:p.Arg2336His");
    for wire in [both, json!({"level":"protein","gene":{"label":"BRCA2"}})] {
        let error = serde_json::from_value::<VariantRef>(wire).unwrap_err();
        assert_eq!(error.to_string(), "variant.reference.invalid");
    }

    // The other two ways to state a protein change are written as before.
    let hgvs = VariantRef::protein_hgvs(gene.clone(), "NP_000050.3:p.Arg2336His".parse()?, None);
    assert_eq!(
        serde_json::to_string(&hgvs)?,
        r#"{"level":"protein","gene":{"label":"BRCA2"},"hgvs":"NP_000050.3:p.Arg2336His"}"#
    );
    let label = VariantRef::protein(gene, Text::new("R2336H")?);
    assert_eq!(
        serde_json::to_string(&label)?,
        r#"{"level":"protein","gene":{"label":"BRCA2"},"label":"R2336H"}"#
    );
    assert_eq!(hgvs.protein_change_value(), None);
    assert_eq!(label.protein_change_value(), None);

    // A change is kept wherever a protein reference may stand.
    let source = VariantRef::source(
        "civic:1".parse()?,
        Text::new("R2336H")?,
        Box::new([labeled.clone()]),
    )?;
    let profile = VariantRef::profile(
        Text::new("1")?,
        Text::new("BRCA2 R2336H")?,
        Box::new([labeled, source]),
    )?;
    let wire = serde_json::to_value(&profile)?;
    assert_eq!(serde_json::from_value::<VariantRef>(wire)?, profile);
    Ok(())
}
