//! A publisher's own entry: its identifier and a link to it.
use crate::{SourceIdentifierNamespace, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// A publisher's own entry for a thing: the identifier it assigns, the authority that issues it, and a link.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct PublisherRecord {
        /// Issuing authority as written; the literal unknown means the publisher stated none.
        pub namespace: SourceIdentifierNamespace,
        /// Identifier the publisher assigns to the entry.
        pub id: Text,
        /// Link to the entry on the publisher's site.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}
