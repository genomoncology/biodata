//! Registry site records retain source contacts and never imply trial recruitment.
use crate::FiniteNumber;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// One source site, kept whole during pagination.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialLocation {
        /// Source facility name, absent only when not supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub facility: Option<Box<str>>,
        /// City in which the study site is located.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub city: Option<Box<str>>,
        /// Source state or region.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub state: Option<Box<str>>,
        /// Source postal code.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub zip: Option<Box<str>>,
        /// Country in which the study site is located.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub country: Option<Box<str>>,
        /// Recruitment status reported for the individual site.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub status: Option<TrialSiteStatus>,
        /// Site status outside the listed statuses, kept as the registry wrote it while status
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_status: Option<Box<str>>,
        /// Registry coordinates without a derived distance.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub coordinates: Option<TrialCoordinates>,
        /// Contacts belong only to this site, in source order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub contacts: Box<[TrialContact]>,
    }
}
crate::serde_object::object_record! {
    /// A registry contact with its source role and original contact details.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialContact {
        /// Name of the person or office listed as the study contact.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Box<str>>,
        /// Source contact role, absent if the registry omitted it.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub role: Option<TrialContactRole>,
        /// Contact role outside the listed roles, kept as the registry wrote it while role stays
        /// empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_role: Option<Box<str>>,
        /// Source telephone number, without normalization.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub phone: Option<Box<str>>,
        /// Source extension, kept separate from the number.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub phone_ext: Option<Box<str>>,
        /// Source email address.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub email: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// An overall official, distinct from a central or site contact.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialOfficial {
        /// Registered name.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Box<str>>,
        /// Source organization.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub affiliation: Option<Box<str>>,
        /// Source official role.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub role: Option<TrialOfficialRole>,
        /// Official role outside the listed roles, kept as the registry wrote it while role stays
        /// empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_role: Option<Box<str>>,
    }
}
crate::wire_enum! {
    /// Recruitment status of an individual site in the trial.
    TrialSiteStatus {
        /// Not yet recruiting at this site.
        NotYetRecruiting => "NOT_YET_RECRUITING",
        /// Recruiting at this site.
        Recruiting => "RECRUITING",
        /// Enrolling by invitation at this site.
        EnrollingByInvitation => "ENROLLING_BY_INVITATION",
        /// Active but not recruiting at this site.
        ActiveNotRecruiting => "ACTIVE_NOT_RECRUITING",
        /// Temporarily suspended at this site.
        Suspended => "SUSPENDED",
        /// Terminated at this site.
        Terminated => "TERMINATED",
        /// Completed at this site.
        Completed => "COMPLETED",
        /// Withdrawn at this site.
        Withdrawn => "WITHDRAWN",
        /// Available at this site.
        Available => "AVAILABLE",
    }
}
crate::wire_enum! {
    /// Role assigned to the named contact, such as study chair or investigator.
    TrialContactRole {
        /// Named contact.
        Contact => "CONTACT",
        /// Study chair.
        StudyChair => "STUDY_CHAIR",
        /// Study director.
        StudyDirector => "STUDY_DIRECTOR",
        /// Principal investigator.
        PrincipalInvestigator => "PRINCIPAL_INVESTIGATOR",
        /// Sub-investigator.
        SubInvestigator => "SUB_INVESTIGATOR",
    }
}
crate::wire_enum! {
    /// Role held by an official responsible for the study as a whole.
    TrialOfficialRole {
        /// Sub-investigator.
        SubInvestigator => "SUB_INVESTIGATOR",
        /// Principal investigator.
        PrincipalInvestigator => "PRINCIPAL_INVESTIGATOR",
        /// Study director.
        StudyDirector => "STUDY_DIRECTOR",
        /// Study chair.
        StudyChair => "STUDY_CHAIR",
    }
}
/// Checked geographic coordinates in degrees; no genomic coordinate type is involved.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "Coordinates"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Coordinates"))]
pub struct TrialCoordinates {
    latitude: FiniteNumber,
    longitude: FiniteNumber,
}

#[cfg_attr(feature = "serde", derive(Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Coordinates {
    /// Latitude in degrees.
    #[cfg_attr(feature = "schema", schemars(range(min = -90, max = 90)))]
    latitude: FiniteNumber,
    /// Longitude in degrees.
    #[cfg_attr(feature = "schema", schemars(range(min = -180, max = 180)))]
    longitude: FiniteNumber,
}
impl TryFrom<Coordinates> for TrialCoordinates {
    type Error = crate::Error;
    fn try_from(v: Coordinates) -> Result<Self, Self::Error> {
        if !(-90.0..=90.0).contains(&f64::from(v.latitude))
            || !(-180.0..=180.0).contains(&f64::from(v.longitude))
        {
            return Err(crate::Error::TrialCoordinatesInvalid);
        }
        Ok(Self {
            latitude: v.latitude,
            longitude: v.longitude,
        })
    }
}

impl TrialCoordinates {
    /// Source latitude in degrees.
    pub fn latitude(&self) -> FiniteNumber {
        self.latitude
    }
    /// Source longitude in degrees.
    pub fn longitude(&self) -> FiniteNumber {
        self.longitude
    }
    /// Validate source latitude and longitude before admitting a registry record.
    pub fn new(latitude: FiniteNumber, longitude: FiniteNumber) -> Result<Self, crate::Error> {
        Self::try_from(Coordinates {
            latitude,
            longitude,
        })
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(TrialCoordinates, Coordinates);
