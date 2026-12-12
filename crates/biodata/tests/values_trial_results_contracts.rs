//! Posted trial results, participant flow and baseline records keep every published string on a
//! round trip, under the registry's own field names. Every value here is synthetic.
#![cfg(feature = "serde")]
use biodata::{
    TrialAdverseEvents, TrialBaseline, TrialBaselineMeasure, TrialEnrollment, TrialEvent,
    TrialEventGroup, TrialEventStats, TrialFlowAchievement, TrialFlowDrop, TrialFlowMilestone,
    TrialFlowPeriod, TrialFlowReason, TrialParticipantFlow, TrialPostedOutcome,
    TrialResultAnalysis, TrialResultCategory, TrialResultClass, TrialResultCount,
    TrialResultDenominator, TrialResultGroup, TrialResultMeasurement, TrialResultRecord,
};
use serde_json::{Value, json};

type Check = Result<(), serde_json::Error>;

fn same<T: serde::Serialize + serde::de::DeserializeOwned>(value: Value) -> Check {
    let record: T = serde_json::from_value(value.clone())?;
    assert_eq!(
        serde_json::to_value(record)?,
        value,
        "{} changed on a round trip",
        std::any::type_name::<T>()
    );
    Ok(())
}

fn count() -> Value {
    json!({"groupId": "OG000", "value": "12"})
}

fn denominator() -> Value {
    json!({"units": "Participants", "counts": [count()]})
}

fn measurement() -> Value {
    json!({
        "groupId": "OG000",
        "value": "4.5",
        "spread": "1.2",
        "lowerLimit": "NA",
        "upperLimit": "9.0",
        "comment": "Upper limit not estimable in this synthetic group."
    })
}

fn category() -> Value {
    json!({"title": "Partial response", "measurements": [measurement()]})
}

fn class() -> Value {
    json!({"title": "Week 12", "denoms": [denominator()], "categories": [category()]})
}

fn analysis() -> Value {
    json!({
        "groupIds": ["OG000", "OG001"],
        "groupDescription": "Synthetic comparison of two arms.",
        "nonInferiorityType": "SUPERIORITY",
        "nonInferiorityComment": "No margin.",
        "pValue": "<0.001",
        "pValueComment": "Two-sided.",
        "statisticalMethod": "Log Rank",
        "statisticalComment": "Stratified.",
        "paramType": "Hazard Ratio (HR)",
        "paramValue": "0.61",
        "dispersionType": "STANDARD_ERROR_OF_MEAN",
        "dispersionValue": "0.1",
        "ciPctValue": "95",
        "ciNumSides": "TWO_SIDED",
        "ciLowerLimit": "0.45",
        "ciUpperLimit": "0.82",
        "ciLowerLimitComment": "Synthetic note.",
        "ciUpperLimitComment": "Synthetic note.",
        "estimateComment": "Synthetic estimate note.",
        "otherAnalysisDescription": "Synthetic description."
    })
}

fn group(id: &str) -> Value {
    json!({"id": id, "title": "Synthetic arm A", "description": "Drug A by mouth."})
}

fn outcome() -> Value {
    json!({
        "type": "PRIMARY",
        "title": "Synthetic response rate",
        "description": "Share of participants with a response.",
        "populationDescription": "All treated participants.",
        "reportingStatus": "POSTED",
        "paramType": "COUNT_OF_PARTICIPANTS",
        "dispersionType": "95% Confidence Interval",
        "unitOfMeasure": "Participants",
        "timeFrame": "Up to 2 years",
        "typeUnits": "eyes",
        "denomUnits": "Participants",
        "calculatePct": true,
        "groups": [group("OG000")],
        "denoms": [denominator()],
        "classes": [class()],
        "analyses": [analysis()]
    })
}

fn event() -> Value {
    json!({
        "term": "Synthetic rash",
        "organSystem": "Skin and subcutaneous tissue disorders",
        "sourceVocabulary": "MedDRA 99.0",
        "assessmentType": "SYSTEMATIC_ASSESSMENT",
        "notes": "Synthetic note.",
        "stats": [{"groupId": "EG000", "numEvents": 3, "numAffected": 2, "numAtRisk": 40}]
    })
}

fn milestone() -> Value {
    json!({
        "type": "STARTED",
        "comment": "Synthetic milestone note.",
        "achievements": [{
            "groupId": "FG000",
            "comment": "Synthetic count note.",
            "numSubjects": "40",
            "numUnits": "80"
        }]
    })
}

