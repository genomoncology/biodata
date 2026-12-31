//! HGVS variant descriptions: an optional reference, then a change.

pub(crate) mod nucleotide;
pub(crate) mod protein;

mod loose;
mod unsupported;
pub use loose::{Departure, LengthCheck, LooseHgvs, parse_loose};

mod nucleotide_value;
pub use nucleotide::{
    Anchor, Bound, Location, Molecule, NaBody, NaChange, NaCode, NaEdit, Position, PositionAnchor,
    Whole,
};
pub use nucleotide_value::{Nucleotide, Nucleotides, RnaBase};
pub use protein::{
    Distance, Extension, ProteinChange, ProteinCode, ProteinRange, ProteinRangeError, ProteinSite,
};

use crate::outcome::{Outcome, Parsed, Refusal, RefusalCode, Span};
use crate::parse::{Expect, Input, Result, step};
use crate::value::{Accession, GeneSymbol, accession, gene_symbol_prefix};
use std::fmt;
use winnow::combinator::{alt, cut_err, delimited, opt};
use winnow::{LocatingSlice, Parser, Stateful};

/// Parses one HGVS description.
pub fn parse(text: &str) -> Parsed<Hgvs> {
    Parsed {
        source: text.into(),
        outcome: strict_value(text),
    }
}

fn input(text: &str) -> crate::parse::Input<'_> {
    Stateful {
        input: LocatingSlice::new(text),
        state: Default::default(),
    }
}

fn grammar_value(text: &str) -> Outcome<Hgvs> {
    let outcome = crate::parse::value(text, hgvs);
    // Alteration shorthand shares the edit parsers, but not these refusals.
    if let Outcome::Invalid(_) = outcome
        && let Some(code) = unsupported::recognize(text)
    {
        return Outcome::Unsupported(Refusal {
            code,
            span: None,
            expected: None,
        });
    }
    outcome
}

// Check only complete descriptions. Alteration shorthand uses the same edit
// grammar but permits other spellings, including X for an unknown residue.
fn strict_value(text: &str) -> Outcome<Hgvs> {
    let outcome = grammar_value(text);
    if let Outcome::Parsed(value) = &outcome
        && let Some(error) = value.spelling_error(text)
    {
        return Outcome::Invalid(error);
    }
    outcome
}

impl ProteinChange {
    /// Parses one protein change without a reference sequence, such as
    /// `R2336H`, `Arg2336His` or `p.Arg2336His`.
    ///
    /// A predicted change in parentheses is refused, because the change alone
    /// cannot say that it is predicted; [`parse`] reads it.
    pub fn parse(text: &str) -> Parsed<Self> {
        let mut parsed = crate::parse::run(text, |input| {
            opt("p.").parse_next(input)?;
            cut_err(protein::body)
                .context(protein::EDIT)
                .parse_next(input)
        });
        if let Outcome::Parsed(change) = &parsed.outcome {
            if let Some((code, start, end)) = change.spelling_error(text) {
                parsed.outcome = Outcome::Invalid(spelling_refusal(code, start, end));
            }
        } else if let Outcome::Invalid(_) = parsed.outcome
            && let Some(code) = unsupported::protein_form(text.strip_prefix("p.").unwrap_or(text))
        {
            parsed.outcome = Outcome::Unsupported(Refusal {
                code,
                span: None,
                expected: None,
            });
        }
        parsed
    }

    /// Where a complete description departs from strict spelling.
    fn spelling_error(&self, change: &str) -> Option<(HgvsCode, usize, usize)> {
        if let Some(i) = single_x(change) {
            Some((HgvsCode::SingleXInvalid, i, i + 1))
        } else if matches!(self, Self::Extension(Extension::Start { to: Some(_), .. })) {
            let (site_and_to, _) = change.split_once("ext-")?;
            let i = site_and_to.rfind(|c: char| c.is_ascii_digit())? + 1;
            Some((HgvsCode::StartExtensionInvalid, i, site_and_to.len()))
        } else {
            None
        }
    }
}

fn spelling_refusal(code: HgvsCode, start: usize, end: usize) -> Refusal {
    Refusal {
        code: RefusalCode::Hgvs(code),
        span: Some(Span {
            start: start as u32,
            end: end as u32,
        }),
        expected: None,
    }
}

fn single_x(text: &str) -> Option<usize> {
    text.match_indices('X')
        .find_map(|(i, _)| (!text.get(i..)?.starts_with("Xaa")).then_some(i))
}

impl Hgvs {
    fn spelling_error(&self, text: &str) -> Option<Refusal> {
        let change = text.rsplit(':').next()?;
        let offset = text.len() - change.len();
        let (code, start, end) = match &self.change {
            Change::Protein(protein) => {
                let (code, start, end) = protein.spelling_error(change)?;
                (code, offset + start, offset + end)
            }
            Change::Nucleotide(na) if na.molecule == Molecule::Coding => {
                let reference = self.reference.as_ref()?;
                if !reference.missing_lrg_transcript() {
                    return None;
                }
                (HgvsCode::LrgTranscriptInvalid, 0, text.find(['(', ':'])?)
            }
            Change::Nucleotide(na) if na.molecule != Molecule::Rna => {
                // A minus after an anchor is an intronic offset. Only a
                // minus at the beginning of a position is a negative anchor.
                let i = change
                    .as_bytes()
                    .windows(2)
                    .position(|pair| matches!(pair, [b'.' | b'(' | b'_', b'-']))?
                    + 1;
                (
                    HgvsCode::NegativePositionInvalid,
                    offset + i,
                    offset + i + 1,
                )
            }
            Change::Nucleotide(_) => return None,
        };
        Some(spelling_refusal(code, start, end))
    }
}

