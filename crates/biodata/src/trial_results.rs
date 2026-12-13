//! Posted trial results as the registry publishes them: outcome measures, participant flow,
//! baseline characteristics and adverse events. Labels and numbers keep the registry's own
//! strings; nothing is summed, recomputed or regrouped. Field names follow ClinicalTrials.gov's
//! results section.
use crate::TrialDateKind;
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// Registered enrollment with the registry's own actual or estimated qualifier; never a
    /// derived number.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialEnrollment {
        /// Participants enrolled, or expected to enroll when estimated, as registered.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: u64,
        /// The registry's actual or estimated qualifier, the same pair it uses for dates.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<TrialDateKind>,
        /// Registry qualifier that is neither actual nor estimated, kept as published while kind
        /// stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_kind: Option<Box<str>>,
    }
}

crate::serde_object::object_enum! {
    TrialResultFields, "record", "data", "kebab-case";
    /// One whole record of a trial's posted results: outcomes first, then participant flow,
    /// baseline, and adverse-event scope, groups, serious and other terms.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(
        feature = "serde",
        serde(tag = "record", content = "data", rename_all = "kebab-case")
    )]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub enum TrialResultRecord {
        /// Posted outcome measure, including group denominators, values and analyses.
        Outcome(TrialPostedOutcome),
        /// Recruitment and pre-assignment notes for the participant flow.
        ParticipantFlow(TrialParticipantFlow),
        /// One participant-flow arm, named by the group IDs in the flow periods.
        FlowGroup(TrialResultGroup),
        /// One flow period: started, completed and not completed by arm, with reasons.
        FlowPeriod(TrialFlowPeriod),
        /// Baseline analysis population and its participant counts by group.
        Baseline(TrialBaseline),
        /// One baseline group, named by the group IDs in the baseline measures.
        BaselineGroup(TrialResultGroup),
        /// One baseline characteristic with its values by group.
        BaselineMeasure(TrialBaselineMeasure),
        /// Adverse-event collection scope.
        AdverseEvents(TrialAdverseEvents),
        /// One adverse-event group with its reported counts.
        AdverseEventGroup(TrialEventGroup),
        /// One serious adverse-event term with its group statistics.
        SeriousEvent(TrialEvent),
        /// One other (not serious) adverse-event term with its group statistics.
        OtherEvent(TrialEvent),
    }
}

crate::serde_object::object_record! {
    /// One posted outcome measure with its groups, denominators, values and analyses.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialPostedOutcome {
        /// Registry collection of the measure, such as PRIMARY or SECONDARY.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type", default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<Box<str>>,
        /// Title of the outcome measure.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Box<str>>,
        /// Registry description of what the measure is and how it was assessed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Who was analyzed for this measure, in the registry's words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub population_description: Option<Box<str>>,
        /// Whether data for the measure were posted or not posted.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reporting_status: Option<Box<str>>,
        /// Kind of value reported, such as a count, a mean or a median.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub param_type: Option<Box<str>>,
        /// Kind of spread reported with the values, such as a standard deviation or a confidence
        /// interval.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dispersion_type: Option<Box<str>>,
        /// Unit of the reported values.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unit_of_measure: Option<Box<str>>,
        /// When the measure was assessed, in the registry's words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub time_frame: Option<Box<str>>,
        /// Units analyzed when they are not participants, such as eyes or lesions.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub type_units: Option<Box<str>>,
        /// Unit of the denominators, such as participants.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub denom_units: Option<Box<str>>,
        /// Whether the registry asks for percentages to be shown beside counts.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub calculate_pct: Option<bool>,
        /// Groups compared in this measure.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub groups: Box<[TrialResultGroup]>,
        /// Number analyzed in each group, by unit.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub denoms: Box<[TrialResultDenominator]>,
        /// Rows of reported values, each with its own categories.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub classes: Box<[TrialResultClass]>,
        /// Statistical analyses posted for this measure.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub analyses: Box<[TrialResultAnalysis]>,
    }
}

crate::serde_object::object_record! {
    /// One arm or comparison group of the posted results, named by its group ID.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialResultGroup {
        /// Registry group ID, such as OG000, that values and counts refer to.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub id: Option<Box<str>>,
        /// Title of the group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Box<str>>,
        /// Registry description of the group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// Number analyzed in each group for one unit, as reported.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialResultDenominator {
        /// Unit that was counted, such as participants.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub units: Option<Box<str>>,
        /// Count for each group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub counts: Box<[TrialResultCount]>,
    }
}

