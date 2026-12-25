//! Shared structural grammar for events and derivative changes.
use super::grammar::{BandRules, breakpoint_group, chromosome, detailed, site};
use super::{
    Breakpoint, Chromosome, Derivative, IscnCode, Item, Neo, Part, Rearrangement,
    RearrangementKind, SiteKind,
};
use crate::RefusalCode;
use crate::parse::{Input, Result, decimal, refuse, step};
use std::num::NonZeroU32;
use winnow::Parser;
use winnow::combinator::{alt, cut_err, delimited, not, opt, peek, preceded, repeat, separated};
use winnow::token::one_of;

pub(super) fn rearrangement(input: &mut Input<'_>) -> Result<Rearrangement> {
    step(input)?;
    let uncertain = opt('?').parse_next(input)?.is_some();
    let pseudo = opt("psu ").parse_next(input)?.is_some();
    let kind = RearrangementKind::parse(input)?;
    let ring = if matches!(
        kind,
        RearrangementKind::Dicentric | RearrangementKind::Tricentric
    ) {
        opt(" r").parse_next(input)?.is_some()
    } else {
        false
    };
    let everyday = input.state.everyday;
    cut_err(move |input: &mut Input<'_>| {
        let (parts, same_length) = parts(input, Parts::Rearrangement(&kind))?;
        opt(detailed::<()>).parse_next(input)?;
        let valid = same_length
            && (valid_shape(&kind, &parts, ring)
                || everyday && (one_band(&kind, &parts) || no_bands(&kind, &parts)))
            && (!pseudo
                || matches!(
                    kind,
                    RearrangementKind::Dicentric | RearrangementKind::Isodicentric
                ));
        // Validation stays on the parser, so a malformed shape has the construct's code.
        winnow::combinator::empty
            .value(Rearrangement {
                kind,
                pseudo,
                ring,
                uncertain,
                parts,
            })
            .verify(|_| valid)
            .parse_next(input)
    })
    .parse_next(input)
}

fn valid_shape(kind: &RearrangementKind, parts: &[Part], ring: bool) -> bool {
    use RearrangementKind::*;
    let widths: Vec<_> = parts.iter().map(|p| p.breakpoints.len()).collect();
    match kind {
        Translocation => parts.len() >= 2 && widths.iter().all(|n| *n >= 1),
        Deletion => parts.len() == 1 && widths.iter().all(|n| (1..=2).contains(n)),
        Duplication | Inversion | Triplication | Quadruplication => {
            parts.len() == 1 && widths == [2]
        }
        Pulverization => parts.len() == 1 && widths == [0],
        Dicentric if ring => parts.len() == 2 && parts.iter().all(ring_segment),
        Tricentric if ring => parts.len() == 3 && parts.iter().all(ring_segment),
        Tricentric => parts.len() == 3 && widths.iter().all(|n| *n >= 1),
        Dicentric | Robertsonian | ChromatidExchange => parts.len() == 2 && widths == [1, 1],
        Ring => !parts.is_empty() && parts.iter().all(ring_segment),
        Insertion => widths == [3] || widths == [1, 2],
        Isochromosome
        | AdditionalMaterial
        | Isodicentric
        | HomogeneouslyStainingRegion
        | FragileSite
        | Fission
        | ChromatidBreak
        | ChromatidGap => parts.len() == 1 && widths == [1],
    }
}

/// An everyday duplication names one band and leaves its other end unsaid.
fn one_band(kind: &RearrangementKind, parts: &[Part]) -> bool {
    let [part] = parts else { return false };
    let [point] = part.breakpoints.as_slice() else {
        return false;
    };
    *kind == RearrangementKind::Duplication
        && matches!(point.site.location, SiteKind::Band(..))
        && point.alternative.is_none()
}

/// An everyday translocation or inversion names its chromosomes and leaves out its bands.
fn no_bands(kind: &RearrangementKind, parts: &[Part]) -> bool {
    if !parts.iter().all(|part| part.breakpoints.is_empty()) {
        return false;
    }
    match kind {
        RearrangementKind::Translocation => parts.len() >= 2,
        RearrangementKind::Inversion => parts.len() == 1,
        _ => false,
    }
}

fn ring_segment(part: &Part) -> bool {
    match part.breakpoints.as_slice() {
        [] | [_, _] => true,
        // Only a segment of unknown origin can use a single ? for the whole group.
        [point] => {
            part.chromosome == Chromosome::Unknown
                && point.site.location == SiteKind::Unknown
                && !point.site.uncertain
                && point.alternative.is_none()
        }
        _ => false,
    }
}

pub(super) fn marker(input: &mut Input<'_>) -> Result<Item> {
    step(input)?;
    alt((
        preceded("mar", opt(label)).map(|number| number.map_or(Item::Marker, Item::NumberedMarker)),
        "dmin".value(Item::Dmin),
        preceded('r', label).map(Item::NumberedRing),
        (
            'r',
            not(peek(one_of(|c: char| c.is_ascii_alphabetic() || c == '('))),
        )
            .value(Item::Rearrangement(Rearrangement {
                kind: RearrangementKind::Ring,
                pseudo: false,
                ring: false,
                uncertain: false,
                parts: Vec::new(),
            })),
    ))
    .parse_next(input)
}

