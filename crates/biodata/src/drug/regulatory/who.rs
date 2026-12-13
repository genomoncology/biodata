//! WHO medicines: prequalified finished pharmaceutical products and Model List of Essential Medicines listings.
use crate::{PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::wire_enum! {
    /// Why a WHO prequalification row carries no prequalification date.
    WhoDateStatus {
        /// WHO publishes no date for this product: its Date of Prequalification cell is blank.
        NotPublished => "not-published",
        /// WHO's Date of Prequalification cell holds text that is not a day, month and year; the text stays in date_of_prequalification.
        Unreadable => "unreadable"
    }
}
crate::serde_object::object_record! {
    /// Every published cell of one WHO prequalified finished pharmaceutical product record, including empty cells.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugWhoRow {
        /// WHO Reference Number exactly as published, including spaces and punctuation.
        pub reference: Text,
        /// WHO's combined INN, Dosage Form and Strength cell; never split or interpreted.
        pub inn_dosage_form_strength: Box<str>,
        /// WHO's Product Type cell, kept even when empty.
        pub product_type: Box<str>,
        /// WHO's Therapeutic Area wording.
        pub therapeutic_area: Box<str>,
        /// WHO's Applicant wording.
        pub applicant: Box<str>,
        /// WHO's Dosage Form cell, independent of the combined cell.
        pub dosage_form: Box<str>,
        /// WHO's Basis of Listing wording.
        pub basis_of_listing: Box<str>,
        /// WHO's Date of Prequalification text, including spacing and empty strings.
        pub date_of_prequalification: Box<str>,
        /// Date of Prequalification as a calendar date; absent when prequalified_on_status says why.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub prequalified_on: Option<PublisherDate>,
        /// Why prequalified_on is absent: a blank cell, or a cell that is not a WHO date; absent with a date.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub prequalified_on_status: Option<WhoDateStatus>,
    }
}
crate::serde_object::object_record! {
    /// One WHO eEML recommendation: a medicine's listing on the Model List of Essential Medicines for one indication.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugEssentialMedicineListing {
        /// eEML recommendation number.
        pub id: Text,
        /// The recommendation's eEML page.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Text,
        /// The listed medicine, when the drug asked for is only its therapeutic alternative here.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub alternative_to: Option<Text>,
        /// `core` or `complementary`: which part of the Model List holds this listing; any other eEML value as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub list: Option<Text>,
        /// EML section, numbered as the Model List numbers it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub section: Option<Text>,
        /// Indication, as the eEML names it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub indication: Option<Text>,
        /// The indication's ICD-11 code.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub icd11: Option<Text>,
        /// The eEML's status for this indication, as published, such as `AddedToEml`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub status: Option<Text>,
        /// The earliest Expert Committee decision to add this listing: the edition it was added in.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub added: Option<PublisherDate>,
        /// Each distinct Expert Committee decision on this listing, latest first, as the eEML gives them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub decisions: Box<[DrugEssentialMedicineDecision]>,
        /// Whether the listing is also on the EML for children (EMLc).
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub children: Option<bool>,
        /// Therapeutic alternatives the listing names (the Model List's square box).
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub alternatives: Box<[Text]>,
        /// ATC codes of the listed medicine.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub atc: Box<[Text]>,
        /// Listed formulations and strengths.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub formulations: Box<[Text]>,
        /// The Expert Committee's recommendation text; omitted when it repeats the listing before it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub committee: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One WHO Expert Committee decision on an essential medicine listing.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugEssentialMedicineDecision {
        /// The decision as the eEML types it, such as `DecisionToAdd`.
        pub decision: Text,
        /// The decision's date.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub date: Option<PublisherDate>,
        /// `core` or `complementary`, as for the listing.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub list: Option<Text>,
    }
}