crate::serde_object::object_record! {
    /// One group's reported count, kept as the registry's string.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialResultCount {
        /// Registry group ID the count belongs to.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub group_id: Option<Box<str>>,
        /// Reported count, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub value: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// One row of reported values, such as a subgroup or a time point; never regrouped.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialResultClass {
        /// Title of the row, absent when the measure has a single row.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Box<str>>,
        /// Number analyzed in each group for this row, when it differs from the measure's.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub denoms: Box<[TrialResultDenominator]>,
        /// Categories of the row, each holding its values by group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub categories: Box<[TrialResultCategory]>,
    }
}

crate::serde_object::object_record! {
    /// One category of a row, such as a response level, with its values by group.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialResultCategory {
        /// Title of the category, absent when the row has a single category.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Box<str>>,
        /// Values reported for each group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub measurements: Box<[TrialResultMeasurement]>,
    }
}

crate::serde_object::object_record! {
    /// One group's reported value with its spread or limits; the strings are never recomputed.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialResultMeasurement {
        /// Registry group ID the value belongs to.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub group_id: Option<Box<str>>,
        /// Reported value, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub value: Option<Box<str>>,
        /// Reported spread, such as a standard deviation, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub spread: Option<Box<str>>,
        /// Reported lower limit of a range or interval, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub lower_limit: Option<Box<str>>,
        /// Reported upper limit of a range or interval, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub upper_limit: Option<Box<str>>,
        /// Registry note on the value, such as why it was not estimable.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub comment: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// One posted statistical analysis and the groups it compares, as reported.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialResultAnalysis {
        /// Registry group IDs the analysis compares.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub group_ids: Box<[Box<str>]>,
        /// Registry description of the comparison groups.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub group_description: Option<Box<str>>,
        /// Kind of hypothesis, such as superiority or non-inferiority.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub non_inferiority_type: Option<Box<str>>,
        /// Registry note on the non-inferiority or equivalence margin.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub non_inferiority_comment: Option<Box<str>>,
        /// Reported p-value, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub p_value: Option<Box<str>>,
        /// Registry note on the p-value, such as an adjustment.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub p_value_comment: Option<Box<str>>,
        /// Statistical test or method, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub statistical_method: Option<Box<str>>,
        /// Registry note on the statistical method.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub statistical_comment: Option<Box<str>>,
        /// Kind of estimate, such as a hazard ratio or an odds ratio.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub param_type: Option<Box<str>>,
        /// Reported estimate, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub param_value: Option<Box<str>>,
        /// Kind of spread reported with the estimate.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dispersion_type: Option<Box<str>>,
        /// Reported spread of the estimate, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dispersion_value: Option<Box<str>>,
        /// Confidence level of the interval, in percent, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ci_pct_value: Option<Box<str>>,
        /// Whether the interval is one-sided or two-sided.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ci_num_sides: Option<Box<str>>,
        /// Reported lower limit of the confidence interval, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ci_lower_limit: Option<Box<str>>,
        /// Reported upper limit of the confidence interval, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ci_upper_limit: Option<Box<str>>,
        /// Registry note on the lower limit, such as why it was not estimable.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ci_lower_limit_comment: Option<Box<str>>,
        /// Registry note on the upper limit, such as why it was not estimable.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ci_upper_limit_comment: Option<Box<str>>,
        /// Registry note on the estimate.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub estimate_comment: Option<Box<str>>,
        /// Registry description of an analysis that fits none of the structured fields.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub other_analysis_description: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// How the trial collected adverse events, stated once for all event records.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialAdverseEvents {
        /// Frequency in percent above which other adverse events were reported, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub frequency_threshold: Option<Box<str>>,
        /// Period over which adverse events were collected, in the registry's words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub time_frame: Option<Box<str>>,
        /// Registry description of how adverse events were defined or collected.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// One adverse-event group with the counts the registry reports for it; no rates are
    /// derived.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialEventGroup {
        /// Registry group ID, such as EG000, that event statistics refer to.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub id: Option<Box<str>>,
        /// Title of the group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Box<str>>,
        /// Registry description of the group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Participants in the group who died, as reported.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub deaths_num_affected: Option<u64>,
        /// Participants in the group at risk of death, as reported.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub deaths_num_at_risk: Option<u64>,
        /// Participants in the group with a serious adverse event, as reported.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub serious_num_affected: Option<u64>,
        /// Participants in the group at risk of a serious adverse event, as reported.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub serious_num_at_risk: Option<u64>,
        /// Participants in the group with another adverse event, as reported.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub other_num_affected: Option<u64>,
        /// Participants in the group at risk of another adverse event, as reported.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub other_num_at_risk: Option<u64>,
    }
}

crate::serde_object::object_record! {
    /// One adverse-event term with its statistics by group.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialEvent {
        /// Adverse-event term, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub term: Option<Box<str>>,
        /// Organ system the registry files the term under.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub organ_system: Option<Box<str>>,
        /// Vocabulary the term comes from, such as a MedDRA version.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub source_vocabulary: Option<Box<str>>,
        /// Whether the events were collected systematically or not.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub assessment_type: Option<Box<str>>,
        /// Registry note on the term.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub notes: Option<Box<str>>,
        /// Statistics for each group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub stats: Box<[TrialEventStats]>,
    }
}

