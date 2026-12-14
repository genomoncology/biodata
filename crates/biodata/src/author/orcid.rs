use super::{OrcidClientId, OrcidId};
use crate::{PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
/// Only public source visibility is admitted; legacy uppercase is an alias.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "str", extend("enum" = ["public", "PUBLIC"])))]
pub enum OrcidPublicVisibility {
    /// A public source assertion.
    #[cfg_attr(feature = "serde", serde(rename = "public", alias = "PUBLIC"))]
    Public,
}
crate::serde_object::object_record! {
    /// Identifier for a work in a database outside ORCID, with its relationship to the work.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct OrcidExternalId {
        /// Identifier scheme assigned in ORCID's `external-id-type`, such as DOI.
        pub namespace: crate::SourceIdentifierNamespace,
        /// Identifier as written in the external database's scheme.
        pub id: Text,
        /// How the identifier relates to the work, such as identifying the work itself or a containing work.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub relationship: Option<Text>,
        /// Link to the record named by the external identifier.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Source and assertion origin remain distinct provider claims.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct OrcidAssertionSource {
        /// ORCID iD of the person who supplied the work assertion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub source_orcid: Option<OrcidId>,
        /// Identifier of the ORCID client application that supplied the assertion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub source_client_id: Option<OrcidClientId>,
        /// Name displayed for the person or application supplying the assertion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub source_name: Option<Text>,
        /// ORCID iD of the person identified as the origin of the assertion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub assertion_origin_orcid: Option<OrcidId>,
        /// Identifier of the client application identified as the assertion's origin.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub assertion_origin_client_id: Option<OrcidClientId>,
        /// Name displayed for the origin of the work assertion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub assertion_origin_name: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One public work summary within an ORCID work group. Each summary remains a separate assertion.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct OrcidWorkAssertion {
        /// Source assertion identifier scoped to this ORCID record.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub put_code: std::num::NonZeroU64,
        /// Title given to the work in this ORCID summary.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub title: Option<Text>,
        /// Subtitle of the work in this ORCID summary.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub subtitle: Option<Text>,
        /// Translated title supplied for this work.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub translated_title: Option<Text>,
        /// ORCID's classification of the work, such as journal article or dataset.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub work_type: Option<Text>,
        /// Publication date with the stated year, month or day precision.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub publication_date: Option<PublisherDate>,
        /// Name of the journal that published this work.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub journal_title: Option<Text>,
        /// Web address given for the work in the summary.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
        /// External work identifiers attached to this assertion, in source order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub external_ids: Box<[OrcidExternalId]>,
        /// Attribution for the submitter and origin of the assertion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub source: Option<OrcidAssertionSource>,
        /// Only public assertions belong to this product.
        pub visibility: OrcidPublicVisibility,
        /// Display order value stored as text in the assertion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub display_index: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// An ORCID work group containing one or more assertions about a work.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct OrcidWorkGroup {
        /// External identifiers attached to the group itself, in source order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub external_ids: Box<[OrcidExternalId]>,
        /// Public summaries in the order listed by ORCID within the group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub assertions: Box<[OrcidWorkAssertion]>,
    }
}
impl std::str::FromStr for OrcidPublicVisibility {
    type Err = crate::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "public" | "PUBLIC" => Ok(Self::Public),
            _ => Err(crate::Error::AuthorIdSyntax),
        }
    }
}
impl std::fmt::Display for OrcidPublicVisibility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("public")
    }
}
