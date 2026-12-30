//! An assertion keeps every reference with its role, identifier system and original ID, and
//! every observation the publisher lists. Synthetic cases modelled on the shapes ClinVar and
//! CIViC publish; no identifier here names a real article.
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

fn same<T: DeserializeOwned + Serialize>(wire: &Value) -> Check {
    let value: T = serde_json::from_value(wire.clone())?;
    assert_eq!(&serde_json::to_value(value)?, wire, "reads back as written");
    Ok(())
}

fn pubmed(role: &str, id: &str) -> Value {
    json!({"role": role, "system": "pubmed", "id": id})
}

fn method(label: &str, system: &str, id: &str) -> Value {
    json!({"role": "method", "method": label, "system": system, "id": id})
}

/// Five classification PubMed IDs and one method PubMed ID.
fn five_supporting_and_one_method() -> Value {
    json!({
        "methods": ["Synthetic criteria 2020"],
        "references": [
            pubmed("classification_support", "11"),
            pubmed("classification_support", "12"),
            pubmed("classification_support", "13"),
            pubmed("classification_support", "14"),
            pubmed("classification_support", "15"),
            method("Synthetic criteria 2020", "pubmed", "19")
        ]
    })
}

/// A classification DOI and a method PubMed ID.
fn doi_support() -> Value {
    json!({
        "methods": ["Synthetic criteria 2020"],
        "references": [
            {"role": "classification_support", "system": "doi", "id": "10.0000/synthetic.1"},
            method("Synthetic criteria 2020", "pubmed", "19")
        ]
    })
}

/// Three observations with the same origin.
fn repeated_observations() -> Value {
    let observation = json!({"origin": {"label": "germline", "codings": [{"system": "clinvar_allele_origin", "code": "germline"}]}, "species": "human", "affected_status": "yes", "method": "clinical testing"});
    json!({"observations": [observation, observation, observation]})
}

/// Two unrelated methods, each with its own reference in a different system.
fn two_methods() -> Value {
    json!({
        "methods": ["Synthetic criteria A", "Synthetic criteria B"],
        "references": [
            method("Synthetic criteria A", "pubmed", "21"),
            method("Synthetic criteria B", "bookshelf", "NBK0000001"),
            {"role": "classification_support", "system": "other", "system_name": "Synthetic registry", "id": "SR-1"}
        ]
    })
}

#[test]
fn assertion_detail_keeps_every_reference_and_observation() -> Check {
    for wire in [
        five_supporting_and_one_method(),
        doi_support(),
        repeated_observations(),
        two_methods(),
    ] {
        same::<biodata::AssertionDetail>(&wire)?;
        let assertion = json!({
            "kind": "scv",
            "domain": "germline",
            "record": "SCV000000001",
            "statement_unmapped": true,
            "detail": wire
        });
        same::<biodata::VariantAssertion>(&assertion)?;
    }
    Ok(())
}

#[test]
fn citation_roles_round_trip_with_original_publisher_text() -> Check {
    let mut references = Vec::new();
    for (role, id) in [
        ("classification_support", "31"),
        ("method", "32"),
        ("cited", "33"),
    ] {
        references.push(pubmed(role, id));
        let mut annotated = pubmed(role, id);
        annotated["citation_type"] = json!(" Synthetic Publisher Type ");
        annotated["abbreviation"] = json!("Synthetic, 2020");
        references.push(annotated);
    }
    let wire = json!({"references": references});
    same::<biodata::AssertionDetail>(&wire)?;
    assert_eq!(pmids(&detail(wire)?), ["31", "31"]);
    Ok(())
}

#[test]
fn civic_statement_keeps_a_reference_outside_pubmed() -> Check {
    same::<biodata::CivicStatement>(&json!({
        "statement_unmapped": true,
        "record": {"namespace": "unknown", "id": "1"},
        "references": [
            {"role": "classification_support", "system": "other", "system_name": "ASCO", "id": "1000001"}
        ]
    }))
}

fn detail(wire: Value) -> Result<biodata::AssertionDetail, serde_json::Error> {
    serde_json::from_value(wire)
}

fn pmids(detail: &biodata::AssertionDetail) -> Vec<String> {
    detail
        .supporting_pmids()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn support_is_projected_from_classification_references_only() -> Check {
    let five = detail(five_supporting_and_one_method())?;
    assert_eq!(
        pmids(&five),
        ["11", "12", "13", "14", "15"],
        "five supporting IDs and no method ID"
    );
    let doi = detail(doi_support())?;
    assert!(
        pmids(&doi).is_empty(),
        "a method ID never stands in for a DOI"
    );
    let [support, method] = &*doi.references else {
        panic!("both references are kept")
    };
    assert_eq!(
        support.system,
        biodata::SourceReferenceSystem::Doi,
        "DOI kept"
    );
    assert_eq!(support.id.as_str(), "10.0000/synthetic.1", "original DOI");
    assert_eq!(
        method.role,
        biodata::SourceReferenceRole::Method,
        "method role kept"
    );
    let two = detail(two_methods())?;
    assert!(
        pmids(&two).is_empty(),
        "method references are never support"
    );
    let labels: Vec<_> = two
        .references
        .iter()
        .filter_map(|reference| reference.method.as_ref().map(|label| label.as_str()))
        .collect();
    assert_eq!(
        labels,
        ["Synthetic criteria A", "Synthetic criteria B"],
        "each method keeps its own reference"
    );
    Ok(())
}

#[test]
fn repeated_observations_stay_and_their_origin_summary_is_derived() -> Check {
    let repeated = detail(repeated_observations())?;
    assert_eq!(repeated.observations.len(), 3, "every observation is kept");
    let origins: Vec<_> = repeated
        .distinct_origins()
        .into_iter()
        .map(|origin| origin.label.as_str())
        .collect();
    assert_eq!(origins, ["germline"], "the unique summary is derived");
    Ok(())
}
