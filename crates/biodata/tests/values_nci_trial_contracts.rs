//! NCI trial, biomarker and organization records keep every published value on a round trip.
//! Every value here is synthetic.
#![cfg(feature = "serde")]
use biodata::{
    BiomarkerConcept, BiomarkerConceptDetail, NciTrialPhase, NciTrialStatus, TrialBiomarker,
    TrialCodedArm, TrialCodedOutcome, TrialCriterion, TrialDisease, TrialDiseaseRef,
    TrialInterventionConcept, TrialOrganization, TrialSiteSummary, TrialStructuredEligibility,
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

#[test]
fn trial_disease_keeps_its_concept_and_coding_markers() -> Check {
    same::<TrialDisease>(json!({
        "name": "Synthetic carcinoma",
        "ncit_id": "C0001",
        "inclusion": "TREE",
        "lead": false,
        "type": ["maintype", "subtype"],
        "parents": ["C0002"],
        "synonyms": ["Synthetic tumor"]
    }))?;
    same::<TrialDiseaseRef>(json!({"name": "Synthetic carcinoma", "ncit_id": "C0001"}))?;
    Ok(())
}

#[test]
fn trial_biomarker_keeps_its_published_use() -> Check {
    same::<TrialBiomarker>(json!({
        "ncit_id": "C0003",
        "eligibility_criterion": "inclusion",
        "inclusion": "TRIAL"
    }))?;
    Ok(())
}

#[test]
fn intervention_concept_keeps_its_category_and_hierarchy() -> Check {
    same::<TrialInterventionConcept>(json!({
        "name": "Synthetic agent",
        "description": "A synthetic agent given by mouth.",
        "ncit_id": "C0004",
        "type": "Drug",
        "category": "agent",
        "inclusion": "TRIAL",
        "parents": ["C0005"],
        "synonyms": ["SYN-1"]
    }))?;
    Ok(())
}

#[test]
fn criterion_keeps_its_wording_marker_and_order() -> Check {
    same::<TrialCriterion>(json!({
        "description": "  Age 18 or older.\n",
        "inclusion": true,
        "display_order": 2
    }))?;
    Ok(())
}

#[test]
fn structured_eligibility_shares_the_trial_fields_and_keeps_sentinel_ages() -> Check {
    same::<TrialStructuredEligibility>(json!({
        "minimum_age": {"state": "source", "raw": "18 Years"},
        "maximum_age": {"state": "source", "raw": "999 Years"},
        "sex": "ALL",
        "healthy_volunteers": false,
        "minimum_age_number": {"value": 18.0, "unit": "Years"},
        "maximum_age_number": {"value": 999.0, "unit": "Years"},
        "minimum_age_in_years": {"value": 18.0, "unit": "Years"},
        "maximum_age_in_years": {"value": 999.0, "unit": "Years"}
    }))?;
    same::<TrialStructuredEligibility>(json!({
        "healthy_volunteers": true,
        "unlisted_sex": "INTERSEX"
    }))?;
    Ok(())
}

#[test]
fn coded_outcome_keeps_the_registry_code_beside_the_shared_kind() -> Check {
    same::<TrialCodedOutcome>(json!({
        "kind": "other",
        "kind_code": "OTHER_PRE_SPECIFIED",
        "measure": "Synthetic response rate",
        "description": "Share of synthetic participants with a response.",
        "time_frame": "Up to 2 years"
    }))?;
    Ok(())
}

#[test]
fn coded_outcome_holds_a_new_or_missing_registry_code() -> Check {
    same::<TrialCodedOutcome>(json!({
        "kind_code": "EXPLORATORY",
        "measure": "Synthetic exploratory marker"
    }))?;
    same::<TrialCodedOutcome>(json!({"measure": "Synthetic outcome without a code"}))?;
    Ok(())
}

#[test]
fn coded_arm_keeps_a_listed_kind_or_the_unlisted_registry_type() -> Check {
    same::<TrialCodedArm>(json!({
        "label": "Arm I",
        "kind": "EXPERIMENTAL",
        "description": "Synthetic participants receive *study drug* daily."
    }))?;
    same::<TrialCodedArm>(json!({
        "label": "Arm II",
        "unlisted_kind": "EXPANDED_ACCESS"
    }))?;
    Ok(())
}

#[test]
fn site_summary_keeps_its_name_place_and_status() -> Check {
    same::<TrialSiteSummary>(json!({
        "name": "Synthetic Cancer Center",
        "city": "Springfield",
        "state_or_province": "ZZ",
        "recruitment_status": "ACTIVE"
    }))?;
    Ok(())
}

#[test]
fn organization_keeps_its_address_contacts_and_checked_coordinates() -> Check {
    let mut value = json!({
        "name": "Synthetic Cancer Center",
        "count": 7,
        "city": "Springfield",
        "state_or_province": "ZZ",
        "country": "Synthetic Republic",
        "address_line_1": "1 Example Street",
        "address_line_2": "Suite 2",
        "postal_code": "00000",
        "family": "Synthetic Network",
        "email": "site@example.org",
        "fax": "555-0100",
        "contact_name": "Site Public Contact",
        "contact_phone": "555-0101",
        "contact_email": "contact@example.org",
        "coordinates": {"latitude": 42.5, "longitude": -71.25},
        "va": false
    });
    same::<TrialOrganization>(value.clone())?;
    value["coordinates"] = json!({"latitude": 91.0, "longitude": 0.0});
    assert!(
        serde_json::from_value::<TrialOrganization>(value).is_err(),
        "a latitude past 90 degrees is refused"
    );
    Ok(())
}

#[test]
fn biomarker_concept_keeps_its_codes_hierarchy_and_uses() -> Check {
    let header = json!({
        "codes": ["C0006", "C0007"],
        "name": "Synthetic marker",
        "type": ["reference_gene"],
        "count": 12
    });
    same::<BiomarkerConcept>(header.clone())?;
    same::<BiomarkerConceptDetail>(json!({
        "header": header,
        "synonyms": ["SYNM"],
        "parent_ids": ["C0008"],
        "ancestor_ids": ["C0008", "C0009"],
        "eligibility_criterion": ["inclusion", "exclusion"]
    }))?;
    Ok(())
}

#[test]
fn nci_vocabularies_are_closed_publisher_spellings() -> Check {
    same::<NciTrialPhase>(json!("I_II"))?;
    same::<NciTrialStatus>(json!("Temporarily Closed to Accrual"))?;
    assert!(
        "PHASE2".parse::<NciTrialPhase>().is_err(),
        "a ClinicalTrials.gov phase is not an NCI phase"
    );
    assert!(
        "RECRUITING".parse::<NciTrialStatus>().is_err(),
        "a ClinicalTrials.gov status is not an NCI status"
    );
    Ok(())
}
