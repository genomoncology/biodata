//! Opt-in reading of a single departure from strict HGVS.
use super::{Change, Hgvs, HgvsCode, NaBody, ProteinChange, nucleotide, protein};
use crate::{Outcome, Parsed, Refusal, RefusalCode};
use winnow::{LocatingSlice, Parser, Stateful};

/// An HGVS value, its spelling and any departure from strict HGVS.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LooseHgvs {
    /// The value for this spelling. Only for OutsideTranscript does the strict reader refuse the spelling.
    hgvs: Hgvs,
    /// The spelling of the value. Only for OutsideTranscript does the strict reader refuse it.
    spelling: Box<str>,
    /// How the source departs from strict HGVS, if at all.
    departure: Option<Departure>,
}

impl LooseHgvs {
    /// The value for this spelling. Only for OutsideTranscript does the strict reader refuse the spelling.
    pub fn hgvs(&self) -> &Hgvs {
        &self.hgvs
    }
    /// The spelling of the value, including aliases. Only for OutsideTranscript does the strict reader refuse it.
    pub fn spelling(&self) -> &str {
        &self.spelling
    }
    /// The single departure, absent when the source parses strictly.
    pub fn departure(&self) -> Option<&Departure> {
        self.departure.as_ref()
    }
}

/// Whether the location alone confirmed a stated length. Bases are never
/// checked against an external reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = crate::schema_pattern::closed_choice))]
pub enum LengthCheck {
    /// The inclusive length matches.
    Checked,
    /// The location does not determine a length.
    Unchecked,
}

/// How the source departs from strict HGVS.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Departure {
    /// A negative n. position before the first base of a noncoding transcript.
    OutsideTranscript,
    /// Removed a stated nucleotide count.
    Length {
        /// The nucleotide count stated in the spelling.
        #[cfg_attr(
            feature = "serde",
            serde(serialize_with = "crate::safe_integer::serialize")
        )]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        stated_length: u64,
        /// Whether the range confirms the count.
        check: LengthCheck,
    },
    /// Removed the bases after an inversion.
    InversionBases {
        /// The bases written after the inversion.
        bases: Box<str>,
        /// Whether the range confirms the number of bases.
        check: LengthCheck,
    },
    /// Replaced a range arrow with delins. The deleted bases are in the edit.
    RangeReplacement {
        /// Whether the range confirms the number of deleted bases.
        check: LengthCheck,
    },
    /// Capitalized DNA bases.
    DnaCase,
    /// Removed one unmatched final parenthesis.
    ClosingParenthesis,
    /// Replaced a final substitution X with Ter.
    LegacyStop,
    /// Replaced a protein range arrow with delins.
    ProteinReplacement,
    /// Removed residues matching the deletion length and endpoint residues.
    DeletedResidues {
        /// The residues written after the deletion.
        residues: Box<str>,
    },
}

/// Accept strict HGVS or one known departure from it.
/// The source and any fallback refusal refer to the original input.
pub fn parse_loose(text: &str) -> Parsed<LooseHgvs> {
    let outcome = match super::grammar_value(text) {
        Outcome::Parsed(hgvs) => match hgvs.spelling_error(text) {
            None => Outcome::Parsed(LooseHgvs {
                hgvs,
                spelling: text.into(),
                departure: None,
            }),
            Some(error)
                if error.code == RefusalCode::Hgvs(HgvsCode::NegativePositionInvalid)
                    && matches!(&hgvs.change, Change::Nucleotide(na) if na.molecule == super::Molecule::Noncoding) =>
            {
                Outcome::Parsed(LooseHgvs {
                    hgvs,
                    spelling: text.into(),
                    departure: Some(Departure::OutsideTranscript),
                })
            }
            Some(error) => fallback(text, error),
        },
        Outcome::LimitExceeded(error) => Outcome::LimitExceeded(error),
        Outcome::Invalid(error) | Outcome::Unsupported(error) => fallback(text, error),
    };
    Parsed {
        source: text.into(),
        outcome,
    }
}

