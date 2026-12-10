use crate::{Curie, HpId, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One requested term and an HPO release's annotations that satisfy it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct HpoTermMatch {
        /// Caller-supplied HPO ID.
        pub requested: HpId,
        /// Positive annotation IDs, including exact terms and descendants.
        pub annotated: Box<[HpId]>,
    }
}

crate::serde_object::object_record! {
    /// A gene link an HPO release supplies for the original disease ID.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct HpoGeneLink {
        /// Original NCBI Gene identifier.
        pub id: Curie,
        /// Gene symbol from the release.
        pub symbol: Text,
        /// Kind of gene-to-disease link the release states, such as `MENDELIAN`.
        pub association_type: Text,
        /// The source named by the release.
        pub source: Text,
    }
}

crate::serde_object::object_record! {
    /// One disease with positive support in an HPO release for all requested terms.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct HpoDiseaseMatch {
        /// Disease identifier exactly as supplied, including its namespace.
        pub id: Curie,
        /// Disease name from the annotation file.
        pub label: Text,
        /// Positive evidence for each requested term.
        pub matches: Box<[HpoTermMatch]>,
        /// Gene links supplied for this original ID.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub gene_links: Box<[HpoGeneLink]>,
        /// The release supplies no gene links for this ID.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "std::ops::Not::not")
        )]
        pub gene_links_missing: bool,
    }
}
