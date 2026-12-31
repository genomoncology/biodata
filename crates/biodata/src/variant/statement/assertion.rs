//! ClinVar and ClinGen assertion rows kept at their native record and domain boundaries.
use super::{AssertionCondition, AssertionDetail, Attribution, Statement, Term};
use crate::{ClassificationType, PublisherDate, Text, VcvId};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// One native record and classification domain pair, never a vote or merged classification.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct VariantAssertion {
        /// Scope of the publisher record that holds the assertion: aggregate, submission or expert-panel document.
        pub kind: AssertionKind,
        /// ClinVar classification type the assertion sits under; an expert-panel document is germline. A type ClinVar adds later keeps its element name.
        pub domain: ClassificationType,
        /// Accession of the publisher record, in the same place on mapped and unmapped rows.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub record: Option<Text>,
        /// Submitter or expert panel named by the publisher, in the same place on mapped and unmapped rows.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submitter: Option<Text>,
        /// Whether the publisher withdrew or retracted this assertion; absent means not stated, never false. This is the only place for a withdrawal, never Statement.status. false means that the publisher says it isn't withdrawn; a newer assessment may still have replaced it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub retracted: Option<bool>,
        /// True when the publisher's conclusion has no shared statement form.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        pub statement_unmapped: bool,
        /// The conclusion in the shared statement form, when that form can carry it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub statement: Option<Statement>,
        /// The conclusion and provenance kept without a statement, when the statement form cannot carry its category.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unmapped: Option<UnmappedAssertion>,
        /// Publisher detail the statement cannot hold. Compact aggregate rows keep their conditions here.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub detail: Option<AssertionDetail>,
    }
}

impl VariantAssertion {
    /// Record provenance from the statement or the unmapped conclusion, whichever is present.
    pub fn attribution(&self) -> Option<&Attribution> {
        self.statement
            .as_ref()
            .map(|statement| &statement.attribution)
            .or_else(|| self.unmapped.as_ref().map(|unmapped| &unmapped.attribution))
    }
}

crate::serde_object::object_record! {
    /// A publisher conclusion and its provenance kept without a shared statement.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct UnmappedAssertion {
        /// Classification wording exactly as the publisher wrote it, when present and valid.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub classification: Option<Text>,
        /// Provenance of the publisher record that holds the conclusion.
        pub attribution: Attribution,
        /// Review status wording exactly as the publisher wrote it, with its `clinvar_review_status` code when known.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub review_status: Option<Term>,
        /// Conditions the publisher names, including those given by identifier without a label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub conditions: Box<[AssertionCondition]>,
    }
}

crate::serde_object::object_record! {
    /// A ClinVar variation record with no direct submissions, and the VCV records that include it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinvarIncluded {
        /// VCV accession of the record that appears only inside other variations.
        pub record: VcvId,
        /// Version ClinVar gives for that accession.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// VCV accessions of the variations that include the record, in ClinVar's order.
        pub included_in: Box<[VcvId]>,
    }
}

crate::serde_object::object_record! {
    /// One classification from a ClinVar variation summary.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinvarSummaryClassification {
        /// ClinVar classification type this summary sits under, including unclassified when no classification was supplied. A type ClinVar adds later keeps its element name.
        pub domain: ClassificationType,
        /// Conclusion in ClinVar's own words.
        pub classification: Text,
        /// Review status wording that accompanies this conclusion, with its `clinvar_review_status` code when known.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub review_status: Option<Term>,
        /// Date ClinVar gives for the last evaluation of this conclusion.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub evaluated: Option<PublisherDate>,
    }
}

crate::serde_object::object_record! {
    /// ClinVar's title and summary classifications for a variation record.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ClinvarVariationTitle {
        /// The variation's name as ClinVar gives it, including range records that have no small-variant HGVS; absent when ClinVar gives none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// Conclusions reported separately for each classification domain.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub classifications: Box<[ClinvarSummaryClassification]>,
    }
}

crate::wire_enum! {
    /// Scope of the publisher record an assertion row comes from. The row's place in the record decides it, not a publisher spelling.
    AssertionKind {
        /// ClinVar variation (VCV) aggregate.
        Vcv => "vcv",
        /// ClinVar variation and condition (RCV) aggregate.
        Rcv => "rcv",
        /// ClinVar submitted classification (SCV).
        Scv => "scv",
        /// ClinGen Evidence Repository expert-panel document.
        Erepo => "erepo",
    }
}

#[cfg(feature = "serde")]
fn is_false(value: &bool) -> bool {
    !value
}
