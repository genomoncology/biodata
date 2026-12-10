//! Neutral spontaneous report records; codes and arrays carry no causal inference.
mod codes;
mod faers;
mod maude;
mod summary;
mod vaers;
mod values;
pub use codes::{
    FaersActionTaken, FaersActionTakenMeaning, FaersAgeUnit, FaersAgeUnitMeaning, FaersDrugRole,
    FaersDrugRoleMeaning, FaersQualification, FaersQualificationMeaning, FaersReactionOutcome,
    FaersReactionOutcomeMeaning, FaersSerious, FaersSeriousMeaning, FaersSex, FaersSexMeaning,
};
pub use faers::{
    FaersDrug, FaersIdentifiers, FaersPatient, FaersReaction, FaersReport, FaersReportHead,
    FaersReporter, FaersSeriousness,
};
pub use maude::{MaudeDevice, MaudeNarrative, MaudeReport, MaudeReportHead};
pub use summary::{AdverseEventReportSummary, FaersReactionCount};
pub use vaers::{VaersCell, VaersNotice, VaersRow, VaersScope, VaersTable};
pub use values::{FaersSeriousnessFlag, FaersSeriousnessStatus, ReportDate};
/// Opaque published digits with source carried separately, never a prefixed wrapper.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReportId(Box<str>);
impl ReportId {
    /// The original published spelling, including leading zeroes.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl std::str::FromStr for ReportId {
    type Err = crate::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(crate::Error::ReportIdInvalid);
        }
        Ok(Self(value.into()))
    }
}
impl std::fmt::Display for ReportId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
crate::text_value!(
    ReportId,
    "ReportId",
    r"^[0-9]+$",
    "Opaque published digits with source carried separately, never a prefixed wrapper."
);
