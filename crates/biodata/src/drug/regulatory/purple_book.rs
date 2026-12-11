//! FDA Purple Book releases: licensed biological product presentations, their reference products and per-application summaries.
use crate::DrugId;
#[cfg(feature = "serde")]
use serde::Serialize;
crate::canonical_enum! {
    /// FDA's published license type for one Purple Book presentation.
    PurpleBookLicense, SourceUnknown {
        /// FDA lists the presentation under a standalone license.
        Standalone => "351(a)",
        /// FDA lists the presentation as biosimilar.
        Biosimilar => "351(k) Biosimilar",
        /// FDA lists the presentation as interchangeable.
        Interchangeable => "351(k) Interchangeable",
    }
}
crate::serde_object::object_record! {
    /// One product presentation in a dated FDA Purple Book release, with the reference product FDA names for it;
    /// a license type outside the listed types is kept as published.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PurpleBookPresentation {
        /// The application's BLA number.
        pub bla: DrugId,
        /// FDA product number, distinguishing presentations within a BLA.
        pub product_number: Box<str>,
        /// The FDA proprietary name.
        pub name: Box<str>,
        /// The FDA proper name.
        pub proper_name: Box<str>,
        /// Applicant on this FDA presentation row.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub applicant: Option<Box<str>>,
        /// The FDA reference product's proprietary name, empty when none is listed.
        pub reference_name: Box<str>,
        /// The FDA reference product's proper name, empty when none is listed.
        pub reference_proper_name: Box<str>,
        /// BLA of the one standalone application whose names match the reference names FDA lists.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reference_bla: Option<DrugId>,
        /// Candidate BLAs when FDA's reference names occur under several applications.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub reference_bla_candidates: Box<[DrugId]>,
        /// Strength as FDA lists it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub strength: Option<Box<str>>,
        /// Device or presentation wording as FDA lists it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device: Option<Box<str>>,
        /// Route of administration as FDA lists it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub route: Option<Box<str>>,
        /// FDA's published license type for this presentation, when it is one of the listed types.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub license_type: Option<PurpleBookLicense>,
        /// A license type FDA prints that is not one of the listed types, kept as published while license_type stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_license_type: Option<Box<str>>,
        /// Whether FDA lists the presentation as interchangeable.
        pub interchangeable: bool,
        /// Approval date cell as FDA prints it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub approval_date: Option<Box<str>>,
        /// Interchangeability approval date cell as FDA prints it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub interchangeability_date: Option<Box<str>>,
        /// First interchangeable exclusivity expiration date cell as FDA prints it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub first_interchangeable_exclusivity_expiration: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// How many of an application's matching presentations carry one FDA designation; a designation outside the
    /// listed license types is kept as published.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PurpleBookDesignationCount {
        /// Published FDA designation, when it is one of the listed license types.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub license_type: Option<PurpleBookLicense>,
        /// A designation FDA prints that is not one of the listed license types, kept as published while license_type stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_license_type: Option<Box<str>>,
        /// Presentations carrying this designation.
        pub count: u32,
    }
}
crate::serde_object::object_record! {
    /// One reference product FDA names for a set of presentations, with the applications its names match.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PurpleBookReference {
        /// FDA proprietary name of the reference product.
        pub name: Box<str>,
        /// FDA proper name of the reference product.
        pub proper_name: Box<str>,
        /// BLA when the name pair identifies a single reference application.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub bla: Option<DrugId>,
        /// Candidate BLAs when several applications share the published names.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub bla_candidates: Box<[DrugId]>,
    }
}
crate::serde_object::object_record! {
    /// One licensed application in a Purple Book release, summarizing its matching presentations' names, designations and dates.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PurpleBookProduct {
        /// FDA application number.
        pub bla: DrugId,
        /// Proprietary name on the first matching FDA product number.
        pub name: Box<str>,
        /// Other proprietary names FDA lists under this application.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub other_names: Box<[Box<str>]>,
        /// Proper name on the first matching FDA product number.
        pub proper_name: Box<str>,
        /// Other proper names FDA lists under this application.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub other_proper_names: Box<[Box<str>]>,
        /// FDA applicant, when the release records one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub applicant: Option<Box<str>>,
        /// Other applicants FDA lists on matching presentations.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub other_applicants: Box<[Box<str>]>,
        /// The reference products for this application when its presentations name several.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub references: Box<[PurpleBookReference]>,
        /// Number of matching presentations.
        pub presentation_count: u32,
        /// Count of presentations under each FDA designation.
        pub designations: Box<[PurpleBookDesignationCount]>,
        /// Earliest approval date FDA prints among the matching presentations.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub earliest_approval_date: Option<Box<str>>,
        /// Distinct approval date cells when presentations differ or a cell cannot be ordered.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub approval_dates: Box<[Box<str>]>,
        /// Presentations with no approval date, when other presentations have one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub approval_date_unreported: Option<u32>,
        /// Earliest interchangeability approval date FDA prints among the matching presentations.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub earliest_interchangeability_date: Option<Box<str>>,
        /// Distinct interchangeability date cells when presentations differ or a cell cannot be ordered.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub interchangeability_dates: Box<[Box<str>]>,
        /// Presentations with no interchangeability date, when other presentations have one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub interchangeability_date_unreported: Option<u32>,
        /// Distinct first interchangeable exclusivity expiration dates FDA prints.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub first_interchangeable_exclusivity_expirations: Box<[Box<str>]>,
        /// Presentations without an exclusivity expiration date, when other presentations have one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub first_interchangeable_exclusivity_expiration_unreported: Option<u32>,
    }
}
crate::serde_object::object_record! {
    /// One product FDA's Purple Book lists under a licence: its BLA and names.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PurpleBookLicensedProduct {
        /// FDA's BLA number as the Purple Book prints it, six digits without a prefix.
        pub number: Box<str>,
        /// Proprietary name, empty when the list gives none.
        pub brand: Box<str>,
        /// Proper name, empty when the list gives none.
        pub proper: Box<str>,
    }
}
