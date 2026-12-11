//! Source-native drug records without consumer requests, policy or I/O.
mod authorization;
mod claims;
mod id;
mod identity;
mod interaction;
mod label;
mod native;
mod regulatory;
mod target;
pub use authorization::{AuthorizationDateRole, DrugLabelVersion, DrugMarketAuthorization};
pub use claims::{DrugIndication, DrugIndicationClaim, DrugLabelReference, DrugLabelSection};
pub use id::DrugId;
pub use identity::{
    DrugIdentity, DrugIdentityLevel, DrugIdentityRelation, DrugProduct, DrugRecordDetails,
};
pub use regulatory::{AuthorizationDate, AuthorizationEvent};

pub use interaction::{DrugInteractionClaim, DrugInteractionLevel};
pub use label::{DrugLabelHeading, DrugLabelOutline, DrugLabelPassage};
pub use native::{DrugDiseaseReference, DrugNativeReference, DrugNativeTarget, DrugStage};
pub use target::DrugTargetRelation;
