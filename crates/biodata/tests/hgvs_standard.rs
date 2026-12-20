//! HGVS Nomenclature 21.1.5 examples, CC0-1.0. See cases/hgvs-standard.
use biodata::{HgvsText, Outcome, hgvs};

#[test]
fn published_examples() -> Result<(), String> {
    let mut failures = Vec::new();
    let rows = include_str!("cases/hgvs-standard/names.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 528, "published example count");
    let mut retained = 0;
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, page, status, reason, _note] = fields.as_slice() else {
            return Err(row.into());
        };
        let result = hgvs::parse(name).outcome;
        match (*status, *reason, result) {
            ("correct" | "preferred_form", "-", Outcome::Parsed(_) | Outcome::Unsupported(_))
            | ("forbidden", "-", Outcome::Invalid(_) | Outcome::Unsupported(_))
            | ("position_only", "-", Outcome::Invalid(_)) => (),
            ("forbidden", why, Outcome::Parsed(_)) if why != "-" && !why.is_empty() => {
                retained += 1
            }
            // Five syntax examples use a seven-digit dummy NP accession.
            // Verify the example edit independently of the bad reference.
            ("syntax_template", "-", Outcome::Invalid(_))
                if name.split_once(':').is_some_and(|(_, edit)| {
                    matches!(
                        hgvs::parse(edit).outcome,
                        Outcome::Parsed(_) | Outcome::Unsupported(_)
                    )
                }) => {}
            (_, _, outcome) => failures.push(format!("{page} {name} {status} {outcome:?}")),
        }
    }
    assert_eq!(retained, 21, "reviewed compatibility cases");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

#[test]
fn published_text_survives_strict_refusal() -> Result<(), Box<dyn std::error::Error>> {
    let name = "NR_132272.1:n.-437A>G";
    assert!(
        matches!(hgvs::parse(name).outcome, Outcome::Invalid(_)),
        "strict reader should refuse {name}"
    );
    assert_eq!(
        name.parse::<HgvsText>()?.as_str(),
        name,
        "preserve the source"
    );
    Ok(())
}

// Synthetic neighbors written for this project, MIT.
#[test]
fn nucleotide_forms() -> Result<(), String> {
    check_neighbors(&[
        (
            "n.(5_6ins8_12inv)",
            "hgvs.inserted_reference.unsupported",
            "n.5_7ins8_12inv",
            "hgvs.base.invalid",
        ),
        (
            "r.5delins8_12",
            "hgvs.inserted_reference.unsupported",
            "r.5delins12_8",
            "hgvs.base.invalid",
        ),
        (
            "c.(2_8{0})",
            "hgvs.copy_number.unsupported",
            "c.2_8{0",
            "hgvs.base.invalid",
        ),
        (
            "g.(2_8|met=)",
            "hgvs.methylation.unsupported",
            "g.2_8|met",
            "hgvs.base.invalid",
        ),
        (
            "n.(3-?_5+?dup)",
            "hgvs.unknown_offset.unsupported",
            "n.3-?2_5+?dup",
            "hgvs.position.invalid",
        ),
        (
            "o.(99_2del)",
            "hgvs.circular_range.unsupported",
            "o.99_2del!",
            "hgvs.position.invalid",
        ),
        (
            "g.(pter_qtersup)",
            "hgvs.telomere.unsupported",
            "g.pter_qtersupp",
            "hgvs.position.invalid",
        ),
        (
            "g.pter_qter[3]",
            "hgvs.repeat.unsupported",
            "g.pter_qter[0]",
            "hgvs.position.invalid",
        ),
        (
            "m.7_8ins2_4inv",
            "hgvs.inserted_reference.unsupported",
            "m.7_8ins2_4inv!",
            "hgvs.base.invalid",
        ),
        (
            "r.7+?del",
            "hgvs.unknown_offset.unsupported",
            "c.-?del",
            "hgvs.position.invalid",
        ),
    ])
}

#[test]
fn terminal_ranges_and_compound_forms() -> Result<(), String> {
    check_neighbors(&[
        (
            "g.7_qterdelinspter_5inv",
            "hgvs.telomere.unsupported",
            "g.7_qterdelinspter_inv",
            "hgvs.position.invalid",
        ),
        (
            "g.pter_3delins[NC_000001.1:g.7_qter]",
            "hgvs.telomere.unsupported",
            "g.pter_3delins[NC_000001.1:g.7_qter",
            "hgvs.position.invalid",
        ),
        (
            "r.(=//4dup)",
            "hgvs.chimeric.unsupported",
            "r.=//4du",
            "hgvs.position.invalid",
        ),
        (
            "c.=/4del",
            "hgvs.mosaic.unsupported",
            "c.=/",
            "hgvs.position.invalid",
        ),
        (
            "r.((1_20)deln[4])",
            "hgvs.deleted_length.unsupported",
            "g.(1_20)delN[0]",
            "input.trailing.invalid",
        ),
        (
            "NM_000001.1:c.2del^NM_000002.1:c.3del",
            "hgvs.alternatives.unsupported",
            "NM_000001.1:c.2del^",
            "input.trailing.invalid",
        ),
    ])
}

#[test]
fn protein_forms() -> Result<(), String> {
    check_neighbors(&[
        (
            "YP_000001.1:p.Ala2Gly",
            "hgvs.protein_reference.unsupported",
            "YP_000001.1:p.Ala2",
            "hgvs.molecule.invalid",
        ),
        (
            "p.(Gly2=/dup)",
            "hgvs.mosaic.unsupported",
            "p.Gly2=/du",
            "input.trailing.invalid",
        ),
        (
            "p.Gly2=//Ala",
            "hgvs.chimeric.unsupported",
            "p.Gly2=//Bad",
            "input.trailing.invalid",
        ),
        (
            "p.(Ala2Ser^Gly)",
            "hgvs.protein_residue_choice.unsupported",
            "p.(Ala2Ser^)",
            "hgvs.molecule.invalid",
        ),
        (
            "p.(Gly2)[7]",
            "hgvs.protein_repeat.unsupported",
            "p.(Gly2)[0]",
            "hgvs.protein_edit.invalid",
        ),
        (
            "p.(Gly2del)(;)(Ala6dup)",
            "hgvs.protein_allele.unsupported",
            "p.(Gly2del)(;)(Ala6du)",
            "input.trailing.invalid",
        ),
        (
            "p.Gly2_Ala3insXaa[4]",
            "hgvs.protein_inserted_count.unsupported",
            "p.Gly2_Ala3insXaa[0]",
            "input.trailing.invalid",
        ),
        (
            "p.(Gly2_Ala3insTer4)",
            "hgvs.protein_inserted_count.unsupported",
            "p.Gly2_Ala3ins*0",
            "input.trailing.invalid",
        ),
    ])
}

fn check_neighbors(cases: &[(&str, &str, &str, &str)]) -> Result<(), String> {
    for &(valid, unsupported, malformed, invalid) in cases {
        let Outcome::Unsupported(error) = hgvs::parse(valid).outcome else {
            return Err(valid.into());
        };
        assert_eq!(error.code.name(), unsupported, "{valid}");
        assert!(
            matches!(hgvs::parse_loose(valid).outcome, Outcome::Unsupported(e) if e==error),
            "loose fallback for {valid}"
        );
        let Outcome::Invalid(error) = hgvs::parse(malformed).outcome else {
            return Err(malformed.into());
        };
        assert_eq!(error.code.name(), invalid, "{malformed}");
    }
    Ok(())
}
