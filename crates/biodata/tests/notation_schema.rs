//! Synthetic notation examples obey the public schemas when serialized.
#![cfg(feature = "schema")]

use biodata::hgvs::{Anchor, PositionAnchor};
use biodata::{Outcome, Parsed, Position1, alteration, hgvs, iscn};
use schemars::JsonSchema;
use serde::Serialize;

#[expect(
    clippy::unwrap_used,
    reason = "invalid schemas or example values fail the test"
)]
fn assert_serialized<T: JsonSchema + Serialize>(
    examples: impl IntoIterator<Item = (&'static str, T)>,
) {
    let validator = jsonschema::validator_for(&schemars::schema_for!(T).to_value()).unwrap();
    let mut differences = Vec::new();
    for (source, example) in examples {
        let wire = serde_json::to_value(&example).unwrap();
        let errors: Vec<_> = validator
            .iter_errors(&wire)
            .map(|error| error.to_string())
            .collect();
        if !errors.is_empty() {
            differences.push(format!(
                "{source} serialized as {wire}: {}",
                errors.join("; ")
            ));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[expect(
    clippy::panic,
    reason = "a rejected example fails the test with its input"
)]
fn assert_parsed<T: JsonSchema + Serialize>(
    inputs: &[&'static str],
    parse: impl Fn(&str) -> Parsed<T>,
) {
    assert_serialized(inputs.iter().map(|&text| {
        let Outcome::Parsed(value) = parse(text).outcome else {
            panic!("{text} must parse");
        };
        (text, value)
    }));
}

#[test]
fn hgvs_schema_accepts_nucleotide_edits_and_protein_identities() {
    assert_parsed(
        &[
            "c.7+1_7+2delAC",
            "c.(7_8insAC)",
            "r.*1a>u",
            "g.(7_8)inv",
            "p.=",
            "p.Ala2=",
            "p.Ala2_Gly3=",
        ],
        hgvs::parse,
    );
}

#[test]
fn iscn_schema_accepts_clones_and_rearrangements() {
    assert_parsed(
        &["49,XY,+8,+14,+18[113]", "46,XX,t(3;7)(q21;p22)"],
        iscn::parse,
    );
}

#[test]
fn alteration_schema_accepts_gene_cytogenetic_and_score_records() {
    assert_parsed(
        &[
            "GENE Exon 2 Activating Mutation",
            "StrucLoss(13)(q21q31)",
            "HER2 Expression (IHC >= 2+)",
        ],
        alteration::parse,
    );
}

#[test]
#[expect(clippy::unwrap_used, reason = "the synthetic position must be valid")]
fn position_anchor_schema_accepts_each_serialized_form() {
    let one = Position1::new(1).unwrap();
    assert_serialized([
        (
            "coding",
            PositionAnchor::Transcript(Anchor::Coding { position: one }),
        ),
        (
            "noncoding",
            PositionAnchor::Transcript(Anchor::Noncoding { position: one }),
        ),
        (
            "transcript upstream",
            PositionAnchor::Transcript(Anchor::Upstream { distance: one }),
        ),
        (
            "transcript downstream",
            PositionAnchor::Transcript(Anchor::Downstream { distance: one }),
        ),
        ("absolute", PositionAnchor::Absolute(one)),
        ("RNA", PositionAnchor::Rna(one)),
        ("upstream", PositionAnchor::Upstream(one)),
        ("RNA upstream", PositionAnchor::RnaUpstream(one)),
        ("downstream", PositionAnchor::Downstream(one)),
        ("RNA downstream", PositionAnchor::RnaDownstream(one)),
        ("unknown", PositionAnchor::Unknown),
    ]);
}
