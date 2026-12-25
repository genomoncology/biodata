//! Winnow grammar for conventional karyotypes.
use super::{
    Alternative, Arm, Band, Breakpoint, Cells, Chromosome, Clone, CloneBase, Count, Event,
    IscnCode, Item, Karyotype, Mixture, RearrangementKind, SexChromosome, Sign, Site, SiteKind,
    observation, structure,
};
use crate::RefusalCode;
use crate::alteration::AlterationCode;
use crate::parse::{Expect, Input, Result, decimal, refuse, reject, step};
use structure::{derivative, marker, neo, rearrangement};
use winnow::Parser;
use winnow::ascii::digit1;
use winnow::combinator::{alt, cut_err, delimited, not, opt, peek, preceded, repeat, terminated};
use winnow::token::{one_of, take_while};

fn expect(code: IscnCode, label: &'static str) -> Expect {
    Expect {
        code: RefusalCode::Iscn(code),
        label,
    }
}

pub(super) fn iscn(input: &mut Input<'_>) -> Result<Karyotype> {
    step(input)?;
    alt((
        observation::unsupported,
        refuse(RefusalCode::Iscn(IscnCode::MixtureUnsupported), "end "),
        refuse(
            RefusalCode::Iscn(IscnCode::EventUnsupported),
            alt(((RearrangementKind::parse, '(').void(), unsupported_event)),
        ),
        karyotype,
    ))
    .context(expect(IscnCode::KaryotypeInvalid, "karyotype"))
    .parse_next(input)
}