fn fallback(text: &str, original: Refusal) -> Outcome<LooseHgvs> {
    match repair(text, original.code) {
        Ok(Some(value)) => Outcome::Parsed(value),
        Ok(None) => Outcome::refused(original),
        Err(code) => Outcome::Invalid(Refusal {
            code: RefusalCode::Hgvs(code),
            span: None,
            expected: None,
        }),
    }
}

type Reading = Result<Option<LooseHgvs>, HgvsCode>;

fn strict(spelling: String, departure: Departure) -> Reading {
    let hgvs = match super::strict_value(&spelling) {
        Outcome::Parsed(hgvs) => hgvs,
        Outcome::Invalid(error) if error.code == RefusalCode::Hgvs(HgvsCode::SingleXInvalid) => {
            return Err(HgvsCode::AmbiguousRewriteInvalid);
        }
        _ => return Ok(None),
    };
    Ok(Some(LooseHgvs {
        hgvs,
        spelling: spelling.into(),
        departure: Some(departure),
    }))
}

fn repair(text: &str, code: RefusalCode) -> Reading {
    if let Some(shorter) = text.strip_suffix(')')
        && text.matches(')').count() > text.matches('(').count()
    {
        return strict(shorter.into(), Departure::ClosingParenthesis);
    }
    let change = text.rsplit(':').next().unwrap_or(text);
    let Some((kind, body)) = change.split_once('.') else {
        return Ok(None);
    };
    let Some(prefix) = text.strip_suffix(body) else {
        return Ok(None);
    };
    let (body, close) = match body.strip_suffix(')') {
        Some(inner) => (inner, ")"),
        None => (body, ""),
    };
    if kind == "p" {
        if code == RefusalCode::Hgvs(HgvsCode::SingleXInvalid) {
            if let Some(site) = body.strip_suffix('X')
                && let Some(value) =
                    strict(format!("{prefix}{site}Ter{close}"), Departure::LegacyStop)?
                && matches!(
                    value.hgvs.change,
                    Change::Protein(ProteinChange::Substitution { .. })
                )
            {
                return Ok(Some(value));
            }
            return Err(HgvsCode::AmbiguousRewriteInvalid);
        }
        return protein_reading(prefix, body, close);
    }
    let Some(index) = body.find(|c: char| c.is_ascii_alphabetic()) else {
        return Ok(None);
    };
    let (position, edit) = body.split_at(index);
    let left = format!("{prefix}{position}");
    if let Some((from, to)) = edit.split_once('>')
        && position.contains('_')
    {
        if kind != "r" && edit.bytes().any(|b| b.is_ascii_lowercase()) {
            // Capitalization alone can produce a strict substitution across a
            // range, while the arrow also suggests a deleted sequence.
            if strict(
                format!("{left}{}{close}", edit.to_ascii_uppercase()),
                Departure::DnaCase,
            )?
            .is_some()
            {
                return Err(HgvsCode::AmbiguousRewriteInvalid);
            }
            return Ok(None);
        }
        return replacement(&left, from, to, close);
    }
    for marker in ["del", "dup", "inv"] {
        if let Some(rest) = edit.strip_prefix(marker) {
            let (digits, tail) = rest.split_at(rest.bytes().take_while(u8::is_ascii_digit).count());
            if !digits.is_empty() && (tail.is_empty() || marker == "del" && tail.starts_with("ins"))
            {
                let Ok(n) = digits.parse::<u64>() else {
                    return Ok(None);
                };
                return claim(format!("{left}{marker}{tail}{close}"), n, None);
            }
            if marker == "inv" {
                return claim(format!("{left}inv{close}"), rest.len() as u64, Some(rest));
            }
        }
    }
    if !matches!(kind, "g" | "c" | "n" | "m" | "o") {
        return Ok(None);
    }
    let bases = uppercase_bases(edit);
    if bases == edit {
        return Ok(None);
    }
    strict(format!("{left}{bases}{close}"), Departure::DnaCase)
}

