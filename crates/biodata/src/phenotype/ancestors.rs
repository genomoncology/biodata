use crate::Curie;
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One HP term with its OLS label; as an ancestor row the queried term is under it, not the path between them.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeAncestor {
        /// Ancestor term identifier.
        pub id: Curie,
        /// OLS label of the ancestor.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// Whether OLS marks a phenotype term obsolete, and the terms it names to replace it.
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PhenotypeTermStatus {
        /// True when OLS marks the queried term obsolete; an obsolete term lists no ancestors.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub obsolete: Option<bool>,
        /// Terms OLS names as replacing an obsolete queried term (IAO:0100001, term replaced by).
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub replaced_by: Box<[PhenotypeAncestor]>,
    }
}
