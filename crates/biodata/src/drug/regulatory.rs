mod fda;
mod notices;
mod purple_book;
mod recall;
mod who;
use super::DrugId;
use crate::{Attribution, PublisherDate, Text};
pub use fda::{DrugFdaApplication, DrugFdaLetterReference};
pub use fda::{
    DrugFdaDocument, DrugFdaIngredient, DrugFdaLatestSubmission, DrugFdaLetterPurpose,
    DrugFdaOriginalApproval, DrugFdaProduct, DrugFdaProperty, DrugFdaSubmission,
};
pub use notices::DrugSafetyCommunicationText;
pub use notices::DrugSafetySignalReport;
pub use notices::{DrugSafetyCommunication, DrugSafetySignal, DrugWithdrawal};
pub use purple_book::{
    PurpleBookDesignationCount, PurpleBookLicense, PurpleBookLicensedProduct,
    PurpleBookPresentation, PurpleBookProduct, PurpleBookReference,
};
pub use recall::{DrugRecall, DrugRecallClassification, DrugRecallHeader};
#[cfg(feature = "serde")]
use serde::Serialize;
pub use who::{
    DrugEssentialMedicineDecision, DrugEssentialMedicineListing, DrugWhoRow, WhoDateStatus,
};
crate::serde_object::object_record! {
    /// A date from a regulatory record together with the event or milestone it describes.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorizationDate {
        /// Label identifying the event or milestone that this date describes.
        pub role: Text,
        /// Source date at its stated precision.
        pub date: PublisherDate,
    }
}
crate::serde_object::object_record! {
    /// A source-scoped regulator event; never an identity-card field.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorizationEvent {
        /// Identifier assigned by the regulator to the record explaining the event.
        pub record: DrugId,
        /// Product number when the regulator explicitly identifies a product.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_number: Option<Text>,
        /// Jurisdiction explicitly stated by the source.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub jurisdiction: Option<Text>,
        /// Original source status; historical positives imply no current status.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub status: Option<Text>,
        /// Category of regulatory event as reported, such as approval or withdrawal.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<Text>,
        /// Dates recorded for the event, each with its separately stated role.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub dates: Box<[AuthorizationDate]>,
        /// Original indication scope when present.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub indication: Option<Text>,
        /// Source and record identifying the regulatory event.
        pub attribution: Attribution,
    }
}
