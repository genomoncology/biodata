//! Typed conventional chromosome descriptions in ISCN 2016.
mod grammar;
mod observation;
#[cfg(feature = "serde")]
mod read;
mod render;
mod structure;
mod types;

pub(crate) use grammar::{
    BandRules, breakpoint_group, chromosome, event_with_end, isolated_event_start,
};
pub(crate) use render::parts as render_parts;
pub(crate) use structure::{Parts, parts};
pub use types::*;

use crate::Parsed;
use crate::parse::run;

/// Parses a conventional karyotype without interpreting its findings.
pub fn parse(text: &str) -> Parsed<Karyotype> {
    run(text, grammar::iscn)
}

crate::table::codes! {
/// Stable refusals raised by the ISCN grammar.
pub enum IscnCode {
    /// The text did not parse as a conventional karyotype.
    KaryotypeInvalid => "iscn.karyotype.invalid",
    /// The chromosome count is invalid.
    CountInvalid => "iscn.count.invalid",
    /// The chromosome designator is invalid.
    ChromosomeInvalid => "iscn.chromosome.invalid",
    /// The chromosome breakpoint is invalid.
    BreakpointInvalid => "iscn.breakpoint.invalid",
    /// The event text is invalid.
    EventInvalid => "iscn.event.invalid",
    /// The cell count is invalid.
    CellsInvalid => "iscn.cells.invalid",
    /// The first clone refers back to an earlier clone with idem, sl or sdl.
    CloneBaseInvalid => "iscn.clone_base.invalid",
    /// Alternatives between whole events are outside the supported grammar.
    AlternativeUnsupported => "iscn.alternative.unsupported",
    /// The short form of the notation is outside the supported grammar.
    ShortFormUnsupported => "iscn.short_form.unsupported",
    /// Detailed chromosome notation is outside the supported grammar.
    DetailedUnsupported => "iscn.detailed.unsupported",
    /// FISH notation is outside the supported grammar.
    FishUnsupported => "iscn.fish.unsupported",
    /// Array notation is outside the supported grammar.
    ArrayUnsupported => "iscn.array.unsupported",
    /// Region-specific assay notation is outside the supported grammar.
    RsaUnsupported => "iscn.rsa.unsupported",
    /// Sequence notation is outside the supported grammar.
    SequenceUnsupported => "iscn.sequence.unsupported",
    /// Meiotic notation is outside the supported grammar.
    MeioticUnsupported => "iscn.meiotic.unsupported",
    /// Uniparental disomy notation is outside the supported grammar.
    UpdUnsupported => "iscn.upd.unsupported",
    /// Normal variant notation is outside the supported grammar.
    NormalVariantUnsupported => "iscn.normal_variant.unsupported",
    /// Compound event notation is outside the supported grammar.
    CompoundUnsupported => "iscn.compound.unsupported",
    /// The event is outside the supported grammar.
    EventUnsupported => "iscn.event.unsupported",
    /// Composite clone notation is outside the supported grammar.
    CompositeUnsupported => "iscn.composite.unsupported",
    /// Mixture notation is outside the supported grammar.
    MixtureUnsupported => "iscn.mixture.unsupported",
    /// The chromosome form is outside the supported grammar.
    ChromosomeUnsupported => "iscn.chromosome.unsupported",
}
}
