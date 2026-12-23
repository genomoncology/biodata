//! One thing a panel looks for.
use super::{PanelSubject, checked_record};
use crate::alteration::Change;
use crate::{Error, Fraction, Stated, Text};

/// The kind of change a target looks for. An extension point.
///
/// `small_change` means all small changes. A narrower kind, such as `small_deletion`, speaks only
/// for itself: it says nothing about the other small changes. `small_insertion` includes a short
/// duplication, and `small_deletion` includes a deletion that also inserts. `other` holds the
/// source's words, and nothing may be concluded from it beyond them.
///
/// `specs/kinds-of-change.md` says how each kind relates to each other one, and why.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PanelChange {
    /// All small changes to the sequence: substitutions, and short insertions, duplications and deletions.
    SmallChange,
    /// A stretch of the gene repeated directly after itself, and no other change. It may be longer than a small change.
    InternalTandemDuplication,
    /// A short insertion, which includes a short duplication, and no other small change.
    SmallInsertion,
    /// A short deletion, which includes a deletion that also inserts, and no other small change.
    SmallDeletion,
    /// More copies than normal, which includes an amplification. It says nothing about losses. A panel that reports both lists both.
    CopyGain,
    /// Many more copies than normal of a gene or a longer stretch, where the laboratory sets how many. It says nothing about a smaller gain, or about losses.
    Amplification,
    /// Fewer copies than normal. It says nothing about gains.
    CopyLoss,
    /// A change in copy number, where the source does not say gain, loss or both.
    CopyNumberDirectionNotStated,
    /// Exons left out of the transcript, as an RNA test reports them.
    ExonSkipping,
    /// A gene joined to another place, as in a fusion.
    Rearrangement,
    /// How much of a gene's RNA or of a protein is made.
    Expression,
    /// Methylation of the DNA.
    Methylation,
    /// A change to a chromosome that is seen by its bands, an arm or the whole.
    ChromosomeChange,
    /// An inherited genotype, such as a drug-metabolism or HLA type.
    Genotype,
    /// A score for the whole sample.
    WholeSampleScore,
    /// A kind this list does not name, in the source's words. Nothing may be concluded from it beyond those words.
    Other(Text),
}

impl PanelChange {
    /// Whether looking for this kind looks for all of the other, so that finding nothing here
    /// speaks for the other too. When that isn't settled, the answer is no.
    ///
    /// Only the kinds are compared. The subject, the method and the detection limit are the
    /// caller's to compare.
    pub fn includes(&self, other: &Self) -> bool {
        match self {
            Self::SmallChange => matches!(
                other,
                Self::SmallChange | Self::SmallInsertion | Self::SmallDeletion
            ),
            Self::CopyGain => matches!(other, Self::CopyGain | Self::Amplification),
            // The same words may stand for a gain or a loss, for RNA or a protein, or for anything.
            Self::CopyNumberDirectionNotStated | Self::Expression | Self::Other(_) => false,
            Self::InternalTandemDuplication
            | Self::SmallInsertion
            | Self::SmallDeletion
            | Self::Amplification
            | Self::CopyLoss
            | Self::ExonSkipping
            | Self::Rearrangement
            | Self::Methylation
            | Self::ChromosomeChange
            | Self::Genotype
            | Self::WholeSampleScore => self == other,
        }
    }

    /// Whether one and the same change could rightly be reported as either kind. When that isn't
    /// settled, the answer is yes. It is the same in both directions.
    ///
    /// It is no when one kind only causes the other, or when a test may mistake one for the other.
    pub fn touches(&self, other: &Self) -> bool {
        self == other || self.touches_later(other) || other.touches_later(self)
    }

    // Each pair of kinds that touch stands once, under the kind that is declared first.
    fn touches_later(&self, other: &Self) -> bool {
        match self {
            Self::SmallChange => matches!(
                other,
                Self::InternalTandemDuplication
                    | Self::SmallInsertion
                    | Self::SmallDeletion
                    | Self::CopyGain
                    | Self::CopyLoss
                    | Self::CopyNumberDirectionNotStated
                    | Self::ExonSkipping
                    | Self::Genotype
            ),
            Self::InternalTandemDuplication => matches!(
                other,
                Self::SmallInsertion
                    | Self::SmallDeletion
                    | Self::CopyGain
                    | Self::CopyNumberDirectionNotStated
                    | Self::ExonSkipping
                    | Self::Rearrangement
                    | Self::Genotype
            ),
            Self::SmallInsertion => matches!(
                other,
                Self::SmallDeletion
                    | Self::CopyGain
                    | Self::CopyNumberDirectionNotStated
                    | Self::ExonSkipping
                    | Self::Genotype
            ),
            Self::SmallDeletion => matches!(
                other,
                Self::CopyLoss
                    | Self::CopyNumberDirectionNotStated
                    | Self::ExonSkipping
                    | Self::Genotype
            ),
            Self::CopyGain => matches!(
                other,
                Self::Amplification
                    | Self::CopyNumberDirectionNotStated
                    | Self::Rearrangement
                    | Self::ChromosomeChange
                    | Self::Genotype
            ),
            Self::Amplification => matches!(
                other,
                Self::CopyNumberDirectionNotStated
                    | Self::Rearrangement
                    | Self::ChromosomeChange
                    | Self::Genotype
            ),
            Self::CopyLoss => matches!(
                other,
                Self::CopyNumberDirectionNotStated
                    | Self::ExonSkipping
                    | Self::Rearrangement
                    | Self::ChromosomeChange
                    | Self::Genotype
            ),
            Self::CopyNumberDirectionNotStated => matches!(
                other,
                Self::ExonSkipping | Self::Rearrangement | Self::ChromosomeChange | Self::Genotype
            ),
            Self::ExonSkipping => {
                matches!(
                    other,
                    Self::Rearrangement | Self::Expression | Self::Genotype
                )
            }
            Self::Rearrangement => matches!(other, Self::ChromosomeChange | Self::Genotype),
            Self::Expression
            | Self::Methylation
            | Self::ChromosomeChange
            | Self::Genotype
            | Self::WholeSampleScore => false,
            Self::Other(_) => true,
        }
    }
}