crate::serde_object::object_record! {
    /// One group's counts for an adverse-event term, as reported.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialEventStats {
        /// Registry group ID the counts belong to.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub group_id: Option<Box<str>>,
        /// Number of events in the group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub num_events: Option<u64>,
        /// Participants in the group with the event.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub num_affected: Option<u64>,
        /// Participants in the group at risk of the event.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub num_at_risk: Option<u64>,
    }
}

crate::serde_object::object_record! {
    /// Participant-flow notes; the flow's groups and periods are records of their own.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialParticipantFlow {
        /// What happened between enrollment and assignment to a group, in the registry's words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub pre_assignment_details: Option<Box<str>>,
        /// Where and when participants were recruited, in the registry's words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub recruitment_details: Option<Box<str>>,
        /// Units counted when they are not participants, such as eyes or lesions.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub type_units_analyzed: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// One participant-flow period; counts are never summed or subtracted.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialFlowPeriod {
        /// Title of the period, such as Overall Study.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Box<str>>,
        /// Milestones of the period, such as started and completed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub milestones: Box<[TrialFlowMilestone]>,
        /// Reasons participants did not complete the period.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub drop_withdraws: Box<[TrialFlowDrop]>,
    }
}

crate::serde_object::object_record! {
    /// One milestone of a flow period, such as STARTED, COMPLETED or NOT COMPLETED.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialFlowMilestone {
        /// Milestone name, as written.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type", default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<Box<str>>,
        /// Registry note on the milestone.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub comment: Option<Box<str>>,
        /// Participants reaching the milestone in each group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub achievements: Box<[TrialFlowAchievement]>,
    }
}

crate::serde_object::object_record! {
    /// Participants reaching a milestone in one flow group, as reported.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialFlowAchievement {
        /// Registry group ID the count belongs to.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub group_id: Option<Box<str>>,
        /// Registry note on the count.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub comment: Option<Box<str>>,
        /// Participants reaching the milestone, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub num_subjects: Option<Box<str>>,
        /// Units reaching the milestone when units are not participants, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub num_units: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// One reason participants did not complete a flow period.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialFlowDrop {
        /// Reason, such as Withdrawal by Subject, as written.
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type", default, skip_serializing_if = "Option::is_none")
        )]
        pub kind: Option<Box<str>>,
        /// Registry note on the reason.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub comment: Option<Box<str>>,
        /// Participants leaving for this reason in each group.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub reasons: Box<[TrialFlowReason]>,
    }
}

crate::serde_object::object_record! {
    /// Participants leaving for one reason in one flow group, as reported.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialFlowReason {
        /// Registry group ID the count belongs to.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub group_id: Option<Box<str>>,
        /// Registry note on the count.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub comment: Option<Box<str>>,
        /// Participants leaving for the reason, as written.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub num_subjects: Option<Box<str>>,
    }
}

crate::serde_object::object_record! {
    /// Baseline analysis population; its groups and measures are records of their own.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialBaseline {
        /// Who was analyzed at baseline, in the registry's words.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub population_description: Option<Box<str>>,
        /// Units analyzed when they are not participants, such as eyes or lesions.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub type_units_analyzed: Option<Box<str>>,
        /// Number analyzed at baseline in each group, by unit.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub denoms: Box<[TrialResultDenominator]>,
    }
}

crate::serde_object::object_record! {
    /// One baseline characteristic, such as age or sex, with its values by group; values are
    /// never recomputed.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct TrialBaselineMeasure {
        /// Title of the characteristic.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub title: Option<Box<str>>,
        /// Registry description of the characteristic.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub description: Option<Box<str>>,
        /// Who was analyzed for this characteristic, when it differs from the baseline
        /// population.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub population_description: Option<Box<str>>,
        /// Kind of value reported, such as a count, a mean or a median.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub param_type: Option<Box<str>>,
        /// Kind of spread reported with the values, such as a standard deviation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dispersion_type: Option<Box<str>>,
        /// Unit of the reported values.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unit_of_measure: Option<Box<str>>,
        /// Whether the registry asks for percentages to be shown beside counts.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub calculate_pct: Option<bool>,
        /// Unit the registry selected for this characteristic's denominators.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub denom_units_selected: Option<Box<str>>,
        /// Number analyzed in each group for this characteristic, by unit.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub denoms: Box<[TrialResultDenominator]>,
        /// Rows of reported values, each with its own categories.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub classes: Box<[TrialResultClass]>,
    }
}
