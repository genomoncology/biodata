//! STRING, ChEMBL, Cellosaurus, cBioPortal and NIH RePORTER records keep every field through JSON
//! and match their published schema. Every value is synthetic.
#![cfg(feature = "schema")]

use serde_json::json;

/// The value reads, writes back unchanged and satisfies the type's own schema.
macro_rules! round_trip {
    ($ty:ty, $value:expr) => {{
        let value = $value;
        let schema = jsonschema::validator_for(&schemars::schema_for!($ty).to_value()).unwrap();
        assert!(schema.is_valid(&value), "schema refuses {value:#}");
        let parsed: $ty = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(parsed).unwrap(),
            value,
            "{value:#} changed"
        );
    }};
}

#[test]
fn a_string_interaction_keeps_its_score_and_nonzero_channels() {
    round_trip!(
        biodata::ProteinInteraction,
        json!({
            "name": "SYN1", "string_id": "9606.ENSP00000000001", "score": 0.912,
            "evidence": {"experiments": 0.5, "textmining": 0.7}
        })
    );
    assert!(
        serde_json::from_value::<biodata::ProteinInteraction>(json!({
            "name": "SYN1", "string_id": "9606.ENSP00000000001", "evidence": {}
        }))
        .is_err(),
        "an interaction needs its combined score"
    );
}

#[test]
fn interaction_evidence_omits_zero_channels() {
    round_trip!(
        biodata::InteractionEvidence,
        json!({
            "experiments": 0.1, "databases": 0.2, "textmining": 0.3, "coexpression": 0.4,
            "neighborhood": 0.5, "fusion": 0.6, "cooccurrence": 0.7
        })
    );
    round_trip!(biodata::InteractionEvidence, json!({}));
}

#[test]
fn a_chembl_target_keeps_chembls_own_totals() {
    round_trip!(
        biodata::ProteinChemblTarget,
        json!({
            "id": "CHEMBL1", "name": "Synthetic kinase", "organism": "Homo sapiens",
            "assay_count": 12, "activity_count": 345
        })
    );
}

#[test]
fn a_chembl_cell_record_keeps_both_identities_and_ontology_links() {
    round_trip!(
        biodata::CellLineChemblRecord,
        json!({
            "id": "CHEMBL2", "cell_id": {"namespace": "ChEMBL", "id": 7},
            "cellosaurus_id": "CVCL_0001", "name": "SYN-1", "description": "Synthetic line",
            "organism": "Homo sapiens", "taxon": 9606, "tissue": "Synthetic tissue",
            "clo": "CLO_0000001", "efo": "EFO_0000001"
        })
    );
}

#[test]
fn a_source_release_keeps_version_and_date() {
    round_trip!(
        biodata::SourceRelease,
        json!({"version": "50.0", "updated": "2024-10-01"})
    );
}

#[test]
fn a_study_sample_states_a_missing_type_as_null() {
    round_trip!(
        biodata::StudySample,
        json!({"sample_id": "S-1", "sample_type": null})
    );
    round_trip!(
        biodata::StudySample,
        json!({"sample_id": "S-1", "sample_type": "Primary"})
    );
}

#[test]
fn a_study_mutation_keeps_the_protein_change_unnormalized() {
    round_trip!(
        biodata::StudyMutation,
        json!({
            "sample_id": "S-1", "protein_change": "V600E", "mutation_type": "Missense_Mutation"
        })
    );
}

#[test]
fn a_study_mutation_allele_keeps_one_based_positions_and_build() {
    round_trip!(
        biodata::StudyMutationAllele,
        json!({
            "sample_id": "S-1", "chromosome": "7", "start_position": 100, "end_position": 100,
            "reference_allele": "A", "variant_allele": "T", "ncbi_build": "GRCh37"
        })
    );
}

#[test]
fn a_study_structural_variant_keeps_both_breakend_symbols() {
    round_trip!(
        biodata::StudyStructuralVariant,
        json!({
            "sample_id": "S-1", "site1_hugo_symbol": "SYN1", "site2_hugo_symbol": "SYN2",
            "variant_class": "FUSION", "event_info": "SYN1-SYN2 fusion"
        })
    );
}

#[test]
fn study_copy_number_counts_keep_cbioportals_scope_and_counts() {
    round_trip!(
        biodata::StudyCopyNumberCounts,
        json!({
            "study_id": "synthetic_study", "molecular_profile_id": "synthetic_study_gistic",
            "entrez_gene_id": "1", "number_of_samples": 100, "amplified": 3, "deep_deleted": 0
        })
    );
}

#[test]
fn a_grant_keeps_its_institute_organization_and_investigators() {
    round_trip!(
        biodata::Grant,
        json!({
            "project": "5R01CA000001-02", "subproject": "0001", "core_project": "R01CA000001",
            "fiscal_year": 2024, "title": "Synthetic project", "activity": "R01",
            "institute": {"abbreviation": "NCI", "name": "Synthetic Institute"},
            "organization": {"name": "Synthetic University", "city": "Town", "state": "OH", "country": "UNITED STATES"},
            "award_amount": 250000, "start": "2023-09-01", "end": "2028-08-31",
            "investigators": [{"name": "Doe, Jane", "contact": true, "profile_id": 1}],
            "url": "https://reporter.nih.gov/project-details/1"
        })
    );
}

#[test]
fn grant_parts_round_trip_on_their_own() {
    round_trip!(biodata::GrantInstitute, json!({"abbreviation": "NCI"}));
    round_trip!(
        biodata::GrantOrganization,
        json!({"name": "Synthetic University"})
    );
    round_trip!(biodata::GrantInvestigator, json!({"name": "Doe, Jane"}));
}
