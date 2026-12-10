use crate::{DiseaseRelation, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One publisher cross-reference and its available outbound target.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiseaseXref {
        /// Native relation and its attribution.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub relation: DiseaseRelation,
        /// Publisher-supplied HTTP(S) target, copied as supplied. Its destination is unverified.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub target_url: Option<Text>,
    }
}

impl From<DiseaseRelation> for DiseaseXref {
    fn from(relation: DiseaseRelation) -> Self {
        Self {
            relation,
            target_url: None,
        }
    }
}