fn karyotype(input: &mut Input<'_>) -> Result<Karyotype> {
    step(input)?;
    let mixture = opt(alt((
        "mos ".value(Mixture::Mosaic),
        "chi ".value(Mixture::Chimera),
    )))
    .parse_next(input)?;
    let explicit_chimera = matches!(mixture, Some(Mixture::Chimera));
    let leading = !explicit_chimera && opt("//").parse_next(input)?.is_some();
    let mut clones = vec![clone(input, true)?];
    let mut donor_start = leading.then_some(0);
    loop {
        if opt("//").parse_next(input)?.is_some() {
            if !explicit_chimera {
                if donor_start.is_some() {
                    reject::<()>(input, None)?;
                }
                donor_start = Some(
                    winnow::combinator::empty
                        .verify_map(|_| u8::try_from(clones.len()).ok())
                        .parse_next(input)?,
                );
            }
            if opt(peek(winnow::combinator::eof))
                .parse_next(input)?
                .is_some()
                && !explicit_chimera
            {
                break;
            }
        } else if explicit_chimera || opt('/').parse_next(input)?.is_none() {
            break;
        }
        clones.push(cut_err(|input: &mut Input<'_>| clone(input, false)).parse_next(input)?);
    }
    opt(preceded(peek('.'), observation::unsupported::<()>)).parse_next(input)?;
    Ok(Karyotype {
        mixture,
        donor_start,
        clones,
    })
}

fn clone(input: &mut Input<'_>, first: bool) -> Result<Clone> {
    step(input)?;
    let count = count
        .verify(|value| !matches!(value, Count::About(_)))
        .context(expect(IscnCode::CountInvalid, "chromosome count"))
        .parse_next(input)?;
    let ploidy = opt(delimited(
        '<',
        cut_err(decimal.verify(|n: &u8| *n > 0)),
        cut_err("n>"),
    ))
    .parse_next(input)?;
    ','.parse_next(input)?;
    opt(refuse::<_, ()>(
        RefusalCode::Iscn(IscnCode::CompositeUnsupported),
        digit1,
    ))
    .parse_next(input)?;
    let base = |input: &mut Input<'_>| {
        if first {
            refuse(RefusalCode::Iscn(IscnCode::CloneBaseInvalid), clone_base).parse_next(input)
        } else {
            clone_base(input)
        }
    };
    let (sex, base) = cut_err(alt((
        base.map(|base| (Vec::new(), Some(base))),
        repeat(
            1..,
            alt(('X'.value(SexChromosome::X), 'Y'.value(SexChromosome::Y))),
        )
        .map(|sex| (sex, None)),
    )))
    .parse_next(input)?;
    let sex_constitutional = if base.is_none() {
        opt('c').parse_next(input)?.is_some()
    } else {
        false
    };
    let base_times = if base.is_some() {
        opt(preceded(
            alt(('x', '×')),
            cut_err(decimal.verify(|n: &u8| *n > 0)),
        ))
        .parse_next(input)?
    } else {
        None
    };
    let events = repeat(0.., preceded(',', cut_err(event))).parse_next(input)?;
    let cells = opt(cells).parse_next(input)?;
    if cells.is_some() {
        opt(refuse::<_, ()>(
            RefusalCode::Iscn(IscnCode::CompositeUnsupported),
            alt((',', '[')),
        ))
        .parse_next(input)?;
    }
    Ok(Clone {
        count,
        ploidy,
        sex,
        sex_constitutional,
        base,
        base_times,
        events,
        cells,
    })
}

fn count(input: &mut Input<'_>) -> Result<Count> {
    step(input)?;
    let about = opt('~').parse_next(input)?.is_some();
    let low: u8 = decimal.verify(|n: &u8| *n > 0).parse_next(input)?;
    let high = opt(preceded(
        alt(('~', '∼', '-')),
        cut_err(decimal.verify(move |n: &u8| *n > low)),
    ))
    .parse_next(input)?;
    if about && high.is_some() {
        winnow::combinator::fail::<_, (), _>.parse_next(input)?;
    }
    Ok(if about {
        Count::About(low)
    } else {
        high.map_or(Count::Exact(low), |high| Count::Range(low, high))
    })
}

fn clone_base(input: &mut Input<'_>) -> Result<CloneBase> {
    step(input)?;
    alt((
        "idem".value(CloneBase::Idem),
        preceded("sdl", opt(decimal.verify(|n: &u8| *n > 0))).map(CloneBase::Sdl),
        preceded("sl", opt(decimal.verify(|n: &u8| *n > 0))).map(CloneBase::Sl),
    ))
    .parse_next(input)
}

fn cells(input: &mut Input<'_>) -> Result<Cells> {
    step(input)?;
    preceded(
        '[',
        cut_err((opt("cp"), decimal.verify(|n: &u32| *n > 0), ']')),
    )
    .map(|(composite, count, _)| Cells {
        count,
        composite: composite.is_some(),
    })
    .context(expect(IscnCode::CellsInvalid, "cell count"))
    .parse_next(input)
}

/// Signed whole chromosomes can start alternatives, but are not standalone alterations.
pub(crate) fn isolated_event_start(input: &mut Input<'_>) -> Result<()> {
    alt((
        event_start,
        peek((peek((opt('?'), Sign::parse)), event_body, " or ")).void(),
    ))
    .parse_next(input)
}

fn event_start(input: &mut Input<'_>) -> Result<()> {
    step(input)?;
    peek((
        opt('?'),
        opt(Sign::parse),
        opt('?'),
        alt((
            (opt(count), marker).void(),
            (
                opt("psu "),
                alt((
                    alt(("ider", "der", "neo")).void(),
                    (RearrangementKind::parse, opt(" r")).void(),
                )),
                '(',
            )
                .void(),
        )),
    ))
    .void()
    .parse_next(input)
}

fn event(input: &mut Input<'_>) -> Result<Event> {
    event_with_end(input, clone_event_end)
}

pub(crate) fn event_with_end(
    input: &mut Input<'_>,
    end: fn(&mut Input<'_>) -> Result<()>,
) -> Result<Event> {
    step(input)?;
    let event = event_body
        .context(expect(IscnCode::EventInvalid, "event"))
        .parse_next(input)?;
    // Alternatives between whole events are valid notation this crate does not read yet.
    opt(refuse::<_, ()>(
        RefusalCode::Iscn(IscnCode::AlternativeUnsupported),
        (" or ", peek((separated_events, end))),
    ))
    .parse_next(input)?;
    Ok(event)
}

// Look through the full chain without moving the refusal past the first separator.
fn separated_events(input: &mut Input<'_>) -> Result<()> {
    event_body(input)?;
    while opt(" or ").parse_next(input)?.is_some() {
        event_body(input)?;
    }
    Ok(())
}

fn clone_event_end(input: &mut Input<'_>) -> Result<()> {
    if opt(cells).parse_next(input)?.is_none() && opt(',').parse_next(input)?.is_some() {
        return Ok(());
    }
    alt((winnow::combinator::eof.void(), one_of(['/', '.']).void())).parse_next(input)
}

fn event_body(input: &mut Input<'_>) -> Result<Event> {
    let uncertain = opt('?').parse_next(input)?.is_some();
    let sign = opt(Sign::parse).parse_next(input)?;
    let uncertain = opt((
        '?',
        peek(alt((chromosome.void(), event_start, unsupported_event))),
    ))
    .parse_next(input)?
    .is_some()
        || uncertain;
    let (item, prefix_count) = alt((
        (
            count,
            marker.verify(|item| !matches!(item, Item::NumberedMarker(_) | Item::NumberedRing(_))),
        )
            .map(|(count, item)| (item, Some(count))),
        (|input: &mut Input<'_>| item(input, sign.as_ref())).map(|item| (item, None)),
    ))
    .parse_next(input)?;
    if sign.is_none() && matches!(item, Item::Whole(_)) {
        reject::<()>(input, None)?;
    }
    let constitutional = opt('c').parse_next(input)?.is_some();
    let copies = opt(preceded(
        alt(('x', '×')),
        cut_err(decimal.verify_map(std::num::NonZeroU8::new)),
    ))
    .parse_next(input)?;
    Ok(Event {
        sign,
        uncertain,
        constitutional,
        prefix_count,
        copies,
        item,
    })
}

fn item(input: &mut Input<'_>, sign: Option<&Sign>) -> Result<Item> {
    step(input)?;
    if sign.is_some()
        && let Some(chromosome) = opt(chromosome).parse_next(input)?
    {
        return Ok(Item::Whole(chromosome));
    }
    let item = alt((
        observation::unsupported,
        detailed,
        derivative.map(Item::Derivative),
        neo.map(Item::Neo),
        marker,
        refuse(
            RefusalCode::Iscn(IscnCode::EventUnsupported),
            unsupported_event,
        ),
        rearrangement.map(Item::Rearrangement),
        chromosome.map(Item::Whole),
    ))
    .parse_next(input)?;
    Ok(item)
}

fn unsupported_event(input: &mut Input<'_>) -> Result<()> {
    step(input)?;
    preceded(
        take_while(0.., |c: char| c.is_ascii_digit() || "?~∼-".contains(c)),
        take_while(1.., |c: char| c.is_ascii_lowercase()).verify(|marker: &str| {
            [
                "inc", "ace", "chre", "chrb", "chrg", "cht", "chtdel", "pcc", "pcd", "sce", "rec",
                "tas", "tr", "cx", "fem", "qr", "dim", "min",
            ]
            .contains(&marker)
        }),
    )
    .void()
    .parse_next(input)
}

pub(super) fn detailed<T>(input: &mut Input<'_>) -> Result<T> {
    refuse(
        RefusalCode::Iscn(IscnCode::DetailedUnsupported),
        alt(("::", "→", "->")),
    )
    .parse_next(input)
}

pub(crate) fn chromosome(input: &mut Input<'_>) -> Result<Chromosome> {
    step(input)?;
    alt((
        'X'.value(Chromosome::X),
        'Y'.value(Chromosome::Y),
        '?'.value(Chromosome::Unknown),
        refuse(RefusalCode::Iscn(IscnCode::ChromosomeUnsupported), 'v'),
        decimal
            .verify(|n: &u8| (1..=22).contains(n))
            .map(Chromosome::Autosome),
    ))
    .context(expect(
        IscnCode::ChromosomeInvalid,
        "chromosome 1 through 22, X, Y or ?",
    ))
    .parse_next(input)
}

/// Everyday band-parsing options allowed for a specific rearrangement kind.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BandRules {
    /// Whether a hyphen between two bands writes an uncertain breakpoint range.
    pub(crate) hyphen: bool,
    /// Whether a bare arm (`p` or `q`) without a band number stands for `p?` or `q?`.
    pub(crate) bare_arm: bool,
}

impl BandRules {
    pub(crate) const STRICT: Self = Self {
        hyphen: false,
        bare_arm: false,
    };
}

/// Reads the bands of one chromosome according to the caller's rules.
pub(crate) fn breakpoint_group(
    rules: BandRules,
) -> impl FnMut(&mut Input<'_>) -> Result<Vec<Breakpoint>> {
    move |input: &mut Input<'_>| {
        step(input)?;
        repeat(1.., |input: &mut Input<'_>| breakpoint(input, rules))
            .context(expect(IscnCode::BreakpointInvalid, "breakpoint"))
            .parse_next(input)
    }
}

fn breakpoint(input: &mut Input<'_>, rules: BandRules) -> Result<Breakpoint> {
    step(input)?;
    alt((detailed, |input: &mut Input<'_>| {
        breakpoint_body(input, rules)
    }))
    .context(expect(
        IscnCode::BreakpointInvalid,
        "band, terminal or centromere",
    ))
    .parse_next(input)
}

fn breakpoint_body(input: &mut Input<'_>, rules: BandRules) -> Result<Breakpoint> {
    let point = site_with_arm(input, None, rules.bare_arm)?;
    let arm = match &point.location {
        SiteKind::Band(arm, _) | SiteKind::Arm(arm) | SiteKind::Terminal(arm) => Some(*arm),
        _ => None,
    };
    if input.state.everyday && !rules.hyphen {
        // The band range of a deletion or a duplication, or one unsure break. The text doesn't say.
        opt(refuse::<_, ()>(
            RefusalCode::Alteration(AlterationCode::RangeUnsupported),
            terminated(
                '-',
                peek(|input: &mut Input<'_>| site_with_arm(input, arm, rules.bare_arm)),
            ),
        ))
        .parse_next(input)?;
    }
    let alternative = opt(alt((
        preceded(
            " or ",
            cut_err(|input: &mut Input<'_>| site_with_arm(input, None, rules.bare_arm)),
        )
        .map(Alternative::Or),
        preceded(
            alt((
                one_of(['~', '∼']).void(),
                // An arrow is detailed notation, refused by its own code.
                ('-', not('>')).verify(|_| rules.hyphen).void(),
            )),
            cut_err(|input: &mut Input<'_>| {
                (|input: &mut Input<'_>| site_with_arm(input, arm, rules.bare_arm))
                    .verify(|end: &Site| point.location != end.location)
                    .parse_next(input)
            }),
        )
        .map(Alternative::Range),
    )))
    .parse_next(input)?;
    Ok(Breakpoint {
        site: point,
        alternative,
    })
}

pub(super) fn site(input: &mut Input<'_>) -> Result<Site> {
    site_with_arm(input, None, false)
}

fn site_with_arm(input: &mut Input<'_>, inherited: Option<Arm>, allow_bare: bool) -> Result<Site> {
    step(input)?;
    let prefix = opt('?').parse_next(input)?.is_some();
    let mut location = alt((
        "cen".value((SiteKind::Centromere, false)),
        |input: &mut Input<'_>| {
            let arm = Arm::parse(input)?;
            arm_site(input, arm, allow_bare)
        },
        |input: &mut Input<'_>| {
            let Some(arm) = inherited else {
                return winnow::combinator::fail.parse_next(input);
            };
            band_site(input, arm)
        },
    ));
    let location = if prefix {
        opt(location).parse_next(input)?
    } else {
        Some(location.parse_next(input)?)
    };
    let Some((location, inside)) = location else {
        return winnow::combinator::empty
            .verify(|_| prefix)
            .value(Site {
                location: SiteKind::Unknown,
                uncertain: false,
            })
            .parse_next(input);
    };
    let suffix = opt('?').parse_next(input)?.is_some();
    Ok(Site {
        location,
        uncertain: prefix || inside || suffix,
    })
}

fn arm_site(input: &mut Input<'_>, arm: Arm, allow_bare: bool) -> Result<(SiteKind, bool)> {
    alt((
        |input: &mut Input<'_>| band_site(input, arm),
        "ter".value((SiteKind::Terminal(arm), false)),
        preceded('?', |input: &mut Input<'_>| band_site(input, arm)).map(|(site, _)| (site, true)),
        '?'.value((SiteKind::Arm(arm), false)),
        |input: &mut Input<'_>| bare_arm(input, arm, allow_bare),
    ))
    .parse_next(input)
}

fn bare_arm(input: &mut Input<'_>, arm: Arm, allow_bare: bool) -> Result<(SiteKind, bool)> {
    if allow_bare
        && input
            .as_bytes()
            .first()
            .is_none_or(|b| matches!(b, b')' | b';' | b'p' | b'q' | b'?' | b'~' | b'-' | b' '))
    {
        Ok((SiteKind::Arm(arm), false))
    } else {
        winnow::combinator::fail.parse_next(input)
    }
}

fn band_site(input: &mut Input<'_>, arm: Arm) -> Result<(SiteKind, bool)> {
    alt((
        (one_of('0'..='9'), '?', one_of('0'..='9'), subband)
            .verify_map(|(region, _, digit, sub)| {
                Band::new(region as u8 - b'0', Some(digit as u8 - b'0'), sub)
            })
            .map(|band| (SiteKind::Band(arm, band), true)),
        band.map(|band| (SiteKind::Band(arm, band), false)),
    ))
    .parse_next(input)
}

fn band(input: &mut Input<'_>) -> Result<Band> {
    step(input)?;
    (
        one_of('0'..='9'),
        one_of(|c: char| c.is_ascii_digit() || c == '?'),
        not(one_of('0'..='9')),
        subband,
    )
        .verify_map(|(region, digit, _, sub)| {
            Band::new(
                region as u8 - b'0',
                (digit != '?').then_some(digit as u8 - b'0'),
                sub,
            )
        })
        .parse_next(input)
}

fn subband(input: &mut Input<'_>) -> Result<Option<u8>> {
    opt(preceded(
        '.',
        cut_err(digit1.verify_map(|s: &str| {
            if s.starts_with('0') || s.len() > 2 {
                None
            } else {
                s.parse().ok()
            }
        })),
    ))
    .parse_next(input)
}
