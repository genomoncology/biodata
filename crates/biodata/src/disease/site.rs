use crate::Text;
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One publisher catalog site, independent of ontology identities.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseSite {
        /// Native publisher site code.
        pub code: Text,
        /// Complete publisher site label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// Publisher active-state flag.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub active: Option<bool>,
    }
}
