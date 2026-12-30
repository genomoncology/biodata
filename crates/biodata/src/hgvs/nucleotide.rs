//! HGVS nucleotide changes.
use super::{Departure, HgvsCode, Nucleotide, Nucleotides};

use crate::Position1;
use crate::outcome::RefusalCode;
use crate::parse::{Expect, Input, Result, decimal, refuse, reject, step};
use std::fmt;
use std::num::{NonZeroI32, NonZeroU32};
use winnow::Parser;
use winnow::combinator::{alt, cut_err, delimited, opt, preceded, repeat, terminated};
use winnow::token::{any, one_of};

/// A nucleotide change.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NaChange {
    /// The sequence kind.
    pub molecule: Molecule,
    /// What changed.
    pub body: NaBody,
}

crate::table::text_table!(Molecule, "The kind of sequence.", |text| text, {
    Genomic => "g.",
    Coding => "c.",
    Noncoding => "n.",
    Rna => "r.",
    Mitochondrial => "m.",
    Circular => "o.",
}, "snake_case");

/// What a nucleotide description states.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum NaBody {
    /// An edit at a location.
    Edit {
        /// The edited positions.
        location: Location,
        /// The sequence edit.
        edit: NaEdit,
    },
    /// A whole sequence outcome.
    Whole(Whole),
}

crate::table::text_table!(Whole, "A whole sequence outcome.", |text| text, {
    Unknown => "?",
    Same => "=",
    NoProduct => "0",
    Splice => "spl",
}, "snake_case");

/// Where an edit applies.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Location {
    /// One position.
    Point(Position),
    /// A range with two definite nucleotide endpoints.
    Range(Position, Position),
    /// A range with uncertain bounds.
    Uncertain {
        /// Start bound.
        start: Bound,
        /// End bound.
        end: Bound,
    },
}

/// One bound of a location.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(
    feature = "schema",
    derive(schemars::JsonSchema),
    schemars(rename = "HgvsBound")
)]
pub enum Bound {
    /// An exact bound.
    Exact(Position),
    /// A bound between two positions.
    Between(Position, Position),
}

/// One position.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Position {
    /// The written nucleotide coordinate before applying any intronic offset.
    pub anchor: PositionAnchor,
    /// Signed distance in nucleotides from the anchor into an intron, when written.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub offset: Option<NonZeroI32>,
}

/// A checked coding or noncoding transcript anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Anchor {
    /// A position before the coding start.
    Upstream {
        /// One-based distance before the coding start.
        distance: Position1,
    },
    /// A position inside the coding sequence.
    Coding {
        /// One-based coding position.
        position: Position1,
    },
    /// A position after the coding stop.
    Downstream {
        /// One-based distance after the coding stop.
        distance: Position1,
    },
    /// A position on a noncoding transcript.
    Noncoding {
        /// One-based noncoding transcript position.
        position: Position1,
    },
}

/// An HGVS grammar position, including locations outside c. and n. notation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionAnchor {
    /// A known c. or n. transcript anchor.
    Transcript(Anchor),
    /// A numbered position in another molecule notation.
    Absolute(Position1),
    /// A numbered RNA grammar position with no assigned transcript anchor.
    Rna(Position1),
    /// A written negative position outside c. and n. notation.
    Upstream(Position1),
    /// A written negative RNA grammar position.
    RnaUpstream(Position1),
    /// A written stop-relative position outside c. and n. notation.
    Downstream(Position1),
    /// A written stop-relative RNA grammar position.
    RnaDownstream(Position1),
    /// `?`, which does not identify a known anchor.
    Unknown,
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for PositionAnchor {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "PositionAnchor".into()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        // Transcript anchors already have tagged object shapes. Add the
        // other wire forms alongside those objects in the same union.
        let mut schema = Anchor::json_schema(generator);
        if let Some(choices) = schema
            .get_mut("oneOf")
            .and_then(|value| value.as_array_mut())
        {
            for (field, description) in [
                ("number", "Written one-based nucleotide position."),
                (
                    "upstream",
                    "Number of nucleotides before the reference point.",
                ),
                ("after_stop", "Number of nucleotides after the stop."),
            ] {
                let mut properties = std::collections::BTreeMap::new();
                let mut position = generator.subschema_for::<Position1>();
                position.insert("description".into(), description.into());
                properties.insert(field, position);
                choices.push(
                    schemars::json_schema!({
                        "type": "object",
                        "properties": properties,
                        "required": [field],
                        "additionalProperties": false
                    })
                    .to_value(),
                );
            }
            choices.push(schemars::json_schema!({ "const": "unknown" }).to_value());
        }
        schema
    }
}

