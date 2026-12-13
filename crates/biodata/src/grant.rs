//! NIH RePORTER award records as RePORTER publishes them.
use crate::Text;
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One NIH award, or one component of a multi-part award, for one fiscal year.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Grant {
        /// Full NIH project number for this year, such as 5P50CA265826-04; a parent and its
        /// components share it.
        pub project: Text,
        /// Component ID within a multi-part award; absent on the parent and on single awards.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub subproject: Option<Text>,
        /// Core project number shared by every year of the project, such as P50CA265826.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub core_project: Option<Text>,
        /// NIH fiscal year of this award.
        pub fiscal_year: u32,
        /// Title of the funded project.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Text>,
        /// NIH activity code, such as R01, R35 or P50.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub activity: Option<Text>,
        /// Administering NIH institute or center.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub institute: Option<GrantInstitute>,
        /// Funded organization.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub organization: Option<GrantOrganization>,
        /// This fiscal year's total cost in US dollars, direct plus indirect, as RePORTER states it.
        /// A parent row's amount already includes its components' amounts.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub award_amount: Option<u64>,
        /// Project start date, such as 2021-09-01.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub start: Option<Text>,
        /// Project end date, such as 2026-08-31.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub end: Option<Text>,
        /// Principal investigators as RePORTER names them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub investigators: Box<[GrantInvestigator]>,
        /// RePORTER project details page.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// An NIH institute or center.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GrantInstitute {
        /// Abbreviation, such as NCI.
        pub abbreviation: Text,
        /// Full name of the institute or center.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A funded organization as RePORTER spells it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GrantOrganization {
        /// Organization name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// City where the organization is located.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub city: Option<Text>,
        /// State or province where the organization is located.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub state: Option<Text>,
        /// Country where the organization is located.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub country: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A principal investigator on an award row.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GrantInvestigator {
        /// Name as RePORTER gives it.
        pub name: Text,
        /// Whether this is the contact principal investigator.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "std::ops::Not::not")
        )]
        pub contact: bool,
        /// RePORTER person profile ID.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub profile_id: Option<u64>,
    }
}
