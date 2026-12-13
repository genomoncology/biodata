use crate::{Curie, GtrTestId, NcbiGeneId, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One GTR test version as GTR's test-version report and XML release state it, under BioData's names. List cells the report gives as pipe-separated text stay whole.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrTestVersion {
        /// The test's identity, name, laboratory, method categories and specimens.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub header: GtrTestHeader,
        /// The version's status flags, dates, laboratory codes, certifications, address, directors and links.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub details: GtrTestDetails,
        /// Genes listed for the test, as the report's pipe-separated `genes` cell, including an empty cell.
        pub genes: Box<str>,
        /// Identifying codes for conditions associated with the test, as the report's pipe-separated `condition_identifiers` cell.
        pub condition_identifiers: Box<str>,
        /// Categories of clinical indications attached to the test, as the report's `indication_types` cell.
        pub indication_types: Box<str>,
        /// Inheritance labels as the report's `inheritances` cell states them.
        pub inheritances: Box<str>,
        /// Test methods as the report's pipe-separated `methods` cell states them.
        pub methods: Box<str>,
        /// Test platforms as the report's pipe-separated `platforms` cell states them.
        pub platforms: Box<str>,
        /// Drug responses listed for the test, as the report's `drug_responses` cell.
        pub drug_responses: Box<str>,
    }
}
crate::serde_object::object_record! {
    /// A GTR test version's identity, name, laboratory, method categories and specimens.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrTestHeader {
        /// Complete accession and version, from the report's `test_accession_ver`.
        pub id: GtrTestId,
        /// The laboratory's name for the test, from `lab_test_name`; absent when the cell is empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// The laboratory that offers the test; absent when the row gives no laboratory identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub laboratory: Option<GtrLaboratory>,
        /// Test method categories in source order, such as deletion/duplication analysis, from the `method_categories` cell; empty entries are left out.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub method_categories: Box<[Text]>,
        /// Specimen types in source order from GTR's XML release for this exact accession and version; empty when it lists none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub specimens: Box<[Text]>,
    }
}
crate::serde_object::object_record! {
    /// The laboratory a GTR test-version row names: its identifier, name, institution and facility location.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrLaboratory {
        /// GTR's laboratory identifier, from `lab_id`.
        pub id: Text,
        /// Name of the laboratory, from `name_of_laboratory`; absent when the cell is empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Institution associated with the laboratory, from `name_of_institution`; absent when the cell is empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub institution: Option<Text>,
        /// State or province of the laboratory's facility, from `facility_state`; absent when the cell is empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub state: Option<Text>,
        /// Postal code of the facility, from `facility_postcode`; absent when the cell is empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub postcode: Option<Text>,
        /// Country in which the facility operates, from `facility_country`; absent when the cell is empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub country: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// A GTR test version's status flags, dates, laboratory codes and the laboratory's registry details.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrTestDetails {
        /// The five status flags, each with its own meaning and exact source code.
        pub native_status: GtrNativeStatus,
        /// Date the test record was last updated, from `last_touch_date`; absent when the cell is empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub last_touch_date: Option<Text>,
        /// Date the test record was created, from `test_create_date`; absent when the cell is empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub test_create_date: Option<Text>,
        /// Date the test record was deleted, from `test_deletion_date`, including an empty cell.
        pub test_deletion_date: Box<str>,
        /// Manufacturer's name for the test, from `manufacturer_test_name`, including an empty cell.
        pub manufacturer_test_name: Box<str>,
        /// Reported test development category, from `test_development`, without regulatory inference.
        pub test_development: Box<str>,
        /// The laboratory's own test identifier, from `lab_test_id`, including an empty cell.
        pub lab_test_id: Box<str>,
        /// The laboratory's code for ordering the test, from `test_order_code`, including an empty cell.
        pub test_order_code: Box<str>,
        /// Laboratory CLIA number from the report's `CLIA_number`; never an authorization.
        pub clia_number: Box<str>,
        /// State licensing information for the laboratory as one cell, not paired with numbers by position.
        pub state_licenses: Box<str>,
        /// Identifiers of the laboratory's state licenses as one cell, kept apart from the license list.
        pub state_license_numbers: Box<str>,
        /// The laboratory's certifications, such as CLIA, CAP and ISO15189, as GTR's XML release lists them; state licenses stay in `state_licenses`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub laboratory_certifications: Box<[GtrLabCertification]>,
        /// The laboratory's mailing address as GTR's XML release lists it; absent when it lists none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub laboratory_address: Option<GtrLabAddress>,
        /// The laboratory's directors, by GTR's display name, as its XML release lists them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub laboratory_directors: Box<[Text]>,
        /// The laboratory's how-to-order link for this test, as published; absent when GTR lists none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub order_url: Option<Text>,
        /// The laboratory's own page for this test, as published; absent when GTR lists none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub test_url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// GTR's five status flags for a test version, each keeping its distinct meaning and exact source code.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrNativeStatus {
        /// GTR flag for whether this row is the current version of the test; 1 marks the current version. It is not clinical availability.
        pub now_current: Box<str>,
        /// Whether the test is marked current, as text from GTR's `test_currStat`.
        #[cfg_attr(feature = "serde", serde(rename = "test_currStat"))]
        pub test_current: Box<str>,
        /// Whether the test is marked public, as text from GTR's `test_pubStat`.
        #[cfg_attr(feature = "serde", serde(rename = "test_pubStat"))]
        pub test_public: Box<str>,
        /// Whether the laboratory is marked current, as text from GTR's `lab_currStat`.
        #[cfg_attr(feature = "serde", serde(rename = "lab_currStat"))]
        pub laboratory_current: Box<str>,
        /// Whether the laboratory is marked public, as text from GTR's `lab_pubStat`.
        #[cfg_attr(feature = "serde", serde(rename = "lab_pubStat"))]
        pub laboratory_public: Box<str>,
    }
}
crate::serde_object::object_record! {
    /// A laboratory's mailing address as GTR's XML release publishes it, without validation.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrLabAddress {
        /// Street lines in order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub lines: Box<[Text]>,
        /// City of the address.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub city: Option<Text>,
        /// State or region of the address.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub state: Option<Text>,
        /// Postal code of the address.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub postcode: Option<Text>,
        /// Country of the address.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub country: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One laboratory certification as GTR's XML release publishes it; an expiration date is shown, never judged.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrLabCertification {
        /// Certification name, such as CLIA or CAP.
        pub name: Text,
        /// Certification number, when published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub number: Option<Text>,
        /// The date the laboratory says the certification lapses, kept as the XML release writes it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub expiration_date: Option<Text>,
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
        /// Test category outside the listed types, kept as GTR wrote it while test_type stays
        /// empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_test_type: Option<Box<str>>,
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
        /// Test category outside the listed types, kept as GTR wrote it while test_type stays
        /// empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_test_type: Option<Box<str>>,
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
crate::serde_object::object_record! {
    /// One gene listed for a GTR test version, without the version's identifier.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrGeneRow {
        /// Test category reported on the gene row.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub test_type: Option<GtrTestType>,
        /// Test category outside the listed types, kept as GTR wrote it while test_type stays
        /// empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_test_type: Option<Box<str>>,
        /// Gene identifier and symbol from GTR's `GeneID` and `gene_symbol`, when supplied.
        pub gene: GtrGeneReference,
        /// Unchanged nonempty text from GTR's `gene_or_SNOMED_CT_ID` when it does not parse as an NCBI Gene identifier.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub native_gene_or_snomed_ct_id: Option<Box<str>>,
        /// Separate MedGen identifier from GTR's `GTR_identifier`.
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
impl From<GtrGeneRelation> for GtrGeneRow {
    fn from(row: GtrGeneRelation) -> Self {
        Self {
            test_type: row.test_type,
            unlisted_test_type: row.unlisted_test_type,
            gene: row.gene,
            native_gene_or_snomed_ct_id: row.native_gene_or_snomed_ct_id,
            native_medgen: row.native_medgen,
            mim_number: row.mim_number,
            object_name: row.object_name,
        }
    }
}
crate::serde_object::object_record! {
    /// One condition listed for a GTR test version, without the version's identifier. A condition named only by the version's own list of labels has no MedGen identifier.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrConditionRow {
        /// Test category reported on the condition row.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub test_type: Option<GtrTestType>,
        /// Test category outside the listed types, kept as GTR wrote it while test_type stays
        /// empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub unlisted_test_type: Option<Box<str>>,
        /// The condition's MedGen identifier, when given, and its label.
        pub condition: GtrConditionMention,
        /// Mendelian Inheritance in Man identifier cell, which can be blank.
        pub mim_number: Box<str>,
        /// SNOMED CT identifier for the condition, including a blank cell.
        pub snomed_ct_id: Box<str>,
    }
}
impl From<GtrConditionRelation> for GtrConditionRow {
    fn from(row: GtrConditionRelation) -> Self {
        Self {
            test_type: row.test_type,
            unlisted_test_type: row.unlisted_test_type,
            condition: GtrConditionMention {
                id: Some(row.condition.id),
                label: row.condition.label,
            },
            mim_number: row.mim_number,
            snomed_ct_id: row.snomed_ct_id,
        }
    }
}
crate::serde_object::object_record! {
    /// A condition named for a GTR test version: its MedGen identifier when the relation report gives one, and its label.
    #[derive(Clone, Debug, PartialEq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct GtrConditionMention {
        /// MedGen identifier from the relation report; absent for a condition named only by the version's list of labels.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Curie"))]
        pub id: Option<Curie>,
        /// Label for the condition, when the source gives one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub label: Option<Text>,
    }
}