/// The number that tells markers or rings apart, written without a leading zero.
fn label(input: &mut Input<'_>) -> Result<NonZeroU32> {
    preceded(not('0'), decimal).parse_next(input)
}

pub(super) fn derivative(input: &mut Input<'_>) -> Result<Derivative> {
    step(input)?;
    let isoderivative = alt(("ider".value(true), "der".value(false))).parse_next(input)?;
    cut_err(move |input: &mut Input<'_>| {
        let (parts, valid) = parts(input, Parts::Derivative)?;
        let changes = repeat(0.., rearrangement).parse_next(input)?;
        winnow::combinator::empty
            .value(Derivative {
                isoderivative,
                parts,
                changes,
            })
            .verify(|_| valid)
            .parse_next(input)
    })
    .parse_next(input)
}

pub(super) fn neo(input: &mut Input<'_>) -> Result<Neo> {
    step(input)?;
    "neo".parse_next(input)?;
    cut_err(|input: &mut Input<'_>| {
        let chromosome = delimited('(', chromosome, ')').parse_next(input)?;
        let (start, _, end) =
            delimited('(', (site, alt(("->", "→")), site), ":)").parse_next(input)?;
        Ok(Neo {
            chromosome,
            start,
            end,
        })
    })
    .parse_next(input)
}

pub(crate) enum Parts<'a> {
    Rearrangement(&'a RearrangementKind),
    Derivative,
    Segment,
}

/// Everyday writing puts a space after the semicolon.
fn semicolon(input: &mut Input<'_>) -> Result<()> {
    ';'.parse_next(input)?;
    if input.state.everyday {
        opt(' ').parse_next(input)?;
    }
    Ok(())
}

/// Each chromosome of a translocation breaks once, so only there is a hyphen surely a range.
fn hyphen_is_range(input: &Input<'_>, kind: Option<&RearrangementKind>) -> bool {
    input.state.everyday && kind == Some(&RearrangementKind::Translocation)
}

fn allows_everyday_band_shorthand(everyday: bool, kind: Option<&RearrangementKind>) -> bool {
    everyday
        && matches!(
            kind,
            Some(RearrangementKind::Translocation | RearrangementKind::Inversion)
        )
}

fn refuses_short_form(everyday: bool, kind: Option<&RearrangementKind>) -> bool {
    kind.is_some_and(|kind| {
        !matches!(
            kind,
            RearrangementKind::Pulverization | RearrangementKind::Ring
        ) && !allows_everyday_band_shorthand(everyday, Some(kind))
    })
}

pub(crate) fn parts(input: &mut Input<'_>, form: Parts<'_>) -> Result<(Vec<Part>, bool)> {
    let kind = match form {
        Parts::Rearrangement(kind) => Some(kind),
        _ => None,
    };
    let everyday = input.state.everyday;
    let chromosomes: Vec<_> = delimited(
        '(',
        |input: &mut Input<'_>| match form {
            Parts::Segment => chromosome
                .map(|chromosome| vec![chromosome])
                .parse_next(input),
            _ => separated(1.., chromosome, semicolon).parse_next(input),
        },
        alt((
            refuse(
                RefusalCode::Iscn(IscnCode::ShortFormUnsupported),
                one_of(['p', 'q']).verify(|_| kind.is_some()),
            ),
            refuse(
                RefusalCode::Iscn(IscnCode::ShortFormUnsupported),
                (')', not(peek('('))).verify(|_| refuses_short_form(everyday, kind)),
            ),
            ')',
        )),
    )
    .parse_next(input)?;
    let bands = breakpoint_group(BandRules {
        hyphen: hyphen_is_range(input, kind),
        bare_arm: allows_everyday_band_shorthand(everyday, kind),
    });
    let groups: Option<Vec<Vec<Breakpoint>>> = match form {
        Parts::Segment => Some(
            delimited(
                '(',
                bands
                    .verify(|points: &Vec<_>| points.len() <= 2)
                    .map(|points| vec![points]),
                ')',
            )
            .parse_next(input)?,
        ),
        Parts::Derivative => opt(delimited(
            '(',
            separated(1.., bands, semicolon),
            cut_err(')'),
        ))
        .parse_next(input)?,
        Parts::Rearrangement(kind)
            if matches!(kind, RearrangementKind::Pulverization)
                || ((matches!(kind, RearrangementKind::Ring)
                    || allows_everyday_band_shorthand(everyday, Some(kind)))
                    && opt(peek('(')).parse_next(input)?.is_none()) =>
        {
            None
        }
        Parts::Rearrangement(_) => Some(
            delimited('(', cut_err(separated(1.., bands, semicolon)), cut_err(')'))
                .parse_next(input)?,
        ),
    };
    let valid = groups
        .as_ref()
        .is_none_or(|groups| groups.len() == chromosomes.len());
    let groups = groups.unwrap_or_else(|| vec![Vec::new(); chromosomes.len()]);
    Ok((
        chromosomes
            .into_iter()
            .zip(groups)
            .map(|(chromosome, breakpoints)| Part {
                chromosome,
                breakpoints,
            })
            .collect(),
        valid,
    ))
}
