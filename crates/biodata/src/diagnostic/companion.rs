//! Rows of FDA's companion diagnostic tables, each cell's text stated once under one name in both tables.
use crate::{DiagnosticCellLink, PublisherDate};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// The row date and the cells both FDA companion diagnostic tables carry, under one name.
    #[derive(Clone, Debug, PartialEq, Default)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CompanionRowText {
        /// Newest date in the row's device cell, YYYY-MM-DD; absent when a date there is malformed or missing.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub row_date: Option<PublisherDate>,
        /// FDA's diagnostic name and manufacturer cell text, as one line: line breaks and runs of spaces read as one space, so both tables name a test alike.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub diagnostic: Option<Box<str>>,
        /// FDA's indication and sample type cell text, as one line.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub indication: Option<Box<str>>,
        /// FDA's device cell text: the device number and date (a PMA, 510(k) or De Novo number), not the test's name.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub device: Option<Box<str>>,
        /// FDA's drug cell text; in the group table, the drug group cell.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub drug: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// The two biomarker cells only FDA's individual companion diagnostic table carries.
    #[derive(Clone, Debug, PartialEq, Default)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CompanionBiomarkerText {
        /// FDA's "Biomarker(s)" cell text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub biomarker: Option<Box<str>>,
        /// FDA's "Biomarker(s) (Details)" cell text.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub biomarker_details: Option<Box<str>>,
    }
}
crate::serde_object::object_record! {
    /// The links inside each cell of an FDA companion diagnostic row, under the name of the cell that holds them; a cell without links is empty.
    #[derive(Clone, Debug, PartialEq, Default)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct CompanionRowLinks {
        /// Links in the diagnostic cell, in FDA's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub diagnostic: Box<[DiagnosticCellLink]>,
        /// Links in the indication cell, in FDA's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub indication: Box<[DiagnosticCellLink]>,
        /// Links in the device cell, in FDA's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub device: Box<[DiagnosticCellLink]>,
        /// Links in the drug cell, in FDA's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub drug: Box<[DiagnosticCellLink]>,
        /// Links in the individual table's biomarker cell, in FDA's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub biomarker: Box<[DiagnosticCellLink]>,
        /// Links in the individual table's biomarker details cell, in FDA's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub biomarker_details: Box<[DiagnosticCellLink]>,
    }
}
impl CompanionRowLinks {
    /// Whether no cell of the row holds a link.
    pub fn is_empty(&self) -> bool {
        [
            &self.diagnostic,
            &self.indication,
            &self.device,
            &self.drug,
            &self.biomarker,
            &self.biomarker_details,
        ]
        .iter()
        .all(|links| links.is_empty())
    }
}
