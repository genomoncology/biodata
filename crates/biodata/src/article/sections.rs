//! What indexing services, citation databases and text miners state about one article.
use super::MeshHeading;
use crate::{FiniteNumber, NcbiGeneId, Text};
#[cfg(feature = "serde")]
use serde::Serialize;

crate::serde_object::object_record! {
    /// Index terms and author identities a citation record supplies for one article.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleIndexing<A = Box<[Text]>> {
        /// MeSH headings in source order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub mesh: Box<[MeshHeading]>,
        /// Author keywords in source order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub keywords: Box<[Text]>,
        /// Author affiliations in source order.
        pub affiliations: A,
        /// Author ORCID identifiers, as the source spells them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub orcids: Box<[Text]>,
    }
}

/// An institution an author lists as an affiliation, as the citation record writes it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Affiliation(Text);
impl Affiliation {
    /// Borrow the affiliation as written.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
    /// The affiliation as checked text.
    pub fn text(&self) -> &Text {
        &self.0
    }
}
impl From<Text> for Affiliation {
    fn from(value: Text) -> Self {
        Self(value)
    }
}
impl std::fmt::Display for Affiliation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for Affiliation {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Affiliation".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = <Text as schemars::JsonSchema>::json_schema(generator);
        schema.insert(
            "description".into(),
            "An institution an author lists as an affiliation, as the citation record writes it."
                .into(),
        );
        schema
    }
}

crate::serde_object::object_record! {
    /// A machine-written one-sentence summary of a paper, with the provider's citation counts.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleTldr {
        /// The provider's complete one-sentence summary.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub text: Option<Text>,
        /// Version of the model that wrote the summary, as the provider names it.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub model: Option<Text>,
        /// True: the summary is generated prose, not the authors' words.
        pub machine_written: bool,
        /// Papers the provider counts as citing this one.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub cited_by: Option<u64>,
        /// Citing papers the provider marks as influential.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub influential_cited_by: Option<u64>,
    }
}

crate::serde_object::object_record! {
    /// Citation counts a citation database reports for one PubMed paper; an absent count is
    /// never a confirmed zero.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleCitationCounts {
        /// Number of citing PubMed papers.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub cited_by: Option<u64>,
        /// Number of distinct clinical papers in the citing list, when the list was supplied.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub cited_by_clinical: Option<u64>,
        /// Number of distinct papers in the reference list, when the list was supplied.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub references: Option<u64>,
        /// Relative citation ratio, only when the database marks it final rather than provisional.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub rcr: Option<FiniteNumber>,
    }
}

crate::canonical_enum! {
    /// Category of a concept a text-mining service found in an article, in a fixed tie order.
    AnnotationKind, SourceUnknown {
        /// Gene mention.
        Gene => "gene",
        /// Genetic variant mention.
        Variant => "variant",
        /// Disease mention.
        Disease => "disease",
        /// Chemical mention.
        Chemical => "chemical",
        /// Species mention.
        Species => "species",
        /// Cell line mention.
        CellLine => "cell-line",
    }
}

crate::serde_object::object_record! {
    /// One normalized concept a text-mining service found in an article, with its mention count.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AnnotatedEntity {
        /// Category of the concept.
        pub kind: AnnotationKind,
        /// The service's normalized name for the concept.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub name: Option<Text>,
        /// Number of mentions of the concept in the article.
        #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub count: u64,
        /// NCBI Gene identity of a gene, or of the gene a variant lies in.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub entrez_id: Option<NcbiGeneId>,
        /// MeSH identifier of a disease or chemical, as the service spells it.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub mesh: Option<Text>,
        /// The service's identifier for a species or cell line.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub identifier: Option<Text>,
        /// HGVS expression of a variant, as the service writes it.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub hgvs: Option<Text>,
        /// Reference SNP identifier of a variant, as the service writes it.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
        pub rsid: Option<Text>,
    }
}