#[cfg(feature = "serde")]
#[cfg(feature = "serde")]
impl serde::Serialize for PositionAnchor {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Self::Transcript(anchor) => serde::Serialize::serialize(anchor, serializer),
            Self::Absolute(position) | Self::Rna(position) => {
                serializer.serialize_newtype_variant("PositionAnchor", 0, "number", &position.get())
            }
            Self::Upstream(distance) | Self::RnaUpstream(distance) => serializer
                .serialize_newtype_variant("PositionAnchor", 1, "upstream", &distance.get()),
            Self::Downstream(distance) | Self::RnaDownstream(distance) => serializer
                .serialize_newtype_variant("PositionAnchor", 2, "after_stop", &distance.get()),
            Self::Unknown => serializer.serialize_unit_variant("PositionAnchor", 3, "unknown"),
        }
    }
}

/// A nucleotide edit.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum NaEdit {
    /// One base replaced by another.
    Substitution {
        /// Reference base.
        from: Nucleotide,
        /// Replacement base.
        to: Nucleotide,
    },
    /// Deleted bases, if stated.
    Deletion(Option<Nucleotides>),
    /// Duplicated bases, if stated.
    Duplication(Option<Nucleotides>),
    /// Inserted bases, if stated. Strict [`crate::hgvs::parse`] always supplies bases and never
    /// returns `None`; `None` only occurs in everyday alteration shorthand beside a protein change.
    Insertion(Option<Nucleotides>),
    /// Replacement bases.
    Delins {
        /// Deleted bases, when stated.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        deleted: Option<Nucleotides>,
        /// Inserted replacement bases.
        inserted: Nucleotides,
    },
    /// Inverted sequence.
    Inversion,
    /// One repeated DNA unit with an exact total copy count.
    Repeat {
        /// Written unit, omitted when only a range is given.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        unit: Option<Nucleotides>,
        /// Total copies in the described sequence.
        count: NonZeroU32,
    },
    /// Unchanged sequence with the reference base, if stated.
    Same(Option<Nucleotide>),
    /// Unknown change.
    Unknown,
}

crate::table::codes! {
/// Refusals of nucleotide forms.
pub enum NaCode {
    /// An offset of unknown magnitude in an intron.
    UnknownOffsetUnsupported => "hgvs.unknown_offset.unsupported",
    /// A range crossing the origin of a circular reference.
    CircularRangeUnsupported => "hgvs.circular_range.unsupported",
    /// A chromosome end in place of a numeric coordinate.
    TelomereUnsupported => "hgvs.telomere.unsupported",
    /// Copy number in braces.
    CopyNumberUnsupported => "hgvs.copy_number.unsupported",
    /// A methylation change or measurement.
    MethylationUnsupported => "hgvs.methylation.unsupported",
    /// A deletion described by its length.
    DeletedLengthUnsupported => "hgvs.deleted_length.unsupported",
    /// An edit is malformed.
    EditInvalid => "hgvs.edit.invalid",
    /// A ranged identity with stated bases has unresolved compatibility.
    RangeIdentityUnsupported => "hgvs.range_identity.unsupported",
    /// A position is malformed.
    PositionInvalid => "hgvs.position.invalid",
    /// A base is malformed.
    BaseInvalid => "hgvs.base.invalid",
    /// An allele is not supported.
    AlleleUnsupported => "hgvs.allele.unsupported",
    /// A mosaic is not supported.
    MosaicUnsupported => "hgvs.mosaic.unsupported",
    /// A chimera is not supported.
    ChimericUnsupported => "hgvs.chimeric.unsupported",
    /// A fusion is not supported.
    FusionUnsupported => "hgvs.fusion.unsupported",
    /// A conversion is not supported.
    ConversionUnsupported => "hgvs.conversion.unsupported",
    /// A repeat is not supported.
    RepeatUnsupported => "hgvs.repeat.unsupported",
    /// An inserted length is not supported.
    InsertedLengthUnsupported => "hgvs.inserted_length.unsupported",
    /// An uncertain no-product RNA outcome is not supported.
    RnaOutcomeUnsupported => "hgvs.rna_outcome.unsupported",
    /// Fully unknown inversion bounds have unresolved grammar.
    UnknownInversionUnsupported => "hgvs.unknown_inversion.unsupported",
    /// An inserted reference is not supported.
    InsertedReferenceUnsupported => "hgvs.inserted_reference.unsupported",
}
}

