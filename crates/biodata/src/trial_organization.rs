//! Organizations a trial registry lists as sites; names are not unique identities.
use crate::{Text, TrialCoordinates};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One organization a trial registry lists, with its published address, contacts and trial
    /// count. The registry assigns no organization identifier.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialOrganization {
        /// Organization name as the registry lists it; several locations may share it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Number of trials the registry lists at this organization, across every trial status,
        /// closed trials included.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: Option<u64>,
        /// City in which the organization is located.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub city: Option<Text>,
        /// State or province in which the organization is located.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub state_or_province: Option<Text>,
        /// Country in which the organization is located.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub country: Option<Text>,
        /// First line of the street address.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub address_line_1: Option<Text>,
        /// Second line of the street address.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub address_line_2: Option<Text>,
        /// Postal or ZIP code of the address.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub postal_code: Option<Text>,
        /// Organization family or network the registry groups this organization under.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub family: Option<Text>,
        /// Email address published for the organization.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub email: Option<Text>,
        /// Fax number published for the organization.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub fax: Option<Text>,
        /// Name of the public contact, such as Site Public Contact.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub contact_name: Option<Text>,
        /// Telephone number of the public contact.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub contact_phone: Option<Text>,
        /// Email address of the public contact.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub contact_email: Option<Text>,
        /// Geographic point the registry publishes for the organization.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub coordinates: Option<TrialCoordinates>,
        /// Whether the registry marks the organization as a Veterans Affairs site.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub va: Option<bool>,
    }
}
