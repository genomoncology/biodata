//! AlphaGenome's published enum names, spelled as AlphaGenome spells them.
crate::wire_enum! {
    /// AlphaGenome's strand vocabulary.
    AlphaGenomeStrand {
        /// AlphaGenome STRAND_UNSPECIFIED.
        Unspecified => "STRAND_UNSPECIFIED",
        /// AlphaGenome STRAND_POSITIVE.
        Positive => "STRAND_POSITIVE",
        /// AlphaGenome STRAND_NEGATIVE.
        Negative => "STRAND_NEGATIVE",
        /// AlphaGenome STRAND_UNSTRANDED.
        Unstranded => "STRAND_UNSTRANDED",
    }
}
crate::wire_enum! {
    /// AlphaGenome's ontology vocabulary.
    AlphaGenomeOntologyType {
        /// AlphaGenome ONTOLOGY_TYPE_UNSPECIFIED.
        Unspecified => "ONTOLOGY_TYPE_UNSPECIFIED",
        /// AlphaGenome ONTOLOGY_TYPE_CLO.
        Clo => "ONTOLOGY_TYPE_CLO",
        /// AlphaGenome ONTOLOGY_TYPE_UBERON.
        Uberon => "ONTOLOGY_TYPE_UBERON",
        /// AlphaGenome ONTOLOGY_TYPE_CL.
        Cl => "ONTOLOGY_TYPE_CL",
        /// AlphaGenome ONTOLOGY_TYPE_EFO.
        Efo => "ONTOLOGY_TYPE_EFO",
        /// AlphaGenome ONTOLOGY_TYPE_NTR.
        Ntr => "ONTOLOGY_TYPE_NTR",
    }
}
crate::wire_enum! {
    /// AlphaGenome's biosample category vocabulary.
    AlphaGenomeBiosampleType {
        /// AlphaGenome BIOSAMPLE_TYPE_UNSPECIFIED.
        Unspecified => "BIOSAMPLE_TYPE_UNSPECIFIED",
        /// AlphaGenome BIOSAMPLE_TYPE_PRIMARY_CELL.
        PrimaryCell => "BIOSAMPLE_TYPE_PRIMARY_CELL",
        /// AlphaGenome BIOSAMPLE_TYPE_IN_VITRO_DIFFERENTIATED_CELLS.
        InVitroDifferentiatedCells => "BIOSAMPLE_TYPE_IN_VITRO_DIFFERENTIATED_CELLS",
        /// AlphaGenome BIOSAMPLE_TYPE_CELL_LINE.
        CellLine => "BIOSAMPLE_TYPE_CELL_LINE",
        /// AlphaGenome BIOSAMPLE_TYPE_TISSUE.
        Tissue => "BIOSAMPLE_TYPE_TISSUE",
        /// AlphaGenome BIOSAMPLE_TYPE_TECHNICAL_SAMPLE.
        TechnicalSample => "BIOSAMPLE_TYPE_TECHNICAL_SAMPLE",
        /// AlphaGenome BIOSAMPLE_TYPE_ORGANOID.
        Organoid => "BIOSAMPLE_TYPE_ORGANOID",
    }
}
crate::wire_enum! {
    /// AlphaGenome's sequencing endedness vocabulary.
    AlphaGenomeEndedness {
        /// AlphaGenome ENDEDNESS_UNSPECIFIED.
        Unspecified => "ENDEDNESS_UNSPECIFIED",
        /// AlphaGenome ENDEDNESS_SINGLE.
        Single => "ENDEDNESS_SINGLE",
        /// AlphaGenome ENDEDNESS_PAIRED.
        Paired => "ENDEDNESS_PAIRED",
    }
}
crate::wire_enum! {
    /// How AlphaGenome stores the scalars of a score tensor.
    AlphaGenomeDataType {
        /// AlphaGenome DATA_TYPE_FLOAT32 storage.
        Float32 => "DATA_TYPE_FLOAT32",
    }
}
crate::wire_enum! {
    /// The kind of a nonfinite scalar, with no missing-value meaning given to it.
    AlphaGenomeNonfiniteKind {
        /// Not a number.
        Nan => "nan",
        /// Positive infinity.
        PositiveInfinity => "positive-infinity",
        /// Negative infinity.
        NegativeInfinity => "negative-infinity",
    }
}
