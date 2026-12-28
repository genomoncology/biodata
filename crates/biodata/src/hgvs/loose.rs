//! Opt-in reading of a single departure from strict HGVS.
use super::input;
use super::{
    Change, Hgvs, HgvsCode, Location, Molecule, NaBody, NaEdit, PositionAnchor, ProteinChange,
    nucleotide, protein,
};
use crate::{Outcome, Parsed, Refusal, RefusalCode};
use winnow::Parser;

/// An HGVS value, its spelling and any departure from strict HGVS.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LooseHgvs {
    /// The value for this spelling. OutsideTranscript and SingleBaseInversion have no strict spelling without reference information.
    hgvs: Hgvs,
    /// The spelling of the value. The strict reader refuses OutsideTranscript and SingleBaseInversion. A one-base inversion needs a reference base for a strict spelling.
    spelling: Box<str>,
    /// How the source departs from strict HGVS, if at all.
    departure: Option<Departure>,
}

impl LooseHgvs {
    /// The value for this spelling. OutsideTranscript and SingleBaseInversion have no strict spelling without reference information.
    pub fn hgvs(&self) -> &Hgvs {
        &self.hgvs
    }
    /// The spelling of the value, including aliases. The strict reader refuses OutsideTranscript and SingleBaseInversion. A one-base inversion needs a reference base for a strict spelling.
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
    /// Wrote a plus before a transcript position.
    LeadingPlus {
        /// The written plus sign.
        sign: char,
    },
    /// Wrote an offset of zero from a transcript position.
    ZeroOffset {
        /// The written offset sign.
        sign: char,
    },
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
    /// Removed stated bases from an unchanged range.
    RangeIdentityBases {
        /// The bases written before the equals sign.
        bases: Box<str>,
        /// Whether the range confirms the number of bases.
        check: LengthCheck,
    },
    /// Wrote the same position at both ends of a range.
    EqualEndpoints,
    /// Wrote an unchanged base or residue as a substitution.
    UnchangedSubstitution,
    /// Wrote the ends of one intron in reverse order.
    ReversedIntron,
    /// Wrote an inversion of one base.
    SingleBaseInversion,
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
    if matches!(kind, "c" | "n" | "r")
        && body.contains(['+', '-'])
        && let Some(value) = signed_reading(text)?
    {
        return Ok(Some(value));
    }
    if let Some(value) = position_reading(change, prefix, body, close)? {
        return Ok(Some(value));
    }
    nucleotide_reading(prefix, kind, body, close)
}

