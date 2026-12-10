//! A publisher's database release, which any source can state.
use crate::{PartialDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// A publisher's database release number and date, apart from record data and retrieval time.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct SourceRelease {
        /// Publisher's database release number, such as 50.0.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// Date the publisher released that database version.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub updated: Option<PartialDate>,
    }
}
