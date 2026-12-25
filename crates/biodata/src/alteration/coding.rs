//! Molecular shorthand shares the HGVS nucleotide and protein grammars.
use super::{AlterationCode, Category, Change, GeneEvent, Scope};
use crate::RefusalCode;
use crate::hgvs::NaChange;
use crate::hgvs::nucleotide::BareInsertion;
use crate::parse::{Expect, Input, Result, decimal, refuse, refuse_with, step};
use winnow::Parser;
use winnow::combinator::{alt, cut_err, not, opt, peek};
use winnow::stream::Stream;

const CODING: Expect = Expect {
    code: RefusalCode::Alteration(AlterationCode::EventInvalid),
    label: "coding interval or molecular detail",
};
const PROTEIN: Expect = Expect {
    code: RefusalCode::Alteration(AlterationCode::ProteinInvalid),
    label: "protein change",
};
const STAR_OR_STOP: Expect = Expect {
    code: RefusalCode::Alteration(AlterationCode::StarOrStopInvalid),
    label: "explicit `*2A allele` for a star allele or `*394Qext*?` for a stop-codon change",
};

pub(crate) fn starts_with_origin(text: &str) -> bool {
    let Some(rest) = text.strip_prefix('(') else {
        return false;
    };
    for word in ["somatic", "germline"] {
        if rest
            .get(..word.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(word))
            && rest
                .as_bytes()
                .get(word.len())
                .is_none_or(|b| matches!(b, b')' | b' '))
        {
            return true;
        }
    }
    false
}

// A predicted change such as `c.(42A>G)` is refused: the alteration has no place for the mark,
// and dropping it would read as the unqualified change.
fn nucleotide(input: &mut Input<'_>, bare_insertion: BareInsertion) -> Result<NaChange> {
    peek(alt(("c.", "n."))).parse_next(input)?;
    let start = input.checkpoint();
    let (change, predicted) =
        crate::hgvs::nucleotide::change_for_alteration(input, bare_insertion)?;
    if !predicted {
        return Ok(change);
    }
    input.reset(&start);
    refuse(
        RefusalCode::Alteration(AlterationCode::PredictedUnsupported),
        |i: &mut Input<'_>| crate::hgvs::nucleotide::change_for_alteration(i, bare_insertion),
    )
    .parse_next(input)
}

fn protein_change(
    protein: crate::hgvs::ProteinChange,
    predicted: bool,
    coding: Option<NaChange>,
) -> Change {
    if predicted {
        Change::PredictedProtein {
            protein,
            coding: coding.map(Box::new),
        }
    } else {
        Change::Protein { protein, coding }
    }
}

fn has_bare_insertion(change: &NaChange) -> bool {
    matches!(
        change.body,
        crate::hgvs::NaBody::Edit {
            edit: crate::hgvs::NaEdit::Insertion(None),
            ..
        }
    )
}

fn is_star_letter(token: &str) -> bool {
    let Some(body) = token.strip_prefix('*') else {
        return false;
    };
    if !body.as_bytes().last().is_some_and(u8::is_ascii_uppercase) {
        return false;
    }
    let Some(digits) = body.get(..body.len().saturating_sub(1)) else {
        return false;
    };
    matches!(digits.as_bytes().first(), Some(b'1'..=b'9'))
        && digits.bytes().all(|b| b.is_ascii_digit())
}

pub(super) fn change(input: &mut Input<'_>) -> Result<Change> {
    step(input)?;
    if let Some(scope) = opt(span).parse_next(input)? {
        let category = cut_err(Category::parse).context(CODING).parse_next(input)?;
        return Ok(Change::Event(GeneEvent {
            scope: Some(scope),
            segment: None,
            category: Some(category),
            effect: None,
            detail: None,
        }));
    }
    if input.starts_with("c.") || input.starts_with("n.") {
        return coding_first(input);
    }
    let (protein, predicted) = protein(input, true)?;
    let coding = opt(winnow::combinator::preceded(
        peek((super::spaces, alt(("c.", "n.")))),
        winnow::combinator::preceded(super::spaces, |i: &mut Input<'_>| {
            nucleotide(i, BareInsertion::AfterProtein)
        }),
    ))
    .parse_next(input)?;
    Ok(protein_change(protein, predicted, coding))
}

fn coding_first(input: &mut Input<'_>) -> Result<Change> {
    let before_coding = input.checkpoint();
    let coding = nucleotide(input, BareInsertion::BeforeProtein)?;
    if input.starts_with(' ') {
        let trimmed = input.trim_start_matches(' ').trim_end();
        if !trimmed.is_empty() && !starts_with_origin(trimmed) {
            if trimmed.starts_with('(') {
                let before_pair = input.checkpoint();
                match winnow::combinator::preceded(super::spaces, |i: &mut Input<'_>| {
                    protein(i, true)
                })
                .parse_next(input)
                {
                    Ok((protein, predicted)) => {
                        return Ok(protein_change(protein, predicted, Some(coding)));
                    }
                    Err(winnow::error::ErrMode::Cut(fail))
                        if fail.code()
                            == Some(RefusalCode::Alteration(AlterationCode::StarOrStopInvalid)) =>
                    {
                        return Err(winnow::error::ErrMode::Cut(fail));
                    }
                    Err(_) => {
                        input.reset(&before_pair);
                        if has_bare_insertion(&coding) {
                            input.reset(&before_coding);
                            let _ = nucleotide(input, BareInsertion::None)?;
                        }
                        return Ok(Change::Coding(coding));
                    }
                }
            }
            super::spaces(input)?;
            let (protein, predicted) = protein(input, true)?;
            return Ok(protein_change(protein, predicted, Some(coding)));
        }
    }
    Ok(Change::Coding(coding))
}

