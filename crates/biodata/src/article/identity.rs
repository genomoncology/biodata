use crate::{Doi, Error, EuropePmcId, Pmcid, Pmid};

macro_rules! identity {
    ($( $(#[$attr:meta])* $field:ident: $ty:ty, )*) => {
        /// The checked identifiers of a publication, at least one of which is present.
        #[derive(Clone, Debug, PartialEq, Eq)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(try_from = "IdentityFields"))]
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        #[cfg_attr(feature = "schema", schemars(!try_from, extend("anyOf" = [
            $({"required": [stringify!($field)]}),*
        ])))]
        pub struct ArticleIdentity {
            $( $(#[$attr])* $field: $ty, )*
        }

        #[cfg(feature = "serde")]
        #[derive(serde::Deserialize)]
        struct IdentityFields {
            $( $(#[$attr])* $field: $ty, )*
        }

        #[cfg(feature = "serde")]
        impl TryFrom<IdentityFields> for ArticleIdentity {
            type Error = Error;
            fn try_from(value: IdentityFields) -> Result<Self, Error> {
                Self::new($(value.$field),*)
            }
        }

        impl ArticleIdentity {
            /// Build an identity from the identifiers supplied by the source.
            pub fn new($( $field: $ty ),*) -> Result<Self, Error> {
                if $( $field.is_none() )&&* {
                    return Err(Error::ArticleIdentityRequired);
                }
                Ok(Self { $($field),* })
            }
        }
    };
}

identity! {
        /// Checked EuropePmcId when supplied.
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "super::publication::present", skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(with = "EuropePmcId"))]
        europepmc_id: Option<EuropePmcId>,
        /// Checked Pmid when supplied.
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "super::publication::present", skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(with = "Pmid"))]
        pmid: Option<Pmid>,
        /// Checked Doi when supplied.
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "super::publication::present", skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(with = "Doi"))]
        doi: Option<Doi>,
        /// Checked Pmcid when supplied.
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "super::publication::present", skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(with = "Pmcid"))]
        pmcid: Option<Pmcid>,
}

impl ArticleIdentity {
    /// The Europe PMC identifier.
    pub fn europepmc_id(&self) -> Option<&EuropePmcId> {
        self.europepmc_id.as_ref()
    }

    /// The PubMed identifier.
    pub fn pmid(&self) -> Option<Pmid> {
        self.pmid
    }

    /// The DOI.
    pub fn doi(&self) -> Option<&Doi> {
        self.doi.as_ref()
    }

    /// The PMC identifier.
    pub fn pmcid(&self) -> Option<Pmcid> {
        self.pmcid
    }
}
