//! A transcript annotation row exactly as one annotation component pairs it.
use crate::Text;
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One transcript and the coding and protein notation an annotation component pairs with it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct VariantTranscript {
        /// The component and field that carry the row, such as snpeff.ann.
        pub component: Text,
        /// Transcript identifier exactly as published, including its version.
        pub transcript: Text,
        /// Gene symbol the component states.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub gene: Option<Text>,
        /// Transcript notation from the component's coding field, including n. or r. forms.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub hgvs_c: Option<Text>,
        /// Protein notation from the component, never translated from the coding notation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub hgvs_p: Option<Text>,
    }
}