fn nucleotide_reading(prefix: &str, kind: &str, body: &str, close: &str) -> Reading {
    let Some(index) = body.find(|c: char| c.is_ascii_alphabetic()) else {
        return Ok(None);
    };
    let (position, edit) = body.split_at(index);
    let left = format!("{prefix}{position}");
    if let Some(bases) = edit.strip_suffix('=')
        && position.contains('_')
        && let Outcome::Parsed(hgvs) = super::strict_value(&format!("{left}={close}"))
        && matches!(&hgvs.change, Change::Nucleotide(na) if matches!(na.body, NaBody::Edit { location: Location::Range(..), .. }))
        && let Some(check) = check(&hgvs, bases.len() as u64, Some(bases))?
    {
        return Ok(Some(LooseHgvs {
            hgvs,
            spelling: format!("{left}={close}").into(),
            departure: Some(Departure::RangeIdentityBases {
                bases: bases.into(),
                check,
            }),
        }));
    }
    if let Some((from, to)) = edit.split_once('>')
        && !position.contains('_')
        && from == to
        && from.len() == 1
        && let Some(value) = strict(
            format!("{left}{from}={close}"),
            Departure::UnchangedSubstitution,
        )?
        && let Change::Nucleotide(na) = &value.hgvs.change
        && let NaBody::Edit {
            edit: NaEdit::Same(Some(base)),
            ..
        } = na.body
        && base.is_unambiguous()
    {
        return Ok(Some(value));
    }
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

fn signed_reading(text: &str) -> Reading {
    let mut signs = nucleotide::SignedPositions::default();
    let hgvs = match crate::parse::value(text, |input| {
        super::hgvs_with_positions(input, Some(&mut signs))
    }) {
        Outcome::Parsed(hgvs) => hgvs,
        Outcome::Invalid(error)
            if error.code == RefusalCode::Hgvs(HgvsCode::AmbiguousRewriteInvalid) =>
        {
            return Err(HgvsCode::AmbiguousRewriteInvalid);
        }
        _ => return Ok(None),
    };
    let Some(departure) = signs.departure else {
        return Ok(None);
    };
    // Only the display spelling changes. The value came from the original input.
    let mut spelling = text.to_owned();
    for span in signs.omitted.into_iter().rev() {
        spelling.replace_range(span, "");
    }
    if hgvs.spelling_error(&spelling).is_some() {
        return Ok(None);
    }
    Ok(Some(LooseHgvs {
        hgvs,
        spelling: spelling.into(),
        departure: Some(departure),
    }))
}

// Read exact coordinates separately because strict ranges require increasing ends.
fn position_reading(change: &str, prefix: &str, body: &str, close: &str) -> Reading {
    let Ok(molecule) = Molecule::parse(&mut input(change)) else {
        return Ok(None);
    };
    let open = if close.is_empty() { "" } else { "(" };
    let Some(raw) = body.strip_prefix(open) else {
        return Ok(None);
    };
    let mut cursor = input(raw);
    let Ok(first) = nucleotide::position(&mut cursor, molecule) else {
        return Ok(None);
    };
    if first.anchor == PositionAnchor::Unknown {
        return Ok(None);
    }
    let left = raw.split_at(raw.len() - cursor.len()).0;
    let point = format!("{prefix}{open}{left}");
    if let Some(rest) = cursor.strip_prefix('_') {
        let mut end = input(rest);
        let Ok(second) = nucleotide::position(&mut end, molecule) else {
            return Ok(None);
        };
        let edit: &str = &end;
        if nucleotide::same_intron(&second, &first) {
            let right = rest.split_at(rest.len() - edit.len()).0;
            return strict(
                format!("{prefix}{open}{right}_{left}{edit}{close}"),
                Departure::ReversedIntron,
            );
        }
        if first != second || edit.starts_with('_') {
            return Ok(None);
        }
        if let Some(tail) = edit.strip_prefix("inv") {
            return point_inversion(&point, tail, close);
        }
        return strict(format!("{point}{edit}{close}"), Departure::EqualEndpoints);
    }
    if let Some(tail) = cursor.strip_prefix("inv") {
        return point_inversion(&point, tail, close);
    }
    Ok(None)
}

fn inversion_bases(hgvs: &Hgvs, sequence: &str) -> String {
    if matches!(&hgvs.change, Change::Nucleotide(na) if na.molecule == Molecule::Rna) {
        sequence.into()
    } else {
        sequence.to_ascii_uppercase()
    }
}

fn point_inversion(point: &str, tail: &str, close: &str) -> Reading {
    // Validate the coordinate, reference and prediction with a legal point edit.
    let Outcome::Parsed(mut hgvs) = super::strict_value(&format!("{point}={close}")) else {
        return Ok(None);
    };
    if !tail.is_empty() {
        // Diagnose conflicts, but removing a matching claim would be a second repair.
        if tail.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(n) = tail.parse() {
                check(&hgvs, n, None)?;
            }
        } else {
            check(
                &hgvs,
                tail.len() as u64,
                Some(&inversion_bases(&hgvs, tail)),
            )?;
        }
        return Ok(None);
    }
    let Change::Nucleotide(na) = &mut hgvs.change else {
        return Ok(None);
    };
    let NaBody::Edit {
        location: Location::Point(_),
        edit,
    } = &mut na.body
    else {
        return Ok(None);
    };
    *edit = NaEdit::Inversion;
    Ok(Some(LooseHgvs {
        hgvs,
        spelling: format!("{point}inv{close}").into(),
        departure: Some(Departure::SingleBaseInversion),
    }))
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
    let normalized = bases.map(|s| inversion_bases(&hgvs, s));
    let Some(status) = check(&hgvs, n, normalized.as_deref())? else {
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
        let mut cursor = input(body.strip_prefix('(').unwrap_or(body));
        if let Ok(site) = protein::site(&mut cursor)
            && let Ok(to) = crate::residue::residue.parse(input(&cursor))
            && to == site.residue
            && to.is_unambiguous()
            && super::single_x(body).is_none()
        {
            let site = body.split_at(body.len() - cursor.len()).0;
            return strict(
                format!("{prefix}{site}={close}"),
                Departure::UnchangedSubstitution,
            );
        }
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
