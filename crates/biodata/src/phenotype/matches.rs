use crate::{Curie, FiniteNumber, HpId};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One ranked Monarch entity and why it matched.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeMatch {
        /// One-based position in Monarch's order.
        pub rank: u32,
        /// Monarch entity identity, such as an HGNC gene or a MONDO disease.
        pub id: Curie,
        /// Monarch entity name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Box<str>>,
        /// Monarch entity category.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub category: Option<Curie>,
        /// Monarch's ranking score under the stated metric and directionality.
        pub score: FiniteNumber,
        /// Monarch's average of the entity's phenotypes' best matches to the set.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub subject_to_object_score: Option<FiniteNumber>,
        /// Monarch's average of the queried terms' best matches to the entity.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub object_to_subject_score: Option<FiniteNumber>,
        /// Each queried term's best-matching entity phenotype, as Monarch reports it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub best_matches: Box<[PhenotypeBestMatch]>,
    }
}

crate::serde_object::object_record! {
    /// One queried term's best match within a ranked entity.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeBestMatch {
        /// Queried HP term.
        pub term: Curie,
        /// The entity's phenotype that matched it best.
        pub matched: Curie,
        /// Monarch label of the matched phenotype.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub matched_label: Option<Box<str>>,
        /// Most informative common ancestor of the two terms.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ancestor: Option<Curie>,
        /// Monarch label of that ancestor.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ancestor_label: Option<Box<str>>,
        /// Monarch's score for this pair under the stated metric.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub score: Option<FiniteNumber>,
    }
}

crate::serde_object::object_record! {
    /// One queried HP term and the label Monarch matched for it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeMatchTerm {
        /// Queried HP term.
        pub id: HpId,
        /// Monarch label; absent when Monarch has no such term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// Monarch's stated search settings, unchanged.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeMatchMethod {
        /// Similarity metric Monarch used.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub metric: Option<Box<str>>,
        /// Which best matches Monarch averaged into the score.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub directionality: Option<Box<str>>,
        /// Monarch candidate selection; hybrid scores only a Jaccard-prefiltered set, so a richly annotated entity can be left out.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub search_mode: Option<Box<str>>,
        /// Where Monarch's information content comes from.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub information_content: Option<Box<str>>,
        /// Monarch engine that served the search.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub engine: Option<Box<str>>,
    }
}
