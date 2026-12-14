use super::{
    FaersActionTaken, FaersAgeUnit, FaersDrugRole, FaersQualification, FaersReactionOutcome,
    FaersSerious, FaersSeriousnessFlag, FaersSex, ReportDate, ReportId,
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// Independent overlapping report-level flags; no CTCAE or reaction-outcome conversion.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersSeriousness {
        /// Flag for reported death from FDA FAERS's `seriousnessdeath`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub death: Option<FaersSeriousnessFlag>,
        /// Flag for a reported life-threatening event from FDA FAERS's `seriousnesslifethreatening`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub life_threatening: Option<FaersSeriousnessFlag>,
        /// Flag for reported hospitalization from FDA FAERS's `seriousnesshospitalization`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub hospitalization: Option<FaersSeriousnessFlag>,
        /// Flag for reported disability from FDA FAERS's `seriousnessdisabling`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub disability: Option<FaersSeriousnessFlag>,
        /// Flag for a reported congenital anomaly from FDA FAERS's `seriousnesscongenitalanomali`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub congenital_anomaly: Option<FaersSeriousnessFlag>,
        /// Flag for another reported serious outcome from FDA FAERS's `seriousnessother`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub other: Option<FaersSeriousnessFlag>,
    }
}
crate::serde_object::object_record! {
    /// Patient age at onset, sex and weight as recorded independently in the report.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersPatient {
        /// Numeric age at onset with the reported unit code and its meaning from FDA FAERS's `patientonsetage` and `patientonsetageunit`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub age: Option<crate::WithUnit<crate::FiniteNumber, FaersAgeUnit>>,
        /// Reported sex code and its meaning from FDA FAERS's `patientsex`, retaining an empty code.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub sex: Option<FaersSex>,
        /// Patient weight in kilograms as text from FDA FAERS's `patientweight`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub weight: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Source reporter fields; qualification may be absent.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersReporter {
        /// Reporter qualification code and its meaning from FDA FAERS's `qualification`, including an empty code.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub qualification: Option<FaersQualification>,
        /// Reporter's country code as text, retaining empty strings from FDA FAERS's `reportercountry`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub country: Option<Box<str>>,
    }
}
/// Only the seven reviewed harmonized identifier collections; no administered-product inference.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
// Preserve Some([]) in retained native snapshots; consumer pages disclose counts and rows.
pub struct FaersIdentifiers {
    /// Unique Ingredient Identifiers in source order. An absent list differs from an empty one.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub unii: Option<Box<[Box<str>]>>,
    /// RxNorm concept identifiers in source order. An absent list differs from an empty one.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub rxcui: Option<Box<[Box<str>]>>,
    /// Product National Drug Codes in source order. An absent list differs from an empty one.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub product_ndc: Option<Box<[Box<str>]>>,
    /// Package National Drug Codes in source order. An absent list differs from an empty one.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub package_ndc: Option<Box<[Box<str>]>>,
    /// Structured Product Labeling document identifiers in source order. An absent list differs from an empty one.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub spl_id: Option<Box<[Box<str>]>>,
    /// Structured Product Labeling set identifiers in source order. An absent list differs from an empty one.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub spl_set_id: Option<Box<[Box<str>]>>,
    /// FDA application numbers in source order. An absent list differs from an empty one.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub application_number: Option<Box<[Box<str>]>>,
}
crate::serde_object::object_record! {
    /// One report entry for a drug, recorded separately from the reaction entries.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersDrug {
        /// Reported medicinal product name as text from FDA FAERS's `medicinalproduct`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub product_name: Option<Box<str>>,
        /// Code for the drug's reported role and its meaning from FDA FAERS's `drugcharacterization`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub role: Option<FaersDrugRole>,
        /// Reported reason for using the drug as text from FDA FAERS's `drugindication`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub indication: Option<Box<str>>,
        /// Route of administration code as text from FDA FAERS's `drugadministrationroute`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub administration_route: Option<Box<str>>,
        /// Reported drug authorization number as text from FDA FAERS's `drugauthorizationnumb`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub authorization_number: Option<Box<str>>,
        /// Reported batch number as text from FDA FAERS's `drugbatchnumb`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub batch_number: Option<Box<str>>,
        /// Reported cumulative dose as text from FDA FAERS's `drugcumulativedosagenumb`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub cumulative_dose: Option<Box<str>>,
        /// Unit code for the cumulative dose as text from FDA FAERS's `drugcumulativedosageunit`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub cumulative_dose_unit: Option<Box<str>>,
        /// Reported dosage form as text from FDA FAERS's `drugdosageform`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dose_form: Option<Box<str>>,
        /// Free text describing the dose from FDA FAERS's `drugdosagetext`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dosage_text: Option<Box<str>>,
        /// Date drug use ended from FDA FAERS's `drugenddate`. If parsing fails, this holds the supplied text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub end_date: Option<ReportDate>,
        /// E2B format code for the end date as text from FDA FAERS's `drugenddateformat`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub end_date_format: Option<Box<str>>,
        /// Reported definition of the dose interval as text from FDA FAERS's `drugintervaldosagedefinition`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dose_interval_definition: Option<Box<str>>,
        /// Reported number of units in the dose interval as text from FDA FAERS's `drugintervaldosageunitnumb`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dose_interval_unit_number: Option<Box<str>>,
        /// Reported recurrence code after giving the drug again from FDA FAERS's `drugrecurreadministration`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub readministration_result: Option<Box<str>>,
        /// Reported number of separate doses as text from FDA FAERS's `drugseparatedosagenumb`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub separate_dose_count: Option<Box<str>>,
        /// Date drug use started from FDA FAERS's `drugstartdate`. If parsing fails, this holds the supplied text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub start_date: Option<ReportDate>,
        /// E2B format code for the start date as text from FDA FAERS's `drugstartdateformat`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub start_date_format: Option<Box<str>>,
        /// Reported structured dose amount as text from FDA FAERS's `drugstructuredosagenumb`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub structured_dose: Option<Box<str>>,
        /// Unit code for the structured dose as text from FDA FAERS's `drugstructuredosageunit`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub structured_dose_unit: Option<Box<str>>,
        /// Reported length of treatment as text from FDA FAERS's `drugtreatmentduration`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub treatment_duration: Option<Box<str>>,
        /// Unit code for the length of treatment as text from FDA FAERS's `drugtreatmentdurationunit`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub treatment_duration_unit: Option<Box<str>>,
        /// Reported action taken with the drug, as a code and its meaning from FDA FAERS's `actiondrug`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub action_taken: Option<FaersActionTaken>,
        /// Additional drug information code as text from FDA FAERS's `drugadditional`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub additional_information: Option<Box<str>>,
        /// Harmonized identifier lists attached to this drug row from FDA FAERS's `openfda`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub identifiers: Option<FaersIdentifiers>,
    }
}
crate::serde_object::object_record! {
    /// Reaction term, MedDRA release and reported outcome for one reaction entry.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersReaction {
        /// Source reaction label as a concept from FDA FAERS's `reactionmeddrapt`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub term: Option<crate::SourceConcept>,
        /// Reported MedDRA version for the reaction term as text from FDA FAERS's `reactionmeddraversionpt`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub vocabulary_version: Option<Box<str>>,
        /// Reported reaction outcome code and its meaning from FDA FAERS's `reactionoutcome`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub outcome: Option<FaersReactionOutcome>,
    }
}
crate::serde_object::object_record! {
    /// Report-level FAERS facts without the drug and reaction rows, so a summary can hold them alone.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersReportHead {
        /// Opaque report identifier from FDA FAERS's `safetyreportid`.
        pub report_id: ReportId,
        /// Report version as text from FDA FAERS's `safetyreportversion`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub report_version: Option<Box<str>>,
        /// Date first received, preserving its reported precision from FDA FAERS's `receivedate`.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub received: Option<ReportDate>,
        /// E2B format code for the first receipt date as text from FDA FAERS's `receivedateformat`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub received_format: Option<Box<str>>,
        /// Date the latest information was received from FDA FAERS's `receiptdate`. If parsing fails, this holds the supplied text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub latest_received: Option<ReportDate>,
        /// E2B format code for the latest receipt date as text from FDA FAERS's `receiptdateformat`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub latest_received_format: Option<Box<str>>,
        /// Date the report was transmitted from FDA FAERS's `transmissiondate`. If parsing fails, this holds the supplied text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub transmitted: Option<ReportDate>,
        /// E2B format code for the transmission date as text from FDA FAERS's `transmissiondateformat`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub transmitted_format: Option<Box<str>>,
        /// Report-level seriousness code and its meaning from FDA FAERS's `serious`, including an empty code.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub serious: Option<FaersSerious>,
        /// Separate flags for the outcomes used to report seriousness.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub seriousness: Option<FaersSeriousness>,
        /// Patient's age at onset, sex and weight, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub patient: Option<FaersPatient>,
        /// Details about the primary reporter from FDA FAERS's `primarysource`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reporter: Option<FaersReporter>,
        /// Unchanged text of FDA FAERS's `patient.summary.narrativeincludeclinical`; openFDA fills it with the case event date only, and its public data carries no case narrative.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub case_event_date: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Neutral kept FAERS facts with independent ordered drug and reaction arrays.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct FaersReport {
        /// Report-level facts: identity, dates, seriousness, patient and reporter.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub head: FaersReportHead,
        /// Drug rows in source order from FDA FAERS's `drug`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub drugs: Box<[FaersDrug]>,
        /// Reaction rows in source order from FDA FAERS's `reaction`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub reactions: Box<[FaersReaction]>,
    }
}
