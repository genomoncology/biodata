//! ChEMBL cell records joined to Cellosaurus accessions.
use super::{CellosaurusAccession, ChemblCellId};
use crate::{SourceIdentifier, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One ChEMBL cell record joined to a Cellosaurus accession; it implies no assay.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CellLineChemblRecord {
        /// ChEMBL cell ID, never a compound or target.
        pub id: ChemblCellId,
        /// ChEMBL's separate integer cell record number.
        pub cell_id: SourceIdentifier<u64>,
        /// Cellosaurus accession that ChEMBL states for this cell.
        pub cellosaurus_id: CellosaurusAccession,
        /// ChEMBL display name, never used to join records.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// ChEMBL's free-text summary of the cell.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Text>,
        /// Species the cell came from, as ChEMBL names it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub organism: Option<Text>,
        /// NCBI Taxonomy number of the source organism.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub taxon: Option<u32>,
        /// Tissue the cell came from, as ChEMBL names it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub tissue: Option<Text>,
        /// Cell Line Ontology term that ChEMBL links; absence means ChEMBL states none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub clo: Option<Text>,
        /// Experimental Factor Ontology term that ChEMBL links; absence means ChEMBL states none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub efo: Option<Text>,
    }
}