const EDIT: Expect = Expect {
    code: RefusalCode::Nucleotide(NaCode::EditInvalid),
    label: "edit",
};
const POSITION: Expect = Expect {
    code: RefusalCode::Nucleotide(NaCode::PositionInvalid),
    label: "position",
};
const BASE: Expect = Expect {
    code: RefusalCode::Nucleotide(NaCode::BaseInvalid),
    label: "base",
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BareInsertion {
    None,
    BeforeProtein,
    AfterProtein,
}

pub(crate) fn change_for_alteration(
    input: &mut Input<'_>,
    bare_insertion: BareInsertion,
) -> Result<(NaChange, bool)> {
    change_with_options(input, None, bare_insertion)
}

#[derive(Default)]
pub(super) struct SignedPositions {
    pub(super) departure: Option<Departure>,
    pub(super) omitted: Vec<std::ops::Range<usize>>,
}

pub(super) type Signs<'a> = Option<&'a mut SignedPositions>;

pub(super) fn change_with_positions(
    input: &mut Input<'_>,
    signs: Signs<'_>,
) -> Result<(NaChange, bool)> {
    change_with_options(input, signs, BareInsertion::None)
}

fn change_with_options(
    input: &mut Input<'_>,
    mut signs: Signs<'_>,
    bare_insertion: BareInsertion,
) -> Result<(NaChange, bool)> {
    step(input)?;
    let molecule = alt((
        Molecule::parse,
        refuse(RefusalCode::Nucleotide(NaCode::AlleleUnsupported), "["),
    ))
    .parse_next(input)?;
    let (body, predicted) = cut_err(|i: &mut Input<'_>| {
        predicted_body(i, molecule, signs.as_deref_mut(), bare_insertion)
    })
    .context(EDIT)
    .parse_next(input)?;
    Ok((NaChange { molecule, body }, predicted))
}

fn predicted_body(
    input: &mut Input<'_>,
    molecule: Molecule,
    mut signs: Signs<'_>,
    bare_insertion: BareInsertion,
) -> Result<(NaBody, bool)> {
    let remaining: &str = input;
    // Only the matching close belongs to this opening. A caller's closing
    // parenthesis must not turn an uncertain location into a predicted body.
    let mut depth = 0;
    let mut predicted = false;
    if remaining.starts_with('(') {
        // Retain the malformed-prediction refusal when its outer close is missing.
        predicted = remaining.ends_with(')');
        for (index, byte) in remaining.bytes().enumerate() {
            match byte {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                predicted = remaining
                    .get(index + 1..)
                    .is_some_and(|tail| tail.is_empty() || tail.starts_with([')', ' ']));
                break;
            }
        }
    }
    if predicted {
        delimited(
            '(',
            |i: &mut Input<'_>| body(i, molecule, true, signs.as_deref_mut(), BareInsertion::None),
            cut_err(')'),
        )
        .parse_next(input)
        .map(|body| (body, true))
    } else {
        body(input, molecule, false, signs, bare_insertion).map(|body| (body, false))
    }
}

fn unsupported(input: &mut Input<'_>) -> Result<()> {
    alt((
        refuse(RefusalCode::Nucleotide(NaCode::AlleleUnsupported), "(;)"),
        refuse(RefusalCode::Nucleotide(NaCode::ChimericUnsupported), "//"),
        refuse(RefusalCode::Nucleotide(NaCode::MosaicUnsupported), "/"),
        refuse(RefusalCode::Nucleotide(NaCode::FusionUnsupported), "::"),
        refuse(
            RefusalCode::Nucleotide(NaCode::ConversionUnsupported),
            "con",
        ),
        ().value(()),
    ))
    .parse_next(input)
}