/// One HGVS description.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Hgvs {
    /// Whether the change is predicted.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "std::ops::Not::not"))]
    #[cfg_attr(feature = "schema", schemars(default))]
    pub predicted: bool,
    /// The reference sequence, when written.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub reference: Option<Reference>,
    /// Sequence alteration described by the expression, with its nucleotide or protein form.
    pub change: Change,
}

impl Reference {
    fn missing_lrg_transcript(&self) -> bool {
        self.accession.is_lrg()
            && !self.accession.is_transcript()
            && !matches!(self.inner, Some(Inner::Accession(inner)) if inner.is_transcript())
    }
}

/// A reference sequence, with an optional inner accession or gene in parentheses.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Reference {
    /// The reference sequence.
    pub accession: Accession,
    /// What the parentheses name.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub inner: Option<Inner>,
}

/// What a reference's parentheses name. Text with an accession's prefix is an
/// accession, and anything else is a gene.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Inner {
    /// An accession, such as a transcript on a genomic reference.
    Accession(Accession),
    /// A gene symbol.
    Gene(GeneSymbol),
}

/// The change a description states.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Change {
    /// A change to a nucleotide sequence.
    Nucleotide(NaChange),
    /// A change to a protein.
    Protein(ProteinChange),
}

crate::table::codes! {
/// Refusals of the reference, molecule or loose spelling.
pub enum HgvsCode {
    /// A YP protein reference outside the accession vocabulary.
    ProteinReferenceUnsupported => "hgvs.protein_reference.unsupported",
    /// Alternative full descriptions separated by a caret.
    AlternativesUnsupported => "hgvs.alternatives.unsupported",
    /// A negative position outside coding DNA or RNA.
    NegativePositionInvalid => "hgvs.negative_position.invalid",
    /// An upstream extension changes the initial residue.
    StartExtensionInvalid => "hgvs.start_extension.invalid",
    /// A coding LRG description omits its transcript.
    LrgTranscriptInvalid => "hgvs.lrg_transcript.invalid",
    /// A one-letter X cannot distinguish an unknown residue from a legacy stop.
    SingleXInvalid => "hgvs.single_x.invalid",
    /// The stated length or sequence contradicts the location.
    ClaimContradictionInvalid => "hgvs.claim_contradiction.invalid",
    /// The loose spelling has competing readings.
    AmbiguousRewriteInvalid => "hgvs.ambiguous_rewrite.invalid",
    /// The reference or its colon is malformed.
    ReferenceInvalid => "hgvs.reference.invalid",
    /// No molecule such as `g.` starts the change.
    MoleculeInvalid => "hgvs.molecule.invalid",
}
}

const REFERENCE: Expect = Expect {
    code: RefusalCode::Hgvs(HgvsCode::ReferenceInvalid),
    label: "reference",
};
const MOLECULE: Expect = Expect {
    code: RefusalCode::Hgvs(HgvsCode::MoleculeInvalid),
    label: "molecule",
};

fn hgvs(input: &mut Input<'_>) -> Result<Hgvs> {
    hgvs_with_positions(input, None)
}

fn hgvs_with_positions(input: &mut Input<'_>, mut signs: nucleotide::Signs<'_>) -> Result<Hgvs> {
    step(input)?;
    let reference = opt(reference.context(REFERENCE)).parse_next(input)?;
    let (change, predicted) = cut_err(alt((
        (|i: &mut Input<'_>| nucleotide::change_with_positions(i, signs.as_deref_mut()))
            .map(|(change, predicted)| (Change::Nucleotide(change), predicted)),
        predicted_protein.map(|change| (change, true)),
        ("p.", cut_err(protein::body).context(protein::EDIT))
            .map(|(_, change)| (Change::Protein(change), false)),
    )))
    .context(MOLECULE)
    .parse_next(input)?;
    Ok(Hgvs {
        reference,
        predicted,
        change,
    })
}

fn predicted_protein(input: &mut Input<'_>) -> Result<Change> {
    "p.(".parse_next(input)?;
    // The body parser shares the same located cursor and budget.
    let value = cut_err(protein::body).parse_next(input)?;
    cut_err(')').parse_next(input)?;
    Ok(Change::Protein(value))
}

/// An accession commits to a reference: any parentheses, then a colon.
fn reference(input: &mut Input<'_>) -> Result<Reference> {
    step(input)?;
    let inner = alt((
        hgvs_accession.map(Inner::Accession),
        (|input: &mut Input<'_>| gene_symbol_prefix(input, input.len())).map(Inner::Gene),
    ));
    let inner = opt(delimited('(', cut_err(inner), cut_err(')')));
    let accession = hgvs_accession(input)?;
    let (inner, _) = cut_err((inner, ':')).parse_next(input)?;
    Ok(Reference { accession, inner })
}

fn hgvs_accession(input: &mut Input<'_>) -> Result<Accession> {
    accession(input).map_err(|error| error.map(|failure| failure.override_context(REFERENCE)))
}

impl fmt::Display for Hgvs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(reference) = &self.reference {
            write!(f, "{reference}:")?;
        }
        match &self.change {
            Change::Nucleotide(change) => {
                change.render(f, if self.predicted { ("(", ")") } else { ("", "") })
            }
            Change::Protein(change) => {
                if self.predicted {
                    write!(f, "p.({change})")
                } else {
                    write!(f, "p.{change}")
                }
            }
        }
    }
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nucleotide(change) => write!(f, "{change}"),
            Self::Protein(change) => fmt::Display::fmt(change, f),
        }
    }
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.accession)?;
        match &self.inner {
            Some(Inner::Accession(inner)) => write!(f, "({inner})"),
            Some(Inner::Gene(gene)) => write!(f, "({gene})"),
            None => Ok(()),
        }
    }
}