crate::serde_object::object_record! {
    /// A stain of a protein with an antibody. Growable.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PanelStain {
        /// The antibody's clone. Two clones for one protein are two different tests.
        pub clone: Stated<Text>,
    }
}

/// How a target is read. An extension point.
///
/// `sequencing` is for a source that does not say whether DNA or RNA is read. A change read in
/// both is two targets.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PanelMethod {
    /// Sequencing, where the source does not say whether of DNA or RNA.
    Sequencing,
    /// Sequencing of DNA.
    DnaSequencing,
    /// Sequencing of RNA.
    RnaSequencing,
    /// The polymerase chain reaction.
    Pcr,
    /// Hybridization of a probe in the cell, such as FISH.
    InSituHybridization,
    /// Hybridization to an array.
    Array,
    /// A stain with an antibody.
    Stain(PanelStain),
    /// A method this list does not name, in the source's words.
    Other(Text),
}

checked_record! {
    /// One kind of change on one subject. Frozen.
    PanelTarget, PanelTargetFields {
        /// The kind of change looked for.
        change: PanelChange,
        /// What the change is looked for on.
        subject: PanelSubject,
        /// How the target is read.
        method: Stated<PanelMethod>,
        /// The lowest fraction of the sample's DNA, RNA or cells in which the change can be detected, above 0 and up to 1.
        detection_limit: Stated<Fraction>,
    }
}
impl PanelTarget {
    /// Refuse a kind of change, a subject and a method that do not fit together, positions with no
    /// build, an empty stretch of positions, and a detection limit of zero.
    pub fn new(
        change: PanelChange,
        subject: PanelSubject,
        method: Stated<PanelMethod>,
        detection_limit: Stated<Fraction>,
    ) -> Result<Self, Error> {
        subject.check()?;
        if let Stated::Stated(limit) = detection_limit
            && f64::from(limit) <= 0.0
        {
            return Err(Error::PanelDetectionLimitZero);
        }
        let stained = matches!(method, Stated::Stated(PanelMethod::Stain(_)));
        if !fits(&change, &subject) || (stained && !can_be_stained(&subject)) {
            return Err(Error::PanelTargetMismatch);
        }
        Ok(Self {
            change,
            subject,
            method,
            detection_limit,
        })
    }
}

fn fits(change: &PanelChange, subject: &PanelSubject) -> bool {
    use PanelChange as Kind;
    if matches!(change, Kind::Other(_)) {
        return !matches!(subject, PanelSubject::Score(_));
    }
    let copies = matches!(
        change,
        Kind::CopyGain | Kind::Amplification | Kind::CopyLoss | Kind::CopyNumberDirectionNotStated
    );
    let small = matches!(
        change,
        Kind::SmallChange
            | Kind::InternalTandemDuplication
            | Kind::SmallInsertion
            | Kind::SmallDeletion
    );
    match subject {
        PanelSubject::Gene(_) => !matches!(
            change,
            Kind::Rearrangement | Kind::ChromosomeChange | Kind::WholeSampleScore
        ),
        PanelSubject::Exons(_) => {
            copies
                || small
                || matches!(
                    change,
                    Kind::ExonSkipping | Kind::Rearrangement | Kind::Methylation
                )
        }
        PanelSubject::Introns(_) => {
            copies
                || matches!(
                    change,
                    Kind::SmallChange | Kind::InternalTandemDuplication | Kind::Rearrangement
                )
        }
        PanelSubject::Codons(_) => small,
        PanelSubject::GenePart(_) => {
            copies || matches!(change, Kind::SmallChange | Kind::Methylation)
        }
        PanelSubject::Positions(_) => {
            copies
                || small
                || matches!(
                    change,
                    Kind::Rearrangement
                        | Kind::Methylation
                        | Kind::ChromosomeChange
                        | Kind::Genotype
                )
        }
        PanelSubject::RearrangedGene(_) => *change == Kind::Rearrangement,
        PanelSubject::Bands(_) => {
            copies || matches!(change, Kind::Methylation | Kind::ChromosomeChange)
        }
        PanelSubject::Protein(_) => *change == Kind::Expression,
        PanelSubject::Score(_) => *change == Kind::WholeSampleScore,
        PanelSubject::ExactChange(exact) => match exact.change.change() {
            Some(Change::SpliceVariant(_)) => {
                matches!(change, Kind::ExonSkipping | Kind::Expression)
            }
            Some(Change::StarAlleles { .. } | Change::Hla { .. }) => *change == Kind::Genotype,
            _ => matches!(change, Kind::SmallChange | Kind::Genotype),
        },
    }
}

// An antibody binds a protein, whole or with one exact change to it.
fn can_be_stained(subject: &PanelSubject) -> bool {
    match subject {
        PanelSubject::Protein(_) => true,
        PanelSubject::ExactChange(exact) => {
            matches!(exact.change.change(), Some(Change::Protein { .. }))
        }
        _ => false,
    }
}
