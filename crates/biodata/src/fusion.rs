//! Names that the caller already knows describe a gene fusion.
use crate::gene_symbol::symbol_byte;
use crate::parse::{Input, Result, refuse, run};
use crate::{GeneSymbol, Parsed, RefusalCode};
use std::fmt;
use winnow::Parser;
use winnow::combinator::{opt, peek, preceded};
use winnow::token::{rest, take, take_while};

/// Sequence Ontology [gene_fusion](https://purl.obolibrary.org/obo/SO_0001565),
/// a variant in which two genes have joined.
pub const SO_CODE: &str = "SO:0001565";

crate::table::codes! {
/// Refusals of a fusion name.
pub enum FusionCode {
    /// No separator was present.
    SeparatorInvalid => "fusion.separator.invalid",
    /// No split produced two valid gene symbols.
    PartnerInvalid => "fusion.partner.invalid",
    /// More than one double colon was present.
    CountInvalid => "fusion.count.invalid",
}
}

/// The separator written between the genes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = crate::schema_pattern::closed_choice))]
pub enum Separator {
    /// An explicit `::` boundary.
    DoubleColon,
    /// A hyphen, which may also occur inside a symbol.
    Hyphen,
}

/// All possible readings of one fusion name, without gene resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Fusion {
    /// The punctuation between the two gene symbols.
    separator: Separator,
    /// Every valid pair of symbols in order of split position.
    candidates: Vec<(GeneSymbol, GeneSymbol)>,
    /// The exact text following the second gene symbol.
    unread: Box<str>,
}

impl Fusion {
    /// How the partners were separated.
    pub fn separator(&self) -> Separator {
        self.separator
    }

    /// Every valid pair, from the leftmost split to the rightmost.
    pub fn candidates(&self) -> &[(GeneSymbol, GeneSymbol)] {
        &self.candidates
    }

    /// The exact suffix after the second symbol, including any whitespace.
    pub fn unread(&self) -> &str {
        &self.unread
    }

    /// Return a pair only if exactly one split has two known genes.
    pub fn unique_known(
        &self,
        mut known: impl FnMut(&GeneSymbol) -> bool,
    ) -> Option<&(GeneSymbol, GeneSymbol)> {
        let mut matches = self.candidates.iter().filter(|(a, b)| known(a) && known(b));
        let pair = matches.next()?;
        matches.next().is_none().then_some(pair)
    }
}

impl fmt::Display for Fusion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Every split reconstructs the same text.
        let (left, right) = self.candidates.first().ok_or(fmt::Error)?;
        let separator = match self.separator {
            Separator::DoubleColon => "::",
            Separator::Hyphen => "-",
        };
        write!(f, "{left}{separator}{right}{}", self.unread)
    }
}

/// Read a fusion name. A double colon takes precedence over all hyphens.
/// A hyphenated symbol alone can look like a pair, so use this only for
/// known fusion text and check candidates with [`Fusion::unique_known`].
pub fn parse(text: &str) -> Parsed<Fusion> {
    run(text, fusion)
}

fn pair(left: &str, right: &str) -> Option<(GeneSymbol, GeneSymbol)> {
    Some((GeneSymbol::new(left).ok()?, GeneSymbol::new(right).ok()?))
}

fn fusion(input: &mut Input<'_>) -> Result<Fusion> {
    let symbol = || take_while(0.., |c: char| c.is_ascii() && symbol_byte(c as u8));
    let (left, right) = peek((symbol(), opt(preceded("::", symbol())))).parse_next(input)?;
    let len = left.len() + right.map_or(0, |s| 2 + s.len());
    let (separator, candidates) = if let Some(right) = right {
        (
            Separator::DoubleColon,
            pair(left, right).into_iter().collect::<Vec<_>>(),
        )
    } else {
        if !left.contains('-') {
            return refuse(RefusalCode::Fusion(FusionCode::SeparatorInvalid), take(len))
                .parse_next(input);
        }
        let pairs = left
            .match_indices('-')
            .filter_map(|(i, _)| {
                let (a, b) = left.split_at(i);
                pair(a, b.strip_prefix('-')?)
            })
            .collect();
        (Separator::Hyphen, pairs)
    };
    if candidates.is_empty() {
        return refuse(RefusalCode::Fusion(FusionCode::PartnerInvalid), take(len))
            .parse_next(input);
    }
    take(len).parse_next(input)?;
    if peek(opt("::")).parse_next(input)?.is_some() {
        return refuse(RefusalCode::Fusion(FusionCode::CountInvalid), "::").parse_next(input);
    }
    let unread = rest(input)?;
    Ok(Fusion {
        separator,
        candidates,
        unread: unread.into(),
    })
}