// Preserve operator spelling, including the ins after stated deleted bases.
fn uppercase_bases(edit: &str) -> String {
    for marker in ["del", "dup", "ins"] {
        if let Some(rest) = edit.strip_prefix(marker) {
            if marker == "del"
                && let Some((deleted, inserted)) = rest.split_once("ins")
            {
                return format!(
                    "del{}ins{}",
                    deleted.to_ascii_uppercase(),
                    inserted.to_ascii_uppercase()
                );
            }
            return format!("{marker}{}", rest.to_ascii_uppercase());
        }
    }
    edit.to_ascii_uppercase()
}

fn input(text: &str) -> crate::parse::Input<'_> {
    Stateful {
        input: LocatingSlice::new(text),
        state: Default::default(),
    }
}

fn check(hgvs: &Hgvs, n: u64, bases: Option<&str>) -> Result<Option<LengthCheck>, HgvsCode> {
    let Change::Nucleotide(change) = &hgvs.change else {
        return Ok(None);
    };
    let NaBody::Edit { location, .. } = &change.body else {
        return Ok(None);
    };
    if let Some(sequence) = bases {
        let mut cursor = input(sequence);
        if nucleotide::bases(&mut cursor, change.molecule).is_err() || !cursor.is_empty() {
            return Ok(None);
        }
    }
    match nucleotide::location_length(location) {
        None => Ok(Some(LengthCheck::Unchecked)),
        Some(length) if length as u64 == n => Ok(Some(LengthCheck::Checked)),
        Some(_) => Err(HgvsCode::ClaimContradictionInvalid),
    }
}

fn claim(spelling: String, n: u64, bases: Option<&str>) -> Reading {
    let Outcome::Parsed(hgvs) = super::strict_value(&spelling) else {
        return Ok(None);
    };
    let Some(status) = check(&hgvs, n, bases)? else {
        return Ok(None);
    };
    let departure = match bases {
        Some(sequence) => Departure::InversionBases {
            bases: sequence.into(),
            check: status,
        },
        None => Departure::Length {
            stated_length: n,
            check: status,
        },
    };
    Ok(Some(LooseHgvs {
        hgvs,
        spelling: spelling.into(),
        departure: Some(departure),
    }))
}

fn replacement(left: &str, from: &str, to: &str, close: &str) -> Reading {
    let spelling = format!("{left}del{from}ins{to}{close}");
    if let Outcome::Parsed(hgvs) = super::strict_value(&spelling) {
        let Some(status) = check(&hgvs, from.len() as u64, None)? else {
            return Ok(None);
        };
        return Ok(Some(LooseHgvs {
            hgvs,
            spelling: spelling.into(),
            departure: Some(Departure::RangeReplacement { check: status }),
        }));
    }
    // Strict parsing rejects a wrong deleted length. Diagnose only when
    // the range, inserted sequence and deleted alphabet are all valid.
    let probe = format!("{left}delins{to}{close}");
    if let Outcome::Parsed(hgvs) = super::strict_value(&probe) {
        check(&hgvs, from.len() as u64, Some(from))?;
    }
    Ok(None)
}

fn protein_reading(prefix: &str, body: &str, close: &str) -> Reading {
    if !body.contains('_') {
        return Ok(None);
    }
    if let Some((range, inserted)) = body.split_once('>') {
        return strict(
            format!("{prefix}{range}delins{inserted}{close}"),
            Departure::ProteinReplacement,
        );
    }
    let Some((range, deleted)) = body.split_once("del") else {
        return Ok(None);
    };
    let Ok(residues) = protein::sequence.parse(input(deleted)) else {
        return Ok(None);
    };
    let Some(value) = strict(
        format!("{prefix}{range}del{close}"),
        Departure::DeletedResidues {
            residues: deleted.into(),
        },
    )?
    else {
        return Ok(None);
    };
    let Change::Protein(ProteinChange::Deletion(range)) = &value.hgvs.change else {
        return Ok(None);
    };
    let Some(end) = &range.end else {
        return Ok(None);
    };
    if super::single_x(deleted).is_some() {
        return Err(HgvsCode::AmbiguousRewriteInvalid);
    }
    if residues.len() != (end.position.get() - range.start.position.get() + 1) as usize
        || residues.first() != Some(&range.start.residue)
        || residues.last() != Some(&end.residue)
    {
        return Err(HgvsCode::ClaimContradictionInvalid);
    }
    Ok(Some(value))
}
