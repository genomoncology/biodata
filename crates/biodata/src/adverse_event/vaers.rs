//! CDC WONDER VAERS count tables, kept as the publisher's labelled cells.
//!
//! WONDER answers a request with one table of cells, each a set of XML attributes such as a
//! label, a value, a displayed total or a suppression flag. The records keep every attribute as
//! text and compute nothing: counts are reports, not people.
#[cfg(feature = "serde")]
use serde::Serialize;
use std::collections::BTreeMap;

/// One CDC WONDER cell or element: its XML attribute names mapped to their unchanged text.
pub type VaersCell = BTreeMap<Box<str>, Box<str>>;

crate::serde_object::object_record! {
    /// One whole table row: its label cell, its Events Reported cell and its Percent cell.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct VaersRow {
        /// Label cell naming the row's group, such as a symptom or an age band; no code is invented when absent.
        pub label: VaersCell,
        /// Events Reported cell; in the footer it counts occurrences, separate from the report total, and suppressed or displayed-total text stays unchanged.
        pub reports: VaersCell,
        /// Percent cell: percent of the table's report total as the publisher gives it; a footer may exceed one hundred.
        pub percent: VaersCell,
    }
}

crate::serde_object::object_record! {
    /// One message, footnote or caveat the publisher attached to the table.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct VaersNotice {
        /// Where the publisher placed the text, such as `message`, `footnotes` or `caveats`.
        pub kind: Box<str>,
        /// Original publisher text, including embedded markup.
        pub text: Box<str>,
    }
}

crate::serde_object::object_record! {
    /// The fixed geographic selection a table covers.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct VaersScope {
        /// Attributes of the geographic variable, including its publisher name and code.
        pub variable: VaersCell,
        /// Attributes of the selected geographic value, including its own catalog label.
        pub value: VaersCell,
    }
}

crate::serde_object::object_record! {
    /// One CDC WONDER VAERS summary table for one vaccine and one grouping, with its notices.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct VaersTable {
        /// Attributes of the selected vaccine, including its publisher code and label.
        pub vaccine: VaersCell,
        /// The fixed State / Territory selection the table covers.
        pub scope: VaersScope,
        /// Attributes of the variable the rows are grouped by.
        pub grouping: VaersCell,
        /// Attributes of the dataset, including the date its data are processed through.
        pub dataset: VaersCell,
        /// Definitions of the table's measures, including their publisher names and codes.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub measures: Box<[VaersCell]>,
        /// Attributes of the measures selected for this table, without any denominator.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub measure_metadata: Box<[VaersCell]>,
        /// Number of reports the table covers, as the publisher's message states it.
        pub report_total: Box<str>,
        /// Whole footer row as the publisher gives it, never a sum computed by a consumer.
        pub footer: VaersRow,
        /// Table rows in the publisher's order.
        #[cfg_attr(feature = "serde", serde(default))]
        pub rows: Box<[VaersRow]>,
        /// Messages, footnotes and caveats the publisher attached, in order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub notices: Box<[VaersNotice]>,
    }
}
