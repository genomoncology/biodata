use super::SummarySource;
use crate::{AccessionBase, ExpectedCount, FiniteNumber, PublisherDate, SourceIdentifier, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// A whole source-provided summary with attribution and stated date precision.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Summary {
        /// Entire summary text.
        pub text: Text,
        /// The summary's attribution, independent of the fetching provider.
        pub source: SummarySource,
        /// Date stated by the source, if any.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub dated: Option<PublisherDate>,
    }
}
crate::serde_object::object_record! {
    /// gnomAD's gene constraint metrics for its preferred transcript of the gene.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Constraint {
        /// Probability of loss-of-function intolerance (pLI).
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub pli: Option<FiniteNumber>,
        /// Upper confidence bound of the observed-to-expected loss-of-function ratio (LOEUF).
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub loeuf: Option<FiniteNumber>,
        /// Observed-to-expected loss-of-function ratio.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub oe_lof: Option<FiniteNumber>,
        /// Number of loss-of-function variants gnomAD observed for this transcript.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub obs_lof: Option<u64>,
        /// Expected number of loss-of-function variants gnomAD reports for this transcript.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub exp_lof: Option<ExpectedCount>,
        /// Missense Z score.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub mis_z: Option<FiniteNumber>,
        /// Synonymous Z score.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub syn_z: Option<FiniteNumber>,
        /// Quality flags gnomAD sets on the metrics, omitted when it sets none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub flags: Box<[Text]>,
        /// gnomAD's MANE Select transcript for the gene, otherwise its canonical transcript.
        pub transcript: AccessionBase,
        /// gnomAD dataset family for the default read, or the exact release of a chosen table.
        pub version: Text,
    }
}
crate::serde_object::object_record! {
    /// CIViC's gene-level entry, without its evidence or variant lists.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CivicGene {
        /// CIViC feature identifier of the gene.
        pub id: SourceIdentifier<u64>,
        /// Number of curated variants CIViC reports for the gene.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub variant_count: Option<u64>,
        /// Link to the gene's CIViC page.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub url: Option<Text>,
        /// CIViC's whole gene description, absent when CIViC has none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Text>,
    }
}
