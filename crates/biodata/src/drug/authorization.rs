use super::AuthorizationDate;
use crate::{PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One market's own record of a drug's authorization, as that market's regulator lists it; dates and statuses stay in that market's words.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugMarketAuthorization {
        /// Regulator's number for the record, such as an FDA application number, an EMA product number or a WHO reference number.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub record: Option<Text>,
        /// Name the record gives the product, such as a brand, a medicine name or an INN with dosage form and strength.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Sponsor, marketing authorisation holder or applicant the record names.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub holder: Option<Text>,
        /// Each distinct status the regulator states for the record, in its own words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub status: Box<[Text]>,
        /// The record's first approval, with the date role the regulator gives it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub first_approval: Option<AuthorizationDate>,
        /// Public page for the record at the regulator.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One date role a regulator uses on its records, with the regulator's own words for it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorizationDateRole {
        /// Date role as it appears in the records' dates.
        pub role: Text,
        /// The regulator's published caption for dates in this role; absent when it publishes none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// Procedure reference the regulator shows beside dates in this role; absent when it shows none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub procedure: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One label version a regulator archives for an application: the supplement whose approval it came with, and its documents.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugLabelVersion {
        /// Status date the regulator gives the supplement's approval.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub approved: Option<PublisherDate>,
        /// Submission type and number, such as `SUPPL 4`.
        pub submission: Text,
        /// Web address of the label document archived for the supplement.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub label: Option<Text>,
        /// Web address of the approval letter archived for the supplement.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub letter: Option<Text>,
    }
}