fn span(input: &mut Input<'_>) -> Result<Scope> {
    step(input)?;
    let (_, first, separator) =
        ("c.", decimal::<u32>.verify(|n| *n > 0), alt(("-c.", "~c."))).parse_next(input)?;
    let (last, _) = cut_err((decimal::<u32>.verify(|n| *n > first), super::spaces))
        .context(CODING)
        .parse_next(input)?;
    Ok(Scope::CodingSpan {
        first,
        last,
        tilde: separator == "~c.",
    })
}

pub(super) fn detail(
    input: &mut Input<'_>,
    category: Category,
) -> Result<Option<crate::hgvs::Change>> {
    step(input)?;
    if !matches!(
        category,
        Category::Itd | Category::Promoter | Category::Skipping
    ) {
        return Ok(None);
    }
    if opt((
        not(peek(winnow::combinator::backtrack_err(super::origin))),
        peek((super::spaces, '(')),
    ))
    .parse_next(input)?
    .is_none()
    {
        return Ok(None);
    }
    (super::spaces, '(').parse_next(input)?;
    let value = cut_err(|input: &mut Input<'_>| {
        if input.starts_with("c.") || input.starts_with("n.") {
            nucleotide(input, BareInsertion::None).map(crate::hgvs::Change::Nucleotide)
        } else {
            protein(input, false).map(|(change, _)| crate::hgvs::Change::Protein(change))
        }
    })
    .context(CODING)
    .parse_next(input)?;
    cut_err(')').context(CODING).parse_next(input)?;
    Ok(Some(value))
}

fn protein(
    input: &mut Input<'_>,
    allow_predicted: bool,
) -> Result<(crate::hgvs::ProteinChange, bool)> {
    step(input)?;
    let has_p = opt("p.").parse_next(input)?.is_some();
    let text: &str = input;
    let raw_token = text.split(' ').next().unwrap_or(text);
    let lowercase_word_in_parens = !has_p
        && raw_token
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(|inner| inner.len() >= 2 && inner.bytes().all(|b| b.is_ascii_lowercase()));
    if (!allow_predicted && raw_token.starts_with('(') && raw_token.ends_with(')'))
        || (raw_token.starts_with("((") && raw_token.ends_with(')'))
        || lowercase_word_in_parens
    {
        return refuse(
            RefusalCode::Alteration(AlterationCode::MultiplicityUnsupported),
            '(',
        )
        .parse_next(input);
    }
    if !has_p
        && (is_star_letter(raw_token)
            || (allow_predicted
                && raw_token
                    .strip_prefix('(')
                    .and_then(|s| s.strip_suffix(')'))
                    .is_some_and(is_star_letter)))
    {
        return refuse_with(STAR_OR_STOP, winnow::token::take_till(1.., ' ')).parse_next(input);
    }
    let predicted = if allow_predicted && !raw_token.starts_with("((") {
        opt('(').parse_next(input)?.is_some()
    } else {
        false
    };
    check_protein_token(input, predicted)?;
    let starts_with_ter = input.starts_with("Ter");
    let prev_short_stop = input.state.short_stop_loss;
    input.state.short_stop_loss = has_p || starts_with_ter;
    let protein = cut_err(crate::hgvs::protein::body)
        .context(PROTEIN)
        .parse_next(input);
    input.state.short_stop_loss = prev_short_stop;
    let protein = protein?;
    if predicted {
        cut_err(')').context(PROTEIN).parse_next(input)?;
    }
    Ok((protein, predicted))
}

fn check_protein_token(input: &mut Input<'_>, predicted: bool) -> Result<()> {
    let text: &str = input;
    let token = text.split(' ').next().unwrap_or(text);
    let token = if predicted {
        token.strip_suffix(')').unwrap_or(token)
    } else {
        token
    };
    if token.contains(['-', '~']) && !token.contains("ext-") {
        return refuse(
            RefusalCode::Alteration(AlterationCode::RangeUnsupported),
            winnow::token::take_till(1.., |c| c == '-' || c == '~'),
        )
        .parse_next(input);
    }
    // Only a token ending in a number can be an unsupported codon-only form.
    // Probe its own cursor, leaving the shared protein grammar to read changes once.
    if token.ends_with(|c: char| c.is_ascii_digit()) {
        let mut codon_input = *input;
        let site = opt((crate::residue::residue, decimal::<u32>)).parse_next(&mut codon_input)?;
        if site.is_some_and(|(_, position)| position > 0)
            && (codon_input.is_empty()
                || codon_input.starts_with(' ')
                || (predicted && codon_input.starts_with(')')))
        {
            return refuse(
                RefusalCode::Alteration(AlterationCode::CodonUnsupported),
                winnow::token::take_till(1.., |c| c == ' ' || (predicted && c == ')')),
            )
            .parse_next(input);
        }
    }
    // Inserted counts and spaces are malformed in shorthand, not opaque sequences.
    if token.contains("ins")
        && token.rsplit("ins").next().is_some_and(|s| {
            s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) || s.starts_with("X[")
        })
    {
        return refuse(
            RefusalCode::Alteration(AlterationCode::ProteinInvalid),
            winnow::token::take_till(1.., |c| c == ' ' || (predicted && c == ')')),
        )
        .parse_next(input);
    }
    Ok(())
}
