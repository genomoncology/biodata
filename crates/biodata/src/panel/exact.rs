//! One exact change to a gene, which a panel target may be on.
use crate::alteration::{self, Alteration, Change, Kind};
use crate::hgvs::{
    Distance, Extension, Location, NaBody, NaChange, NaEdit, Nucleotides, Position, PositionAnchor,
    ProteinChange, ProteinRange, ProteinSite,
};
use crate::{Error, Outcome, Residue, Stated, TranscriptReference};
use std::{fmt, str::FromStr};

crate::serde_object::object_record! {
    /// One exact change, with the transcript it is numbered along. Growable.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PanelExactChange {
        /// The change and its gene.
        pub change: PanelAlteration,
        /// The transcript the change is numbered along. Without it, a change to the DNA may name different bases in different transcripts. A protein change or a star allele often has none stated.
        pub transcript: Stated<TranscriptReference>,
    }
}

/// One exact change to a gene, held as BioData's own alteration and written as its canonical
/// text, such as `BRAF V600E`.
///
/// It is a stated change to the DNA or the protein, a numbered splice variant, one star allele, or
/// an HLA allele. A named HLA group, such as `HLA-B*57`, covers several alleles, and a test looks
/// for them as one.
///
/// Refused, because each covers several changes or none: a codon; a kind of change on a gene or
/// exon; an unknown or ambiguous residue, base, position or length; a frameshift that does not
/// state both its first new residue and its stop; no change; and a pair of star alleles, which is
/// a person's result. A change marked germline or somatic is refused too: the panel's samples say
/// what a result speaks for. Frozen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelAlteration(Alteration);

impl PanelAlteration {
    /// Refuse an alteration that is not one exact change, or that its own text does not hold.
    pub fn new(alteration: Alteration) -> Result<Self, Error> {
        let exact: Self = alteration.to_string().parse()?;
        if exact.0 == alteration {
            Ok(exact)
        } else {
            Err(Error::PanelExactChangeInvalid)
        }
    }

    /// The change, as BioData's alteration.
    pub fn alteration(&self) -> &Alteration {
        &self.0
    }

    /// The change without its gene.
    pub(super) fn change(&self) -> Option<&Change> {
        match &self.0.kind {
            Kind::Gene { change, .. } => Some(change),
            _ => None,
        }
    }
}

impl FromStr for PanelAlteration {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let Outcome::Parsed(alteration) = alteration::parse(text).outcome else {
            return Err(Error::PanelExactChangeInvalid);
        };
        // The published pattern has no protein form such as CLDN18.2.
        let numbered = matches!(&alteration.kind, Kind::Gene { subject, .. } if subject.as_str().contains('.'));
        let canonical = alteration.origin.is_none() && !numbered && alteration.to_string() == text;
        let value = Self(alteration);
        if canonical && value.change().is_some_and(is_exact) {
            Ok(value)
        } else {
            Err(Error::PanelExactChangeInvalid)
        }
    }
}
impl fmt::Display for PanelAlteration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
crate::text_value!(
    PanelAlteration,
    "PanelAlteration",
    r"^[A-Za-z][A-Za-z0-9-]*[ *][^?(=]*[^?(= ]$",
    "One exact change to a gene, in BioData's canonical alteration text, such as `BRAF V600E`. A named HLA group, such as `HLA-B*57`, covers several alleles, and a test looks for them as one. The pattern is looser than the reader, which refuses a codon, a kind of change, an unknown or ambiguous part, and any other spelling."
);

fn is_exact(change: &Change) -> bool {
    match change {
        Change::Coding(change) => is_exact_nucleotide(change),
        Change::Protein { protein, coding } => {
            is_exact_protein(protein) && coding.as_ref().is_none_or(is_exact_nucleotide)
        }
        Change::SpliceVariant(_) | Change::Hla { .. } => true,
        Change::StarAlleles { second, .. } => second.is_none(),
        _ => false,
    }
}

fn is_exact_nucleotide(change: &NaChange) -> bool {
    let NaBody::Edit { location, edit } = &change.body else {
        return false;
    };
    let known = |position: &Position| position.anchor != PositionAnchor::Unknown;
    let bases = |bases: &Nucleotides| bases.as_slice().iter().all(|base| base.is_unambiguous());
    let placed = match location {
        Location::Point(position) => known(position),
        Location::Range(first, last) => known(first) && known(last),
        Location::Uncertain { .. } => false,
    };
    placed
        && match edit {
            NaEdit::Substitution { from, to } => {
                from != to && from.is_unambiguous() && to.is_unambiguous()
            }
            NaEdit::Deletion(stated) | NaEdit::Duplication(stated) => {
                stated.as_ref().is_none_or(bases)
            }
            NaEdit::Insertion(inserted) => inserted.as_ref().is_some_and(bases),
            NaEdit::Delins { deleted, inserted } => {
                deleted.as_ref().is_none_or(bases) && bases(inserted)
            }
            NaEdit::Inversion => true,
            NaEdit::Repeat { unit, .. } => unit.as_ref().is_some_and(bases),
            NaEdit::Same(_) | NaEdit::Unknown => false,
        }
}

fn is_exact_protein(change: &ProteinChange) -> bool {
    let residue = |residue: &Residue| residue.is_unambiguous();
    let site = |site: &ProteinSite| residue(&site.residue);
    let range = |range: &ProteinRange| site(&range.start) && range.end.as_ref().is_none_or(site);
    let known = |distance: &Distance| matches!(distance, Distance::Known(_));
    match change {
        ProteinChange::Substitution { site: from, to } => {
            from.residue != *to && site(from) && residue(to)
        }
        ProteinChange::Deletion(at) | ProteinChange::Duplication(at) => range(at),
        ProteinChange::Insertion {
            after,
            before,
            inserted,
        } => site(after) && site(before) && inserted.iter().all(residue),
        ProteinChange::Delins {
            range: at,
            inserted,
        } => range(at) && inserted.iter().all(residue),
        ProteinChange::Frameshift { site: at, to, stop } => {
            site(at) && to.as_ref().is_some_and(residue) && stop.as_ref().is_some_and(known)
        }
        ProteinChange::Extension(Extension::Start {
            site: at,
            to,
            upstream,
        }) => site(at) && to.as_ref().is_none_or(residue) && known(upstream),
        ProteinChange::Extension(Extension::Stop { site: at, to, stop }) => {
            site(at) && residue(to) && known(stop)
        }
        ProteinChange::Same(_) | ProteinChange::Unknown(_) | ProteinChange::NoProtein => false,
    }
}
