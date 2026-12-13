mod ancestors;
pub use ancestors::{PhenotypeAncestor, PhenotypeTermStatus};
mod matches;
use crate::{Attribution, Curie, FiniteNumber};
pub use matches::{PhenotypeBestMatch, PhenotypeMatch, PhenotypeMatchMethod, PhenotypeMatchTerm};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// Exact Human Phenotype Ontology identifier with seven decimal digits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HpId(Box<str>);
crate::text_value!(
    HpId,
    "HpId",
    "^HP:[0-9]{7}$",
    "Exact Human Phenotype Ontology identifier with seven decimal digits."
);
impl FromStr for HpId {
    type Err = crate::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.len() == 10
            && value
                .strip_prefix("HP:")
                .is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit()))
        {
            Ok(Self(value.into()))
        } else {
            Err(crate::Error::HpIdInvalid)
        }
    }
}
impl fmt::Display for HpId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl HpId {
    /// Exact checked identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
crate::serde_object::object_record! {
    /// Search result for a possible phenotype term with the provider's match details.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeHeader {
        /// Source HP identity.
        pub id: HpId,
        /// Label of the matching term, including empty text if supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Box<str>>,
        /// Search relevance score as supplied by the provider.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub match_score: Option<FiniteNumber>,
        /// Name of the search field in which the term matched.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub matched_field: Option<Box<str>>,
        /// Provider's category for how the query matched the term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub match_type: Option<Box<str>>,
        /// Publisher identity and version when supplied.
        pub attribution: Attribution,
    }
}
/// Phenotype term details supplied by HPO or by Monarch.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "source", rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum PhenotypeCard {
    /// The direct HPO term answer.
    Hpo {
        /// Ontology identifier used to look up the term.
        requested_id: HpId,
        /// Ontology identifier of the term the publisher actually returned.
        returned_id: HpId,
        /// Whole source label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        label: Option<Box<str>>,
        /// Complete definition; empty text remains present.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        definition: Option<Box<str>>,
        /// Full curator comment attached to the HPO term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        comment: Option<Box<str>>,
        /// Source publication references, omitted when empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        publication_references: Option<Box<[Curie]>>,
        /// Number of descendant terms reported by HPO.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(
            feature = "serde",
            serde(
                deserialize_with = "crate::safe_integer::deserialize",
                serialize_with = "crate::safe_integer::serialize"
            )
        )]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        hpo_descendant_count: Option<u64>,
        /// Publisher provenance.
        attribution: Attribution,
    },
    /// The independent Monarch term answer.
    Monarch {
        /// Ontology identifier used to look up the term.
        requested_id: HpId,
        /// Ontology identifier of the term the publisher actually returned.
        returned_id: HpId,
        /// Display label for the Monarch phenotype term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        label: Option<Box<str>>,
        /// Definition or descriptive text supplied for the Monarch term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        description: Option<Box<str>>,
        /// Whether Monarch marks the term as deprecated.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        deprecated: Option<bool>,
        /// Number of descendant terms reported independently by Monarch.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(
            feature = "serde",
            serde(
                deserialize_with = "crate::safe_integer::deserialize",
                serialize_with = "crate::safe_integer::serialize"
            )
        )]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        monarch_descendant_count: Option<u64>,
        /// Association counts separated by the categories and scopes used by Monarch.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        association_counts: Option<Box<[PhenotypeAssociationCount]>>,
        /// Publisher provenance.
        attribution: Attribution,
    },
}
crate::serde_object::object_record! {
    /// Counts for one association collection and category. The counts describe associations, not patients.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeAssociationCount {
        /// Identifier of the counted category in the source result.
        pub key: Curie,
        /// Ontology identifier naming the category of associations counted.
        pub category: Curie,
        /// Display label of the collection or scope counted.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Box<str>>,
        /// Number of associations after applying the source's ontology closure.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: Option<u64>,
        /// Number of directly linked associations in the collection.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count_direct: Option<u64>,
        /// Number of associations after the source includes orthologs.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count_with_orthologs: Option<u64>,
    }
}
crate::serde_object::object_record! {
    /// One alternative label for a phenotype term. HPO labels need not have a relationship class.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeSynonym {
        /// Whole source text.
        pub value: Box<str>,
        /// Relationship of the synonym to the primary term as assigned by Monarch.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub relationship: Option<PhenotypeSynonymClass>,
        /// Publisher provenance.
        pub attribution: Attribution,
    }
}
crate::wire_enum! { described
    /// Publisher synonym relationship class.
    PhenotypeSynonymClass {
        /// The synonym denotes the same concept as the primary term.
        Exact => "exact",
        /// The synonym describes a broader concept than the primary term.
        Broad => "broad",
        /// The synonym describes a narrower concept than the primary term.
        Narrow => "narrow",
        /// The synonym describes a related concept without an exact, broader or narrower classification.
        Related => "related",
    }
}
crate::serde_object::object_record! {
    /// Reference from a phenotype term to a record in another named database.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeXref {
        /// Exact publisher reference.
        pub id: Curie,
        /// Relationship identifier for the cross-reference, when supplied by the publisher.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub predicate: Option<Curie>,
        /// Publisher provenance.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// One direct parent or child link reported for a phenotype term.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeHierarchyLink {
        /// Identifier of the related term. A parent may come from outside the Human Phenotype Ontology.
        pub id: Curie,
        /// Whole related term label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Box<str>>,
        /// Whether the source listed the related term as a parent or child.
        pub relation: PhenotypeHierarchyRelation,
        /// Publisher provenance.
        pub attribution: Attribution,
    }
}

crate::wire_enum! { described
    /// Whether Monarch supplies the link under its parent or child collection.
    PhenotypeHierarchyRelation {
        /// Direct parent from Monarch's `super_classes`.
        Parent => "super_classes",
        /// Direct child from Monarch's `sub_classes`.
        Child => "sub_classes",
    }
}
