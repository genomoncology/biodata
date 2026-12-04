use crate::{Curie, GtrTestId, NcbiGeneId, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One complete GTR test-version row. Text cells retain empty strings and pipe-separated values.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrTestVersion {
        /// Complete accession and version.
        pub test_accession_ver: GtrTestId,
        /// Laboratory name as reported.
        pub name_of_laboratory: Box<str>,
        /// Name of the institution as reported.
        pub name_of_institution: Box<str>,
        /// State of the facility as text.
        pub facility_state: Box<str>,
        /// Postal code for the facility as text.
        pub facility_postcode: Box<str>,
        /// Country of the facility as text.
        pub facility_country: Box<str>,
        /// Laboratory CLIA number as text from NCBI GTR's `CLIA_number`.
        #[cfg_attr(feature = "serde", serde(rename = "CLIA_number"))]
        pub clia_number: Box<str>,
        /// State licenses as reported.
        pub state_licenses: Box<str>,
        /// State license numbers as text.
        pub state_license_numbers: Box<str>,
        /// Laboratory's own test identifier as text.
        pub lab_test_id: Box<str>,
        /// Reported last update date as text.
        pub last_touch_date: Box<str>,
        /// Laboratory's name for the test.
        pub lab_test_name: Box<str>,
        /// Manufacturer's name for the test.
        pub manufacturer_test_name: Box<str>,
        /// Reported test development category as text.
        pub test_development: Box<str>,
        /// Laboratory identifier as text.
        pub lab_id: Box<str>,
        /// Condition identifiers as reported.
        pub condition_identifiers: Box<str>,
        /// Indication types as reported.
        pub indication_types: Box<str>,
        /// Inheritance labels as reported.
        pub inheritances: Box<str>,
        /// Test method categories as reported.
        pub method_categories: Box<str>,
        /// Test methods as reported.
        pub methods: Box<str>,
        /// Test platforms as reported.
        pub platforms: Box<str>,
        /// Genes listed for the test as text.
        pub genes: Box<str>,
        /// Drug responses listed for the test as text.
        pub drug_responses: Box<str>,
        /// Current status as text.
        pub now_current: Box<str>,
        /// Whether the test is marked current, as text from NCBI GTR's `test_currStat`.
        #[cfg_attr(feature = "serde", serde(rename = "test_currStat"))]
        pub test_current: Box<str>,
        /// Whether the test is marked public, as text from NCBI GTR's `test_pubStat`.
        #[cfg_attr(feature = "serde", serde(rename = "test_pubStat"))]
        pub test_public: Box<str>,
        /// Whether the laboratory is marked current, as text from NCBI GTR's `lab_currStat`.
        #[cfg_attr(feature = "serde", serde(rename = "lab_currStat"))]
        pub laboratory_current: Box<str>,
        /// Whether the laboratory is marked public, as text from NCBI GTR's `lab_pubStat`.
        #[cfg_attr(feature = "serde", serde(rename = "lab_pubStat"))]
        pub laboratory_public: Box<str>,
        /// Test creation date as text.
        pub test_create_date: Box<str>,
        /// Test deletion date as text.
        pub test_deletion_date: Box<str>,
        /// Lab's code for ordering the test as text.
        pub test_order_code: Box<str>,
    }
}
crate::wire_enum! {
    /// Native GTR relation test category, not an offering or authorization judgment.
    GtrTestType { #[doc = "Native Clinical spelling."] Clinical => "Clinical",
 #[doc = "Native Research spelling."] Research => "Research",
 #[doc = "Native ClinicalMicrobial spelling."] ClinicalMicrobial => "Clinical microbial" }
}
crate::serde_object::object_enum! {
RelationFields, "kind", "relation", "snake_case";
/// Source-owned native membership or one independent method-list entry.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "kind", content = "relation", rename_all = "snake_case")
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum GtrTestRelation {
    /// Native gene relation row.
    Gene(GtrGeneRelation),
    /// Native condition relation row.
    Condition(GtrConditionRelation),
    /// One independent method-list entry.
    Method(GtrMethod),
}
}

crate::wire_enum! {
    /// Independent native GTR method lists.
    GtrMethodList { #[doc = "Native Categories spelling."] Categories => "method_categories",
 #[doc = "Native Methods spelling."] Methods => "methods",
 #[doc = "Native Platforms spelling."] Platforms => "platforms" }
}
crate::serde_object::object_record! {
    /// Native gene relation; its numeric ID comes only from the gene row.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrGeneRelation {
        /// Complete owning test accession/version.
        pub test_id: GtrTestId,
        /// Native source test type.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub test_type: Option<GtrTestType>,
        /// Gene identifier and symbol from NCBI GTR's `GeneID` and `gene_symbol`, when supplied.
        pub gene: GtrGeneReference,
        /// Unchanged nonempty text from NCBI GTR's `gene_or_SNOMED_CT_ID` when it does not parse as an NCBI Gene identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub native_gene_or_snomed_ct_id: Option<Box<str>>,
        /// Separate MedGen identifier from NCBI GTR's `GTR_identifier`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub native_medgen: Option<Curie>,
        /// Native MIM cell, including empty.
        pub mim_number: Box<str>,
        /// Complete object name as text.
        pub object_name: Box<str>,
    }
}
crate::serde_object::object_record! {
    /// Native condition membership; SNOMED cells never become GeneID.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrConditionRelation {
        /// Complete owning test accession/version.
        pub test_id: GtrTestId,
        /// Native source test type.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub test_type: Option<GtrTestType>,
        /// Shared MedGen concept with source label.
        pub condition: GtrConditionReference,
        /// Native MIM cell, including empty.
        pub mim_number: Box<str>,
        /// Native SNOMED CT cell, including empty; never a gene ID.
        pub snomed_ct_id: Box<str>,
    }
}
crate::serde_object::object_record! {
    /// Independently retained native gene target fields; mapping requires at least one usable key.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrGeneReference {
        /// Source gene symbol, absent when only the source GeneID survives.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
        /// Gene identifier from NCBI GTR's `GeneID` in a gene relation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub ncbi_gene_id: Option<NcbiGeneId>,
    }
}
impl GtrGeneReference {
    /// Source-stated numeric gene identity.
    pub fn ncbi_gene_id(&self) -> Option<NcbiGeneId> {
        self.ncbi_gene_id
    }
}
crate::serde_object::object_record! {
    /// A checked native MedGen target with independently optional source label.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrConditionReference {
        /// Native MedGen identity from the condition relation.
        pub id: Curie,
        /// Native source label.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One entry from one independent native method list.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrMethod {
        /// Complete owning test accession/version.
        pub test_id: GtrTestId,
        /// Independent source list; lists are never positionally paired.
        pub list: GtrMethodList,
        /// Zero-based native list position.
        pub index: u32,
        /// Complete unmodified source entry.
        pub value: Box<str>,
    }
}