#[expect(
    clippy::too_many_lines,
    reason = "preserve the reviewed parser layout and hot-path behavior"
)]
fn body(
    input: &mut Input<'_>,
    molecule: Molecule,
    predicted: bool,
    mut signs: Signs<'_>,
    bare_insertion: BareInsertion,
) -> Result<NaBody> {
    step(input)?;
    opt(refuse::<_, ()>(
        RefusalCode::Nucleotide(NaCode::AlleleUnsupported),
        "[",
    ))
    .parse_next(input)?;
    unsupported(input)?;
    if molecule == Molecule::Rna {
        opt(refuse::<_, ()>(
            RefusalCode::Nucleotide(NaCode::RnaOutcomeUnsupported),
            "0?",
        ))
        .parse_next(input)?;
    }
    opt(preceded(
        alt(("pter", "qter")),
        preceded(
            winnow::token::take_until(0.., "::"),
            refuse::<_, ()>(RefusalCode::Nucleotide(NaCode::FusionUnsupported), "::"),
        ),
    ))
    .parse_next(input)?;
    let whole = Whole::parse.verify(|whole| {
        molecule == Molecule::Rna || !matches!(whole, Whole::NoProduct | Whole::Splice)
    });
    let everyday = input.state.everyday;
    // A whole outcome must end the body, before a prediction's closing parenthesis
    // or a space separating another part in alteration shorthand.
    let whole = opt(terminated(
        whole,
        winnow::combinator::peek(alt((
            winnow::combinator::eof.void(),
            ")".void(),
            ' '.verify(move |_| everyday).void(),
        ))),
    ))
    .parse_next(input)?;
    if let Some(whole) = whole {
        return Ok(NaBody::Whole(whole));
    }
    let (location, written) =
        (|i: &mut Input<'_>| location_with_positions(i, molecule, signs.as_deref_mut()))
            .context(POSITION)
            .with_taken()
            .parse_next(input)?;
    unsupported(input)?;
    if matches!(location, Location::Range(_, _)) {
        let remaining: &str = input;
        let asserted = remaining.strip_suffix('=').or_else(|| {
            if predicted {
                remaining.strip_suffix("=)")
            } else {
                None
            }
        });
        if asserted.is_some_and(|bases| {
            bases.len() > 1
                && bases
                    .chars()
                    .all(|base| Nucleotide::from_letter(base).is_some())
        }) {
            return refuse(
                RefusalCode::Nucleotide(NaCode::RangeIdentityUnsupported),
                winnow::ascii::alpha1,
            )
            .parse_next(input);
        }
    }
    step(input)?;
    let edit = match exact_repeat(input, molecule, &location, written)? {
        Some(repeat) => repeat,
        None => edit(input, molecule, bare_insertion)?,
    };
    unsupported(input)?;
    if matches!(
        location,
        Location::Point(Position {
            anchor: PositionAnchor::Unknown,
            ..
        })
    ) && matches!(edit, NaEdit::Unknown)
    {
        return reject(input, Some(EDIT));
    }
    if matches!(edit, NaEdit::Inversion) {
        if matches!(&location, Location::Point(_)) {
            return reject(input, Some(EDIT));
        }
        // Known equal endpoints already fail location parsing. Equal unknown
        // tokens do not establish a single coordinate or a valid inversion.
        if matches!(&location, Location::Range(a, b) if a == b)
            || matches!(&location, Location::Uncertain { start, end }
                if start == end && matches!(start, Bound::Between(a, b) if a == b))
        {
            return refuse(
                RefusalCode::Nucleotide(NaCode::UnknownInversionUnsupported),
                winnow::combinator::empty,
            )
            .parse_next(input);
        }
    }
    let insertion = match &location {
        Location::Range(a, b) => distance(a, b).is_some_and(|d| d.adjacent),
        Location::Uncertain { start, end } if start == end => {
            matches!(start, Bound::Between(a, b) if distance(a, b).is_some())
        }
        _ => false,
    };
    if matches!(edit, NaEdit::Insertion(_)) && !insertion {
        return reject(input, Some(EDIT));
    }
    let stated = match &edit {
        NaEdit::Deletion(bases) | NaEdit::Duplication(bases) => bases.as_ref(),
        NaEdit::Delins { deleted, .. } => deleted.as_ref(),
        _ => None,
    };
    let length = location_length(&location);
    if let NaEdit::Repeat {
        unit: Some(unit), ..
    } = &edit
        && matches!(location, Location::Range(..))
        && length.is_some_and(|n| n % unit.as_slice().len() as i64 != 0)
    {
        return reject(input, Some(EDIT));
    }
    if stated.is_some_and(|bases| length.is_some_and(|n| n != bases.as_slice().len() as i64)) {
        return reject(input, Some(EDIT));
    }
    Ok(NaBody::Edit { location, edit })
}

pub(super) fn location_length(location: &Location) -> Option<i64> {
    match location {
        Location::Point(p) => distance(p, p).and_then(|d| d.steps),
        Location::Range(a, b) => distance(a, b).and_then(|d| d.steps),
        Location::Uncertain { .. } => None,
    }
    .map(|steps| steps + 1)
}

pub(super) fn position(input: &mut Input<'_>, molecule: Molecule) -> Result<Position> {
    step(input)?;
    let anchor = anchor(input, molecule)?;
    let offset = offset(input, molecule)?;
    Ok(Position { anchor, offset })
}

fn anchor(input: &mut Input<'_>, molecule: Molecule) -> Result<PositionAnchor> {
    let positive = || decimal::<u32>.verify_map(|n| Position1::new(n).ok());
    alt((
        preceded('-', cut_err(positive())).map(|distance| {
            if molecule == Molecule::Coding {
                PositionAnchor::Transcript(Anchor::Upstream { distance })
            } else if molecule == Molecule::Rna {
                PositionAnchor::RnaUpstream(distance)
            } else {
                PositionAnchor::Upstream(distance)
            }
        }),
        preceded('*', cut_err(positive()))
            .verify(|_| matches!(molecule, Molecule::Coding | Molecule::Rna))
            .map(|distance| {
                if molecule == Molecule::Coding {
                    PositionAnchor::Transcript(Anchor::Downstream { distance })
                } else {
                    PositionAnchor::RnaDownstream(distance)
                }
            }),
        '?'.value(PositionAnchor::Unknown),
        positive().map(|position| match molecule {
            Molecule::Coding => PositionAnchor::Transcript(Anchor::Coding { position }),
            Molecule::Noncoding => PositionAnchor::Transcript(Anchor::Noncoding { position }),
            Molecule::Rna => PositionAnchor::Rna(position),
            _ => PositionAnchor::Absolute(position),
        }),
    ))
    .parse_next(input)
}

fn offset(input: &mut Input<'_>, molecule: Molecule) -> Result<Option<NonZeroI32>> {
    let offset = opt((
        one_of(['+', '-']),
        cut_err(decimal::<i32>.verify(|n| *n > 0)).context(POSITION),
    )
        .map(|(sign, n)| NonZeroI32::new(if sign == '-' { -n } else { n })))
    .verify(|offset| {
        offset.is_none()
            || matches!(
                molecule,
                Molecule::Coding | Molecule::Noncoding | Molecule::Rna
            )
    })
    .parse_next(input)?
    .flatten();
    Ok(offset)
}

// Only exact endpoints can carry a sign departure. The two positions
// inside a parenthesized bound still use the strict grammar.
fn exact_position(input: &mut Input<'_>, molecule: Molecule, signs: Signs<'_>) -> Result<Position> {
    let Some(signs) = signs else {
        return position(input, molecule);
    };
    step(input)?;
    let plus = opt('+'.with_span()).parse_next(input)?;
    let anchor = anchor(input, molecule)?;
    let signed = if let Some((sign, span)) = plus {
        Some((Departure::LeadingPlus { sign }, span))
    } else {
        // A longer decimal such as +01 is an ordinary nonzero offset.
        opt(terminated(
            terminated(one_of(['+', '-']), '0'),
            winnow::combinator::not(winnow::ascii::digit1),
        )
        .with_span())
        .parse_next(input)?
        .map(|(sign, span)| (Departure::ZeroOffset { sign }, span))
    };
    let Some((departure, span)) = signed else {
        return Ok(Position {
            anchor,
            offset: offset(input, molecule)?,
        });
    };
    if !matches!(
        anchor,
        PositionAnchor::Transcript(Anchor::Coding { .. } | Anchor::Noncoding { .. })
            | PositionAnchor::Rna(_)
    ) || signs
        .departure
        .as_ref()
        .is_some_and(|first| first != &departure)
    {
        return reject(input, Some(POSITION));
    }
    signs.departure = Some(departure);
    signs.omitted.push(span);
    Ok(Position {
        anchor,
        offset: None,
    })
}

fn bound(input: &mut Input<'_>, molecule: Molecule, mut signs: Signs<'_>) -> Result<Bound> {
    step(input)?;
    alt((
        delimited(
            '(',
            cut_err((
                |i: &mut Input<'_>| position(i, molecule),
                '_',
                |i: &mut Input<'_>| position(i, molecule),
            )),
            cut_err(')'),
        )
        .verify(|(a, _, b)| distance(a, b).is_none_or(|d| d.order.is_lt()))
        .map(|(a, _, b)| Bound::Between(a, b)),
        (|i: &mut Input<'_>| exact_position(i, molecule, signs.as_deref_mut())).map(Bound::Exact),
    ))
    .parse_next(input)
}

pub(super) fn location(input: &mut Input<'_>, molecule: Molecule) -> Result<Location> {
    location_with_positions(input, molecule, None)
}

fn location_with_positions(
    input: &mut Input<'_>,
    molecule: Molecule,
    mut signs: Signs<'_>,
) -> Result<Location> {
    step(input)?;
    let start = bound(input, molecule, signs.as_deref_mut())?;
    // After an intronic start, +N could repeat the offset anchor or name a new base.
    if signs.is_some()
        && match &start {
            Bound::Exact(a) => a.offset.is_some(),
            Bound::Between(a, b) => a.offset.is_some() || b.offset.is_some(),
        }
    {
        opt(refuse::<_, ()>(
            RefusalCode::Hgvs(HgvsCode::AmbiguousRewriteInvalid),
            "_+",
        ))
        .parse_next(input)?;
    }
    let end = opt(preceded(
        '_',
        cut_err(|i: &mut Input<'_>| bound(i, molecule, signs.as_deref_mut())),
    ))
    .parse_next(input)?;
    // Refuse disjoint reversed bounds without guessing within overlapping uncertainty.
    let earliest = match &start {
        Bound::Exact(position) | Bound::Between(position, _) => position,
    };
    let latest = end.as_ref().map(|bound| match bound {
        Bound::Exact(position) | Bound::Between(_, position) => position,
    });
    if latest.is_some_and(|latest| distance(earliest, latest).is_some_and(|d| !d.order.is_lt())) {
        return reject(input, Some(POSITION));
    }
    Ok(match (start, end) {
        (Bound::Exact(a), None) => Location::Point(a),
        (Bound::Exact(a), Some(Bound::Exact(b))) => Location::Range(a, b),
        (start, end) => Location::Uncertain {
            start: start.clone(),
            end: end.unwrap_or(start),
        },
    })
}

struct PositionDistance {
    order: std::cmp::Ordering,
    steps: Option<i64>,
    adjacent: bool,
}

// Ordering is known across coding anchors even when sequence context is needed
// for a distance. Offsets order positions only within their own anchor.
fn distance(a: &Position, b: &Position) -> Option<PositionDistance> {
    fn anchor(anchor: PositionAnchor) -> Option<(u8, i64)> {
        match anchor {
            PositionAnchor::Transcript(Anchor::Upstream { distance })
            | PositionAnchor::Upstream(distance)
            | PositionAnchor::RnaUpstream(distance) => Some((0, -i64::from(distance.get()))),
            PositionAnchor::Transcript(
                Anchor::Coding { position } | Anchor::Noncoding { position },
            )
            | PositionAnchor::Absolute(position)
            | PositionAnchor::Rna(position) => Some((1, i64::from(position.get()))),
            PositionAnchor::Transcript(Anchor::Downstream { distance })
            | PositionAnchor::Downstream(distance)
            | PositionAnchor::RnaDownstream(distance) => Some((2, i64::from(distance.get()))),
            PositionAnchor::Unknown => None,
        }
    }
    let left = anchor(a.anchor)?;
    let right = anchor(b.anchor)?;
    let offset = |p: &Position| i64::from(p.offset.map_or(0, NonZeroI32::get));
    let order = (left, offset(a)).cmp(&(right, offset(b)));
    let steps = if a.anchor == b.anchor {
        Some(offset(b) - offset(a))
    } else if a.offset.is_none() && b.offset.is_none() {
        match (left.0, right.0) {
            (x, y) if x == y => Some(right.1 - left.1),
            (0, 1) => Some(right.1 - left.1 - 1),
            (1, 0) => Some(right.1 - left.1 + 1),
            _ => None,
        }
    } else {
        None
    };
    let adjacent = steps.map_or(
        a.offset.is_some()
            || b.offset.is_some()
            || matches!(
                (a.anchor, b.anchor),
                (PositionAnchor::Transcript(Anchor::Coding { .. }), PositionAnchor::Transcript(Anchor::Downstream { distance }))
                    | (PositionAnchor::Rna(_), PositionAnchor::RnaDownstream(distance))
                    if distance.get() == 1
            ),
        |steps| steps == 1,
    );
    Some(PositionDistance {
        order,
        steps,
        adjacent,
    })
}

pub(super) fn same_intron(left: &Position, right: &Position) -> bool {
    let anchor = |p: &Position| Position {
        anchor: p.anchor,
        offset: None,
    };
    left.offset.is_some_and(|n| n.get() > 0)
        && right.offset.is_some_and(|n| n.get() < 0)
        && distance(&anchor(left), &anchor(right)).is_some_and(|d| d.steps == Some(1))
}

fn nucleotide(input: &mut Input<'_>, molecule: Molecule) -> Result<Nucleotide> {
    step(input)?;
    if molecule != Molecule::Rna {
        return any
            .verify_map(Nucleotide::from_letter)
            .context(BASE)
            .parse_next(input);
    }
    any.verify_map(|c: char| {
        if !c.is_ascii_lowercase() || c == 't' {
            return None;
        }
        Nucleotide::from_rna_letter(c.to_ascii_uppercase())
    })
    .context(BASE)
    .parse_next(input)
}

pub(super) fn bases(input: &mut Input<'_>, molecule: Molecule) -> Result<Nucleotides> {
    repeat(1.., |i: &mut Input<'_>| nucleotide(i, molecule))
        .fold(Vec::new, |mut values, base| {
            values.push(base);
            values
        })
        .verify_map(|values: Vec<Nucleotide>| Nucleotides::from_nucleotides(values))
        .parse_next(input)
}

fn inserted(input: &mut Input<'_>, molecule: Molecule) -> Result<Nucleotides> {
    alt((
        refuse(
            RefusalCode::Nucleotide(NaCode::InsertedLengthUnsupported),
            "(",
        ),
        refuse(
            RefusalCode::Nucleotide(NaCode::InsertedReferenceUnsupported),
            "[",
        ),
        |i: &mut Input<'_>| bases(i, molecule),
    ))
    .parse_next(input)
    .and_then(|value| {
        opt(refuse::<_, ()>(
            RefusalCode::Nucleotide(NaCode::InsertedLengthUnsupported),
            "[",
        ))
        .parse_next(input)?;
        Ok(value)
    })
}

fn allows_bare_insertion(tail: &str, mode: BareInsertion) -> bool {
    match mode {
        BareInsertion::None => false,
        BareInsertion::BeforeProtein => {
            tail.starts_with(' ') && {
                let rest = tail.trim_start_matches(' ');
                !rest.is_empty() && !crate::alteration::starts_with_origin(rest)
            }
        }
        BareInsertion::AfterProtein => {
            tail.is_empty()
                || (tail.starts_with(' ') && {
                    let rest = tail.trim_start_matches(' ');
                    rest.is_empty() || crate::alteration::starts_with_origin(rest)
                })
        }
    }
}

// Look ahead before consuming any part of a repeat. Other bracketed forms
// keep their original refusal at the opening bracket.
fn exact_repeat(
    input: &mut Input<'_>,
    molecule: Molecule,
    location: &Location,
    written: &str,
) -> Result<Option<NaEdit>> {
    if matches!(molecule, Molecule::Rna | Molecule::Circular) {
        return Ok(None);
    }
    let text: &str = input;
    let Some((letters, rest)) = text.split_once('[') else {
        return Ok(None);
    };
    let Some((digits, tail)) = rest.split_once(']') else {
        return Ok(None);
    };
    if !letters
        .chars()
        .all(|c| Nucleotide::from_letter(c).is_some())
        || !tail.is_empty() && !tail.starts_with([')', ' '])
        || written
            .split(['_', '+', '-', '*'])
            .any(|n| n.starts_with('0'))
        || digits.starts_with('0')
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return Ok(None);
    }
    let Ok(count) = digits.parse::<NonZeroU32>() else {
        return Ok(None);
    };
    let start = match location {
        Location::Point(p) if !letters.is_empty() => p,
        Location::Range(a, b) if b.anchor != PositionAnchor::Unknown => a,
        _ => return Ok(None),
    };
    if start.anchor == PositionAnchor::Unknown
        || (matches!(
            start.anchor,
            PositionAnchor::Transcript(Anchor::Coding { .. })
        ) && start.offset.is_none()
            && !letters.len().is_multiple_of(3))
    {
        return Ok(None);
    }
    let unit = opt(|i: &mut Input<'_>| bases(i, molecule)).parse_next(input)?;
    delimited('[', winnow::ascii::digit1, ']').parse_next(input)?;
    Ok(Some(NaEdit::Repeat { unit, count }))
}

fn edit(
    input: &mut Input<'_>,
    molecule: Molecule,
    bare_insertion: BareInsertion,
) -> Result<NaEdit> {
    let edit = alt((
        refuse(RefusalCode::Nucleotide(NaCode::RepeatUnsupported), "["),
        preceded("del", |i: &mut Input<'_>| {
            let deleted = opt(|i: &mut Input<'_>| bases(i, molecule)).parse_next(i)?;
            if opt("ins").parse_next(i)?.is_some() {
                let inserted = cut_err(|i: &mut Input<'_>| inserted(i, molecule)).parse_next(i)?;
                Ok(NaEdit::Delins { deleted, inserted })
            } else {
                Ok(NaEdit::Deletion(deleted))
            }
        }),
        preceded("dup", opt(|i: &mut Input<'_>| bases(i, molecule))).map(NaEdit::Duplication),
        preceded("ins", |i: &mut Input<'_>| {
            if allows_bare_insertion(i, bare_insertion) {
                return Ok(NaEdit::Insertion(None));
            }
            cut_err(|i: &mut Input<'_>| inserted(i, molecule))
                .map(|bases| NaEdit::Insertion(Some(bases)))
                .parse_next(i)
        }),
        "inv".value(NaEdit::Inversion),
        "=".value(NaEdit::Same(None)),
        "?".value(NaEdit::Unknown),
        |i: &mut Input<'_>| {
            let from = nucleotide(i, molecule)?;
            opt(terminated(
                winnow::ascii::alpha1,
                winnow::combinator::peek("["),
            ))
            .parse_next(i)?;
            opt(refuse::<_, ()>(
                RefusalCode::Nucleotide(NaCode::RepeatUnsupported),
                "[",
            ))
            .parse_next(i)?;
            if opt('=').parse_next(i)?.is_some() {
                return Ok(NaEdit::Same(Some(from)));
            }
            cut_err('>').context(EDIT).parse_next(i)?;
            let to = cut_err(|i: &mut Input<'_>| nucleotide(i, molecule)).parse_next(i)?;
            if from == to {
                return reject(i, Some(EDIT));
            }
            Ok(NaEdit::Substitution { from, to })
        },
    ))
    .context(EDIT)
    .parse_next(input)?;
    Ok(edit)
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.anchor {
            PositionAnchor::Transcript(
                Anchor::Coding { position } | Anchor::Noncoding { position },
            )
            | PositionAnchor::Absolute(position)
            | PositionAnchor::Rna(position) => write!(f, "{}", position.get()),
            PositionAnchor::Transcript(Anchor::Upstream { distance })
            | PositionAnchor::Upstream(distance)
            | PositionAnchor::RnaUpstream(distance) => write!(f, "-{}", distance.get()),
            PositionAnchor::Transcript(Anchor::Downstream { distance })
            | PositionAnchor::Downstream(distance)
            | PositionAnchor::RnaDownstream(distance) => write!(f, "*{}", distance.get()),
            PositionAnchor::Unknown => f.write_str("?"),
        }?;
        if let Some(offset) = self.offset {
            write!(f, "{offset:+}")?;
        }
        Ok(())
    }
}
impl fmt::Display for Bound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exact(p) => write!(f, "{p}"),
            Self::Between(a, b) => write!(f, "({a}_{b})"),
        }
    }
}
impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Point(p) => write!(f, "{p}"),
            Self::Range(a, b) => write!(f, "{a}_{b}"),
            Self::Uncertain { start, end } if start == end => write!(f, "{start}"),
            Self::Uncertain { start, end } => write!(f, "{start}_{end}"),
        }
    }
}

