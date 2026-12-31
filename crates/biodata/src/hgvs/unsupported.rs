//! Complete forms beyond the value model. Only consulted after grammar failure.
use super::{
    Change, Hgvs, HgvsCode, Location, Molecule, NaBody, NaCode, NaEdit, ProteinChange, ProteinCode,
    RefusalCode, input, nucleotide, protein,
};
use crate::Outcome;
use winnow::Parser;
use winnow::combinator::opt;

// A component must parse completely, including the strict spelling checks.
// Call the grammar directly so recognizers can never recurse.
fn read(text: &str) -> Option<Hgvs> {
    let Outcome::Parsed(value) = crate::parse::value(text, super::hgvs) else {
        return None;
    };
    value.spelling_error(text).is_none().then_some(value)
}

pub(super) fn recognize(text: &str) -> Option<RefusalCode> {
    if let Some(rest) = text.strip_prefix("YP_") {
        // YP has the same number and version syntax as NP.
        return matches!(read(&format!("NP_{rest}"))?.change, Change::Protein(_))
            .then_some(RefusalCode::Hgvs(HgvsCode::ProteinReferenceUnsupported));
    }
    if text.contains('^')
        && text
            .split('^')
            .all(|part| read(part).is_some_and(|h| h.reference.is_some()))
    {
        return Some(RefusalCode::Hgvs(HgvsCode::AlternativesUnsupported));
    }
    let mut cursor = input(text);
    let reference = opt(super::reference).parse_next(&mut cursor).ok()?;
    if let Some(body) = cursor.strip_prefix("p.") {
        return protein_form(body);
    }
    let kind = Molecule::parse(&mut cursor).ok()?;
    let body = unparenthesize(&cursor);
    if kind == Molecule::Coding
        && reference
            .as_ref()
            .is_some_and(super::Reference::missing_lrg_transcript)
    {
        return None;
    }
    nucleotide_form(kind, body).map(RefusalCode::Nucleotide)
}

fn unparenthesize(text: &str) -> &str {
    text.strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(text)
}

fn positive(text: &str) -> Option<u32> {
    if !matches!(text.as_bytes().first(), Some(b'1'..=b'9')) {
        return None;
    }
    text.parse().ok()
}

fn count(text: &str) -> Option<u32> {
    positive(text.strip_prefix('[')?.strip_suffix(']')?)
}

fn mixture(text: &str) -> Option<(NaCode, &str)> {
    text.strip_prefix("=//")
        .map(|s| (NaCode::ChimericUnsupported, s))
        .or_else(|| {
            text.strip_prefix("=/")
                .map(|s| (NaCode::MosaicUnsupported, s))
        })
}

pub(super) fn protein_form(text: &str) -> Option<RefusalCode> {
    if text.contains("(;)")
        && text
            .split("(;)")
            .all(|part| read(&format!("p.{part}")).is_some())
    {
        return Some(RefusalCode::Protein(ProteinCode::AlleleUnsupported));
    }
    let body = unparenthesize(text);
    if super::single_x(body).is_some() {
        return None;
    }
    let mut tail = input(body);
    if let Some((unit, n)) = body.split_once(")[")
        && let Some(unit) = unit.strip_prefix('(')
    {
        positive(n.strip_suffix(']')?)?;
        protein::site.parse(input(unit)).ok()?;
        return Some(RefusalCode::Protein(ProteinCode::RepeatUnsupported));
    }
    protein::site(&mut tail).ok()?;
    if let Some((code, alt)) = mixture(&tail) {
        let site = body.get(..body.len() - tail.len())?;
        return matches!(
            read(&format!("p.{site}{alt}"))?.change,
            Change::Protein(
                ProteinChange::Deletion(_)
                    | ProteinChange::Duplication(_)
                    | ProteinChange::Substitution { .. }
            )
        )
        .then_some(RefusalCode::Nucleotide(code));
    }
    if tail.contains('^')
        && tail
            .split('^')
            .all(|s| crate::residue::residue.parse(input(s)).is_ok())
    {
        return Some(RefusalCode::Protein(ProteinCode::ResidueChoiceUnsupported));
    }
    let (left, right) = body.split_once("ins")?;
    if let Some(n) = right.strip_prefix("Xaa") {
        count(n)?;
    } else {
        positive(
            right
                .strip_prefix('*')
                .or_else(|| right.strip_prefix("Ter"))?,
        )?;
    }
    matches!(
        read(&format!("p.{left}insXaa"))?.change,
        Change::Protein(ProteinChange::Insertion { .. } | ProteinChange::Delins { .. })
    )
    .then_some(RefusalCode::Protein(ProteinCode::InsertedCountUnsupported))
}

