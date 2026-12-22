//! What one version of a laboratory test panel looks for.
//!
//! These values state a panel's content, so that a reader of "nothing found" can tell "tested,
//! not found" from "never tested". Whether a panel covers a given rule is the consumer's to decide.
mod exact;
#[cfg(feature = "serde")]
mod positions;
mod same;
mod subject;
mod target;
pub use exact::*;
pub use subject::*;
pub use target::*;

use crate::{Error, PartialDate, Stated, Text};

// Declare a checked record once: private fields, their accessors, and a reader that goes
// through the record's own `new`.
macro_rules! checked_record {
    ($(#[$meta:meta])* $name:ident, $fields:ident { $($(#[$doc:meta])* $field:ident: $ty:ty),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize))]
        #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        pub struct $name { $($(#[$doc])* $field: $ty),+ }
        impl $name {
            $($(#[$doc])* pub fn $field(&self) -> &$ty { &self.$field })+
        }
        #[cfg(feature = "serde")]
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct $fields { $($field: $ty),+ }
        #[cfg(feature = "serde")]
        impl TryFrom<$fields> for $name {
            type Error = crate::Error;
            fn try_from(fields: $fields) -> Result<Self, Self::Error> {
                Self::new($(fields.$field),+)
            }
        }
        #[cfg(feature = "serde")]
        crate::serde_object::object_deserialize!($name, $fields);
    };
}
use checked_record;

/// What a panel runs on, and what a result on it speaks for. A result on one sample does not
/// speak for another. An extension point.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PanelSample {
    /// Tissue of a solid tumor. A result speaks for the tumor in that tissue.
    TumorTissue,
    /// Tumor DNA that circulates in blood. A result speaks for the DNA the tumor shed, and a tumor may shed too little to find.
    TumorDnaInBlood,
    /// Blood or marrow that holds a blood cancer. A result speaks for that cancer.
    BloodCancer,
    /// A sample taken for inherited changes. A result speaks for what the person was born with, never for a tumor.
    Inherited,
    /// A sample this list does not name, in the source's words, such as spinal fluid. A result speaks for that sample and for nothing else.
    Other(Text),
}

/// The end of a panel version's use. Frozen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum PanelEnd {
    /// The source states that the version is still in use.
    Ongoing,
    /// The last date the version was in use.
    On(PartialDate),
}

checked_record! {
    /// The dates a panel version was in use. Frozen.
    PanelUse, PanelUseFields {
        /// The first date the version was in use.
        from: Stated<PartialDate>,
        /// When the version left use, or that it has not.
        until: Stated<PanelEnd>,
    }
}
impl PanelUse {
    /// Refuse an end that is earlier than the start, as far as both dates go.
    pub fn new(from: Stated<PartialDate>, until: Stated<PanelEnd>) -> Result<Self, Error> {
        if let (Stated::Stated(from), Stated::Stated(PanelEnd::On(until))) = (from, until)
            && precedes(until, from)
        {
            return Err(Error::PanelDatesOrder);
        }
        Ok(Self { from, until })
    }
}

// A date with no day or month is not earlier than another date that it could equal.
fn precedes(left: PartialDate, right: PartialDate) -> bool {
    let parts = |date: PartialDate| {
        [
            Some(date.year()),
            date.month().map(u16::from),
            date.day().map(u16::from),
        ]
    };
    parts(left)
        .into_iter()
        .zip(parts(right))
        .map_while(|(left, right)| left.zip(right))
        .find(|(left, right)| left != right)
        .is_some_and(|(left, right)| left < right)
}

crate::serde_object::object_record! {
    /// The document a panel's list came from. Growable.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PanelSource {
        /// The document, named so that a reader can find it again, such as its title and revision.
        pub document: Text,
        /// The date the panel's list was last compared with the document.
        pub checked: Stated<PartialDate>,
    }
}

/// Everything a panel version looks for. Frozen.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum PanelTargets {
    /// The panel has no fixed list, as a test made for one patient has none.
    NoFixedList,
    /// The source gives no list, as when a test of all genes has no published one. The panel may have a list.
    ListNotStated,
    /// The panel looks for these targets, in the source's order.
    Listed(Box<[PanelTarget]>),
}

checked_record! {
    /// One version of a laboratory test panel: what it looks for, and on which samples.
    ///
    /// Every target is read on every sample listed. A product that reads fewer genes in normal
    /// tissue than in tumor is two panel versions. Frozen.
    PanelVersion, PanelVersionFields {
        /// The laboratory that runs the panel.
        laboratory: Text,
        /// The panel's name, without its version.
        name: Text,
        /// The version, as the laboratory writes it.
        version: Stated<Text>,
        /// The dates this version was in use.
        in_use: PanelUse,
        /// The samples the panel runs on. Every target is read on each of them.
        samples: Stated<Box<[PanelSample]>>,
        /// The document the list of targets came from.
        source: PanelSource,
        /// Everything this version looks for.
        targets: PanelTargets,
    }
}
impl PanelVersion {
    /// Refuse an empty list of targets or samples, and a target or sample listed twice.
    pub fn new(
        laboratory: Text,
        name: Text,
        version: Stated<Text>,
        in_use: PanelUse,
        samples: Stated<Box<[PanelSample]>>,
        source: PanelSource,
        targets: PanelTargets,
    ) -> Result<Self, Error> {
        if let Stated::Stated(samples) = &samples
            && (samples.is_empty() || same::repeats_a_sample(samples))
        {
            return Err(Error::PanelSamplesInvalid);
        }
        if let PanelTargets::Listed(targets) = &targets {
            if targets.is_empty() {
                return Err(Error::PanelTargetsEmpty);
            }
            if same::repeats_a_target(targets) {
                return Err(Error::PanelTargetDuplicate);
            }
        }
        Ok(Self {
            laboratory,
            name,
            version,
            in_use,
            samples,
            source,
            targets,
        })
    }
}