fn drop_reason() -> Value {
    json!({
        "type": "Withdrawal by Subject",
        "comment": "Synthetic reason note.",
        "reasons": [{"groupId": "FG000", "comment": "Synthetic note.", "numSubjects": "3"}]
    })
}

#[test]
fn enrollment_keeps_its_count_and_an_unlisted_qualifier() -> Check {
    same::<TrialEnrollment>(json!({"count": 387, "kind": "ACTUAL"}))?;
    same::<TrialEnrollment>(json!({"count": 12, "unlisted_kind": "ANTICIPATED"}))
}

#[test]
fn outcome_parts_keep_their_strings() -> Check {
    same::<TrialResultCount>(count())?;
    same::<TrialResultDenominator>(denominator())?;
    same::<TrialResultMeasurement>(measurement())?;
    same::<TrialResultCategory>(category())?;
    same::<TrialResultClass>(class())?;
    same::<TrialResultAnalysis>(analysis())?;
    same::<TrialResultGroup>(group("OG000"))
}

#[test]
fn posted_outcome_keeps_the_whole_measure() -> Check {
    same::<TrialPostedOutcome>(outcome())
}

#[test]
fn adverse_event_records_keep_their_counts() -> Check {
    same::<TrialAdverseEvents>(json!({
        "frequencyThreshold": "5",
        "timeFrame": "Up to 30 days after the last dose",
        "description": "Synthetic collection note."
    }))?;
    same::<TrialEventGroup>(json!({
        "id": "EG000",
        "title": "Synthetic arm A",
        "description": "Drug A by mouth.",
        "deathsNumAffected": 1,
        "deathsNumAtRisk": 40,
        "seriousNumAffected": 4,
        "seriousNumAtRisk": 40,
        "otherNumAffected": 20,
        "otherNumAtRisk": 40
    }))?;
    same::<TrialEventStats>(json!({"groupId": "EG000", "numEvents": 3}))?;
    same::<TrialEvent>(event())
}

#[test]
fn participant_flow_records_keep_their_counts_as_written() -> Check {
    same::<TrialParticipantFlow>(json!({
        "preAssignmentDetails": "Synthetic run-in.",
        "recruitmentDetails": "Synthetic sites, 2020 to 2021.",
        "typeUnitsAnalyzed": "eyes"
    }))?;
    same::<TrialFlowAchievement>(milestone()["achievements"][0].clone())?;
    same::<TrialFlowMilestone>(milestone())?;
    same::<TrialFlowReason>(drop_reason()["reasons"][0].clone())?;
    same::<TrialFlowDrop>(drop_reason())?;
    same::<TrialFlowPeriod>(json!({
        "title": "Overall Study",
        "milestones": [milestone()],
        "dropWithdraws": [drop_reason()]
    }))
}

#[test]
fn baseline_records_keep_their_values() -> Check {
    same::<TrialBaseline>(json!({
        "populationDescription": "All randomized participants.",
        "typeUnitsAnalyzed": "eyes",
        "denoms": [denominator()]
    }))?;
    same::<TrialBaselineMeasure>(json!({
        "title": "Age, Continuous",
        "description": "Synthetic age.",
        "populationDescription": "All randomized participants.",
        "paramType": "MEAN",
        "dispersionType": "STANDARD_DEVIATION",
        "unitOfMeasure": "years",
        "calculatePct": false,
        "denomUnitsSelected": "Participants",
        "denoms": [denominator()],
        "classes": [class()]
    }))
}

#[test]
fn result_record_names_each_kind_of_record() -> Check {
    for (record, data) in [
        ("outcome", outcome()),
        (
            "participant-flow",
            json!({"recruitmentDetails": "Synthetic."}),
        ),
        ("flow-group", group("FG000")),
        (
            "flow-period",
            json!({"title": "Overall Study", "milestones": [milestone()]}),
        ),
        ("baseline", json!({"populationDescription": "Synthetic."})),
        ("baseline-group", group("BG000")),
        ("baseline-measure", json!({"title": "Sex: Female, Male"})),
        ("adverse-events", json!({"frequencyThreshold": "5"})),
        (
            "adverse-event-group",
            json!({"id": "EG000", "seriousNumAffected": 1}),
        ),
        ("serious-event", event()),
        ("other-event", event()),
    ] {
        same::<TrialResultRecord>(json!({"record": record, "data": data}))?;
    }
    Ok(())
}