fn nucleotide_form(kind: Molecule, body: &str) -> Option<NaCode> {
    use Molecule::{Circular, Coding, Genomic, Mitochondrial, Noncoding, Rna};
    if let Some((code, alt)) = mixture(body) {
        let Change::Nucleotide(na) = read(&format!("{kind}{alt}"))?.change else {
            return None;
        };
        return matches!(na.body, NaBody::Edit { .. }).then_some(code);
    }
    if matches!(kind, Coding | Noncoding | Rna) && (body.contains("+?") || body.contains("-?")) {
        return unknown_offset(kind, body);
    }
    if kind == Genomic && body.contains("ter") {
        return telomere(body);
    }
    if matches!(kind, Circular | Mitochondrial)
        && let Some(range) = ["del", "dup", "inv"]
            .iter()
            .find_map(|suffix| body.strip_suffix(suffix))
        && let Some((left, right)) = range.split_once('_')
        && matches!((positive(left),positive(right)),(Some(start),Some(end)) if start > end)
    {
        return Some(NaCode::CircularRangeUnsupported);
    }
    if !body.contains(['{', '|', '[']) && !body.contains("ins") {
        return None;
    }
    let mut tail = input(body);
    let loc = nucleotide::location(&mut tail, kind).ok()?;
    let target = body.get(..body.len() - tail.len())?;
    let edit: &str = &tail;
    if edit.contains("ins") {
        return inserted_range(kind, target, edit);
    }
    read(&format!("{kind}{target}del"))?;
    if kind != Rna && matches!(edit, "|gom" | "|lom" | "|met=") {
        return Some(NaCode::MethylationUnsupported);
    }
    if matches!(loc, Location::Range(..)) && matches!(edit, "{0}" | "{2}") {
        return Some(NaCode::CopyNumberUnsupported);
    }
    if let Some(n) = edit.strip_prefix(if kind == Rna { "deln" } else { "delN" }) {
        count(n)?;
        return matches!(loc, Location::Uncertain{start,end} if start==end)
            .then_some(NaCode::DeletedLengthUnsupported);
    }
    None
}

// Check that each question mark replaces a complete intronic distance.
// A numeric stand-in is only used to check the surrounding edit grammar.
fn unknown_offset(kind: Molecule, body: &str) -> Option<NaCode> {
    for (index, _) in body.match_indices(['+', '-']) {
        let (before, rest) = body.split_at(index);
        if let Some(after) = rest.get(1..)?.strip_prefix('?')
            && (!before.as_bytes().last().is_some_and(u8::is_ascii_digit)
                || after.as_bytes().first().is_some_and(u8::is_ascii_digit))
        {
            return None;
        }
    }
    let known = body.replace("+?", "+1").replace("-?", "-1");
    let mut tail = input(&known);
    nucleotide::location(&mut tail, kind).ok()?;
    if tail.starts_with("ins") {
        return None;
    }
    read(&format!("{kind}{known}"))?;
    Some(NaCode::UnknownOffsetUnsupported)
}

fn inserted_range(kind: Molecule, target: &str, edit: &str) -> Option<NaCode> {
    let (marker, source) = edit.split_once("ins")?;
    let base = if kind == Molecule::Rna { 'a' } else { 'A' };
    read(&format!("{kind}{target}{marker}ins{base}"))?;
    let source = source.strip_suffix("inv").unwrap_or(source);
    let Change::Nucleotide(na) = read(&format!("{kind}{source}del"))?.change else {
        return None;
    };
    matches!(
        na.body,
        NaBody::Edit {
            location: Location::Range(..),
            edit: NaEdit::Deletion(None)
        }
    )
    .then_some(NaCode::InsertedReferenceUnsupported)
}

fn terminal_range(text: &str) -> bool {
    if text == "pter_qter" {
        return true;
    }
    let Some(bound) = text
        .strip_prefix("pter_")
        .or_else(|| text.strip_suffix("_qter"))
    else {
        return false;
    };
    let inner = unparenthesize(bound);
    if inner == bound {
        return positive(bound).is_some();
    }
    inner
        .split_once('_')
        .is_some_and(|(a, b)| matches!((positive(a),positive(b)),(Some(x),Some(y)) if x<y))
}

fn telomere(body: &str) -> Option<NaCode> {
    if let Some(edit) = body.strip_prefix("pter_qter")
        && count(edit).is_some()
    {
        return Some(NaCode::RepeatUnsupported);
    }
    if body == "pter_qtersup"
        || ["del", "dup", "inv"]
            .iter()
            .any(|edit| body.strip_suffix(edit).is_some_and(terminal_range))
    {
        return Some(NaCode::TelomereUnsupported);
    }
    let (target, source) = body.split_once("delins")?;
    terminal_range(target).then_some(())?;
    let mut cursor;
    let range = if let Some(inner) = source.strip_prefix('[') {
        let inner = inner.strip_suffix(']')?;
        let donor = if let Some((bases, donor)) = inner.split_once(';') {
            let mut seq = input(bases);
            nucleotide::bases(&mut seq, Molecule::Genomic).ok()?;
            if !seq.is_empty() {
                return None;
            }
            donor
        } else {
            inner
        };
        cursor = input(donor);
        super::reference(&mut cursor).ok()?;
        cursor.strip_prefix("g.")?
    } else {
        source
    };
    let valid = if let Some(inverted) = range.strip_suffix("inv") {
        terminal_range(inverted) || inverted.strip_suffix("_pter").and_then(positive).is_some()
    } else {
        terminal_range(range)
    };
    valid.then_some(NaCode::TelomereUnsupported)
}