impl NaChange {
    pub(super) fn render(
        &self,
        f: &mut fmt::Formatter<'_>,
        enclosing: (&str, &str),
    ) -> fmt::Result {
        write!(f, "{}", self.molecule)?;
        f.write_str(enclosing.0)?;
        match &self.body {
            NaBody::Whole(whole) => write!(f, "{whole}")?,
            NaBody::Edit { location, edit } => {
                write!(f, "{location}")?;
                match edit {
                    NaEdit::Substitution { from, to } => {
                        self.render_base(f, *from)?;
                        f.write_str(">")?;
                        self.render_base(f, *to)?;
                    }
                    NaEdit::Deletion(bases) | NaEdit::Duplication(bases) => {
                        f.write_str(if matches!(edit, NaEdit::Deletion(_)) {
                            "del"
                        } else {
                            "dup"
                        })?;
                        if let Some(bases) = bases {
                            self.render_bases(f, bases)?;
                        }
                    }
                    NaEdit::Insertion(bases) => {
                        f.write_str("ins")?;
                        if let Some(bases) = bases {
                            self.render_bases(f, bases)?;
                        }
                    }
                    NaEdit::Delins { deleted, inserted } => {
                        f.write_str("del")?;
                        if let Some(deleted) = deleted {
                            self.render_bases(f, deleted)?;
                        }
                        f.write_str("ins")?;
                        self.render_bases(f, inserted)?;
                    }
                    NaEdit::Inversion => f.write_str("inv")?,
                    NaEdit::Repeat { unit, count } => {
                        if let Some(unit) = unit {
                            self.render_bases(f, unit)?;
                        }
                        write!(f, "[{count}]")?;
                    }
                    NaEdit::Same(base) => {
                        if let Some(base) = base {
                            self.render_base(f, *base)?;
                        }
                        f.write_str("=")?;
                    }
                    NaEdit::Unknown => f.write_str("?")?,
                }
            }
        }
        f.write_str(enclosing.1)?;
        Ok(())
    }
    fn render_base(&self, f: &mut fmt::Formatter<'_>, base: Nucleotide) -> fmt::Result {
        let letter = base.to_string().chars().next().ok_or(fmt::Error)?;
        write!(
            f,
            "{}",
            if self.molecule == Molecule::Rna {
                letter.to_ascii_lowercase()
            } else {
                letter
            }
        )
    }
    fn render_bases(&self, f: &mut fmt::Formatter<'_>, bases: &Nucleotides) -> fmt::Result {
        for base in bases.as_slice() {
            self.render_base(f, *base)?;
        }
        Ok(())
    }
}
impl fmt::Display for NaChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.render(f, ("", ""))
    }
}
