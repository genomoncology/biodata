//! FDA device submissions, 510(k) clearances and device recalls as openFDA states them.
use crate::{
    DeviceRecallNumber, DeviceSubmission, DiagnosticDeviceId, PmaNumber, PmaSupplementCell,
    PublisherDate, Text,
};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// The identity and decision of an FDA premarket approval submission: the part of a `DeviceSubmission` that names it.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DeviceSubmissionHeader {
        /// FDA identifier for the premarket approval application.
        pub pma_number: PmaNumber,
        /// Supplement number reported by FDA. A blank value identifies the base application and an absent value means the field was omitted.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub supplement_number: Option<PmaSupplementCell>,
        /// Proprietary or brand name under which the device is marketed. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub trade_name: Option<Box<str>>,
        /// Company that submitted the premarket approval application. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub applicant: Option<Box<str>>,
        /// Date of the FDA's decision, in YYYY-MM-DD in openFDA. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub decision_date: Option<Box<str>>,
        /// FDA code for the outcome of the submission, such as approval or withdrawal. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub decision_code: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// The dates, review panel, product code and supplement fields of an FDA premarket approval submission.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DeviceSubmissionMetadata {
        /// Date the FDA received the submission, in YYYY-MM-DD in openFDA. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub date_received: Option<Box<str>>,
        /// Date of the Federal Register notice, in YYYY-MM-DD in openFDA. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub fed_reg_notice_date: Option<Box<str>>,
        /// Code for the FDA review panel for the device category. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub advisory_committee: Option<Box<str>>,
        /// Full name of the FDA review panel for the device category. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub advisory_committee_description: Option<Box<str>>,
        /// FDA's three-letter code for the device category. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_code: Option<Box<str>>,
        /// Review track or category for the supplement. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub supplement_type: Option<Box<str>>,
        /// Reason for the supplement, such as a change in labeling. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub supplement_reason: Option<Box<str>>,
    }
}
impl From<&DeviceSubmission> for DeviceSubmissionHeader {
    fn from(row: &DeviceSubmission) -> Self {
        Self {
            pma_number: row.pma_number.clone(),
            supplement_number: row.supplement_number.clone(),
            trade_name: row.trade_name.clone(),
            applicant: row.applicant.clone(),
            decision_date: row.decision_date.clone(),
            decision_code: row.decision_code.clone(),
        }
    }
}
impl From<&DeviceSubmission> for DeviceSubmissionMetadata {
    fn from(row: &DeviceSubmission) -> Self {
        Self {
            date_received: row.date_received.clone(),
            fed_reg_notice_date: row.fed_reg_notice_date.clone(),
            advisory_committee: row.advisory_committee.clone(),
            advisory_committee_description: row.advisory_committee_description.clone(),
            product_code: row.product_code.clone(),
            supplement_type: row.supplement_type.clone(),
            supplement_reason: row.supplement_reason.clone(),
        }
    }
}
crate::serde_object::object_record! {
    /// An FDA 510(k) premarket notification or De Novo request as openFDA's 510(k) dataset states it, separate from premarket approval.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DeviceClearance {
        /// FDA's K number or De Novo DEN number for the submission.
        pub k_number: DiagnosticDeviceId,
        /// Name of the device as openFDA gives it. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device_name: Option<Box<str>>,
        /// Company that submitted the premarket notification. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub applicant: Option<Box<str>>,
        /// FDA code for the decision, such as SESE for substantially equivalent or DENG for a De Novo grant. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub decision_code: Option<Box<str>>,
        /// openFDA's description of the decision code, as given. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub decision_description: Option<Box<str>>,
        /// Date of the FDA's decision, in YYYY-MM-DD in openFDA. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub decision_date: Option<Box<str>>,
        /// Date the FDA received the submission, in YYYY-MM-DD in openFDA. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub date_received: Option<Box<str>>,
        /// FDA's three-letter code for the device category. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_code: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// The identity of one FDA medical device product recall record, independent of event grouping.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DeviceRecallHeader {
        /// FDA's product recall number, from openFDA's `product_res_number`.
        pub recall_number: DeviceRecallNumber,
        /// FDA's recall event number, from `res_event_number`; several product recalls can share one event.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub event_number: Option<Text>,
        /// The firm that recalls the product, from `recalling_firm`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub firm: Option<Text>,
        /// FDA's three-letter code for the device category.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_code: Option<Text>,
        /// FDA's status for the recall, from `recall_status`, without reading completion into it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub status: Option<Text>,
        /// Date the recall began, from `event_date_initiated`, at the day the source gives.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub initiated: Option<PublisherDate>,
    }
}
crate::serde_object::object_record! {
    /// One FDA medical device product recall record, with the fields of the enforcement record that shares its recall number.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DeviceRecall {
        /// The recall's number, event, firm, product code, status and start date.
        pub header: DeviceRecallHeader,
        /// FDA's reason for the recall, from `reason_for_recall`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reason: Option<Text>,
        /// FDA's description of the root cause, from `root_cause_description`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub root_cause: Option<Text>,
        /// FDA's description of the recalled product, from `product_description`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_description: Option<Text>,
        /// Where the product was distributed, from `distribution_pattern`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub distribution_pattern: Option<Text>,
        /// Recall class, such as Class I, from the enforcement record with the same recall number; absent without that record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Text>,
        /// Whether the firm or FDA started the recall, from the enforcement record's `voluntary_mandated`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub voluntary_mandated: Option<Text>,
        /// How the firm first told its customers, from the enforcement record's `initial_firm_notification`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub initial_firm_notification: Option<Text>,
        /// Quantity of product recalled as the enforcement record spells it, from `product_quantity`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_quantity: Option<Text>,
        /// Date FDA classified the recall, from the enforcement record's `center_classification_date`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classified: Option<PublisherDate>,
        /// Date FDA published the recall in its enforcement report, from `report_date`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reported: Option<PublisherDate>,
        /// 510(k) submission numbers the recall record lists at its top level; openFDA's harmonized fields never enter this list.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub k_numbers: Option<Box<[Text]>>,
        /// Premarket approval numbers the recall record lists at its top level.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub pma_numbers: Option<Box<[Text]>>,
    }
}
crate::serde_object::object_record! {
    /// A device recall's header with its classification, product description and reason: the short form of a `DeviceRecall`.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DeviceRecallSummary {
        /// The recall's number, event, firm, product code, status and start date.
        pub header: DeviceRecallHeader,
        /// Recall class, such as Class I, from the enforcement record with the same recall number; absent without that record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Text>,
        /// FDA's description of the recalled product, from `product_description`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_description: Option<Text>,
        /// FDA's reason for the recall, from `reason_for_recall`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reason: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One FDA product code and the matching 510(k) records openFDA's count facet files under it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DeviceProductCodeCount {
        /// FDA's three-letter device product code exactly as the count reply's `term` gives it.
        pub product_code: Text,
        /// Matching 510(k) records with this product code, from the count reply's `count`.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: u64,
    }
}
