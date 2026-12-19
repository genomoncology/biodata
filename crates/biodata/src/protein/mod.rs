//! Neutral source-owned protein records with no I/O or clinical interpretation.
mod id;
pub use id::{ComplexPortalId, InterProId};

mod identity;
pub use identity::*;
mod transcript;
pub use transcript::ProteinIsoformTranscript;
mod disease;
pub use disease::*;
mod domain;
pub use domain::*;
mod complex;
pub use complex::*;
mod sequence;
pub use sequence::*;
mod interaction;
pub use interaction::*;
crate::wire_enum! {
    /// Coordinate convention used by the publisher for the original protein feature.
    ProteinCoordinateConvention {
        /// Both boundary residues are included and the first residue is numbered 1.
        OneBasedInclusive => "one_based_inclusive"
    }
}
crate::wire_enum! {
    /// How UniProt identifies a sequence for an alternative isoform.
    ProteinIsoformStatus {
        /// The isoform uses the main sequence displayed in the UniProt entry.
        Displayed => "Displayed",
        /// UniProt describes this sequence through alternative sequence features.
        Described => "Described",
        /// UniProt refers to an external sequence entry for this isoform.
        External => "External"
    }
}
crate::wire_enum! {
    /// Direct sequence availability is a retrieval fact, never constructed from another entry.
    ProteinSequenceAvailability {
        /// Exact direct sequence supplied.
        Available => "available",
        /// Source explicitly has no direct sequence.
        NotAvailable => "not_available",
        /// Direct sequence was not retrieved.
        NotChecked => "not_checked"
    }
}
