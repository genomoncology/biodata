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
        /// Name of the laboratory that offers this test.
        pub name_of_laboratory: Box<str>,
        /// Institution associated with the laboratory offering this test.
        pub name_of_institution: Box<str>,
        /// State or province of the laboratory's facility.
        pub facility_state: Box<str>,
        /// Postal code for the facility as text.
        pub facility_postcode: Box<str>,
        /// Country in which the laboratory facility operates.
        pub facility_country: Box<str>,
        /// Laboratory CLIA number as text from NCBI GTR's `CLIA_number`.
        #[cfg_attr(feature = "serde", serde(rename = "CLIA_number"))]
        pub clia_number: Box<str>,
        /// State licensing information reported for the laboratory, as a single cell.
        pub state_licenses: Box<str>,
        /// Identifiers assigned to the laboratory's state licenses, retained as one cell.
        pub state_license_numbers: Box<str>,
        /// Laboratory's own test identifier as text.
        pub lab_test_id: Box<str>,
        /// Date the test record was last updated, in YYYY-MM-DD when supplied.
        pub last_touch_date: Box<str>,
        /// Laboratory's name for the test.
        pub lab_test_name: Box<str>,
        /// Manufacturer's name for the test.
        pub manufacturer_test_name: Box<str>,
        /// Reported test development category as text.
        pub test_development: Box<str>,
        /// Laboratory identifier as text.
        pub lab_id: Box<str>,
        /// Identifying codes for conditions associated with the test, retained as one cell.
        pub condition_identifiers: Box<str>,
        /// Categories of clinical indications attached to the test.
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
        /// GTR flag for whether this row is the current version of the test. A value of 1 marks the current version.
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
        /// Date this test record was created, in YYYY-MM-DD when supplied.
        pub test_create_date: Box<str>,
        /// Date this test record was deleted, in YYYY-MM-DD when supplied.
        pub test_deletion_date: Box<str>,
        /// Lab's code for ordering the test as text.
        pub test_order_code: Box<str>,
    }
}
crate::wire_enum! {
    /// GTR's category for the test named in a relation row, such as clinical or research.
    GtrTestType { #[doc = "GTR lists the test under its clinical testing category."] Clinical => "Clinical",
 #[doc = "GTR lists the test under its research testing category."] Research => "Research",
 #[doc = "GTR lists the test under its clinical microbial testing category."] ClinicalMicrobial => "Clinical microbial" }
}
crate::serde_object::object_enum! {
RelationFields, "kind", "relation", "snake_case";
/// Test membership for a gene or condition, or an entry from one of the test's method lists.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "kind", content = "relation", rename_all = "snake_case")
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum GtrTestRelation {
    /// Links one test version to a gene listed for it.
    Gene(GtrGeneRelation),
    /// Links one test version to a condition listed for it.
    Condition(GtrConditionRelation),
    /// One independent method-list entry.
    Method(GtrMethod),
}
}

crate::wire_enum! {
    /// The three separately supplied lists of test method categories, methods and platforms.
    GtrMethodList { #[doc = "Broad categories of methods listed for the test."] Categories => "method_categories",
 #[doc = "Specific methods listed for the test."] Methods => "methods",
 #[doc = "Platforms that the laboratory lists for the test."] Platforms => "platforms" }
}
crate::serde_object::object_record! {
    /// One GTR gene row for a test version. Its numeric gene identifier comes from that row.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrGeneRelation {
        /// Complete owning test accession/version.
        pub test_id: GtrTestId,
        /// Test category reported on the gene relation row.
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
        /// Mendelian Inheritance in Man identifier cell, which can be blank.
        pub mim_number: Box<str>,
        /// Complete object name as text.
        pub object_name: Box<str>,
    }
}
crate::serde_object::object_record! {
    /// One GTR condition row for a test version, with the condition's identifier and label.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrConditionRelation {
        /// Complete owning test accession/version.
        pub test_id: GtrTestId,
        /// Test category reported on the condition relation row.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub test_type: Option<GtrTestType>,
        /// Shared MedGen concept with source label.
        pub condition: GtrConditionReference,
        /// Mendelian Inheritance in Man identifier cell, which can be blank.
        pub mim_number: Box<str>,
        /// SNOMED CT identifier for the condition, including a blank cell.
        pub snomed_ct_id: Box<str>,
    }
}
crate::serde_object::object_record! {
    /// Gene identifier and symbol from a GTR test row. At least one usable value is required.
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
    /// MedGen identifier and optional display label for a condition named in a test row.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrConditionReference {
        /// Checked MedGen identifier from the condition row.
        pub id: Curie,
        /// Display label for the condition when the row supplies one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// An entry in a test's method category, method or platform list.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrMethod {
        /// Complete owning test accession/version.
        pub test_id: GtrTestId,
        /// Independent source list; lists are never positionally paired.
        pub list: GtrMethodList,
        /// Zero-based position of the entry within its list.
        pub index: u32,
        /// Complete unmodified source entry.
        pub value: Box<str>,
    }
}
