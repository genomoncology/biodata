use crate::{
    DiagnosticDeviceId, FdaDrugApplication, PmaNumber, PmaSupplement, PmaSupplementCell,
    WhoProductId,
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
crate::serde_object::object_record! {
    /// Whole WHO listing, retaining each original product-code row in source order.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(inline))]
    pub struct WhoIvdProduct {
        /// Identifier for the WHO product listing.
        pub id: WhoProductId,
        /// All original rows belonging to this exact product, without clipping.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub native_rows: Box<[WhoIvdRow]>,
    }
}
crate::serde_object::object_record! {
    /// One original WHO CSV row; each repeated field retains its own row scope.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct WhoIvdRow {
        /// Full name under which the product is listed by WHO.
        pub product_name: Box<str>,
        /// Product code on this WHO listing row.
        pub product_code: Box<str>,
        /// Assay format text from the product listing.
        pub assay_format: Box<str>,
        /// Manufacturer named in this product listing row.
        pub manufacturer: Box<str>,
        /// Marker text as recorded on the WHO listing row.
        pub marker: Box<str>,
        /// Regulatory version label on the WHO listing row.
        pub regulatory_version: Box<str>,
        /// Year of prequalification written in the WHO listing cell.
        pub prequalification_year: Box<str>,
    }
}
crate::serde_object::object_record! {
    /// An FDA premarket approval submission. A blank supplement cell identifies the base application, while an absent cell leaves the supplement unknown.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DeviceSubmission {
        /// FDA identifier for the premarket approval application.
        pub pma_number: PmaNumber,
        /// Supplement number reported by FDA. A blank value identifies the base application and an absent value means the field was omitted.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub supplement_number: Option<PmaSupplementCell>,
        /// Proprietary or brand name under which the device is marketed, such as FoundationOne CDx. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub trade_name: Option<Box<str>>,
        /// Company that submitted the premarket approval application, such as Medtronic, Inc. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub applicant: Option<Box<str>>,
        /// Common descriptive name for the type of device, as given by the applicant, such as Pulse generator, permanent, implantable. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub generic_name: Option<Box<str>>,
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
        /// Approval order statement explaining the reason for FDA approval. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ao_statement: Option<Box<str>>,
        /// FDA docket number, the identifier of the public FDA file for the approval decision; blank in many records. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub docket_number: Option<Box<str>>,
        /// Whether FDA granted the submission expedited review, given by openFDA as Y or N. An empty string differs from an absent value.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub expedited_review_flag: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// Exact executable PMA identity established by a companion row’s device cell.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct PmaIdentity {
        /// FDA identifier for the underlying premarket approval application.
        pub pma_number: PmaNumber,
        /// FDA supplement number when a particular supplement is identified.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub supplement_number: Option<PmaSupplement>,
    }
}
crate::serde_object::object_record! {
    /// Whole physical source-table cell and its own links.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiagnosticCell {
        /// Original complete text, including empty strings and line breaks.
        pub text: Box<str>,
        /// Links present in this cell, in their published order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub links: Box<[DiagnosticCellLink]>,
    }
}
crate::serde_object::object_record! {
    /// Source link without a name-based identity inference.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiagnosticCellLink {
        /// Original source URL.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri-reference")))]
        pub href: Box<str>,
        /// Text displayed for the link in the table cell, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// A typed drug application established by its own complete source cell and link.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DiagnosticDrugApplication {
        /// Published NDA/BLA prefix and six digits.
        pub id: FdaDrugApplication,
        /// The same cell’s owned source URL.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Box<str>,
    }
}
/// A physical companion-table row; the two table layouts cannot acquire each other’s cells.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum CompanionDiagnosticRelation {
    /// One row of the FDA table of individual companion diagnostics.
    Individual {
        /// Immutable local snapshot revision, not a publisher row ID.
        snapshot: Box<str>,
        /// Zero-based physical data-row index in its table.
        index: u32,
        /// Whole cells keyed by this table’s exact headers.
        cells: CompanionIndividualCells,
        /// Device facts from this row’s own dedicated device cell only.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        device_ids: Box<[DiagnosticDeviceId]>,
        /// Unambiguous typed applications owned by this row’s drug cell.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        drug_applications: Box<[DiagnosticDrugApplication]>,
    },
    /// One row of the FDA table of companion diagnostic groups.
    Group {
        /// Immutable local snapshot revision, not a publisher row ID.
        snapshot: Box<str>,
        /// Zero-based physical data-row index in its table.
        index: u32,
        /// Whole cells keyed by this table’s exact headers.
        cells: CompanionGroupCells,
        /// Device facts from this row’s own dedicated device cell only.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        device_ids: Box<[DiagnosticDeviceId]>,
        /// Unambiguous typed applications owned by this row’s drug cell.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        drug_applications: Box<[DiagnosticDrugApplication]>,
    },
}
crate::serde_object::object_record! {
    /// Captured cells in a row from the FDA individual companion diagnostic table, keyed by column heading.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CompanionIndividualCells {
        /// Complete original diagnostic cell.
        #[cfg_attr(feature = "serde", serde(rename = "Diagnostic Name (Manufacturer)"))]
        pub diagnostic: DiagnosticCell,
        /// Complete original indication cell.
        #[cfg_attr(feature = "serde", serde(rename = "Indication - Sample Type"))]
        pub indication: DiagnosticCell,
        /// Complete original drug cell.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "Drug Trade Name (Generic) NDA / BLA")
        )]
        pub drug: DiagnosticCell,
        /// Complete original biomarker cell.
        #[cfg_attr(feature = "serde", serde(rename = "Biomarker(s)"))]
        pub biomarker: DiagnosticCell,
        /// Complete original details cell.
        #[cfg_attr(feature = "serde", serde(rename = "Biomarker(s) (Details)"))]
        pub details: DiagnosticCell,
        /// Complete original device cell.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "PMA / 510(k) /\n513(f)(2) / HDE (Approval / Clearance / Grant Date)")
        )]
        pub device: DiagnosticCell,
    }
}
crate::serde_object::object_record! {
    /// Captured cells in a row from the FDA companion diagnostic group table, keyed by column heading.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CompanionGroupCells {
        /// Complete original diagnostic cell.
        #[cfg_attr(feature = "serde", serde(rename = "Diagnostic Name\n(Manufacturer)"))]
        pub diagnostic: DiagnosticCell,
        /// Complete original indication cell.
        #[cfg_attr(feature = "serde", serde(rename = "Indication(s) - Sample Type"))]
        pub indication: DiagnosticCell,
        /// Complete original device cell.
        #[cfg_attr(feature = "serde", serde(rename = "PMA (Approval Date)"))]
        pub device: DiagnosticCell,
        /// Complete drug group cell as text.
        #[cfg_attr(
            feature = "serde",
            serde(
                rename = "Device Indication for a Specific Group of Oncology Therapeutic Products and Trade Name (Generic) – NDA/BLA"
            )
        )]
        pub drug_group: DiagnosticCell,
    }
}
crate::serde_object::object_record! {
    /// A WHO product with the name, manufacturer, marker and prequalification year from its first matching row: the short form of a `WhoIvdProduct`.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct WhoIvdSummary {
        /// Identifier for the WHO product listing.
        pub id: WhoProductId,
        /// Full name under which the product is listed by WHO, unmodified.
        pub product_name: Box<str>,
        /// Manufacturer named in the row, unmodified.
        pub manufacturer: Box<str>,
        /// Marker text as recorded on the row, unmodified.
        pub marker: Box<str>,
        /// Year of prequalification written in the same row's cell, unmodified.
        pub prequalification_year: Box<str>,
    }
}
crate::source_text_value::publisher_text!(
    PmaApprovalOrderText(Box<str>),
    "All or part of the approval order statement in an FDA premarket approval record, unmodified."
);
