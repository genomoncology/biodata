use super::{AuthorId, SemanticScholarAuthorId};
use crate::{Curie, Doi, Pmcid, Pmid, PublisherDate, SemanticScholarId, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::wire_enum! {
    /// Scope of source-reported bibliographic counts.
    AuthorCountScope {
        /// Only the requested provider record's indexed papers and citations.
        ProviderRecord => "provider_record"
    }
}
crate::serde_object::object_record! {
    /// Counts describe only this provider record, never a global publication corpus.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorCounts {
        /// Counts apply only to this provider record.
        pub scope: AuthorCountScope,
        /// Number of papers indexed by Semantic Scholar for this author.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub paper_count: Option<u64>,
        /// Number of citations Semantic Scholar counts for the author's indexed papers.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub citation_count: Option<u64>,
        /// The author's h-index computed by Semantic Scholar over its indexed papers.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub h_index: Option<u32>,
    }
}
crate::serde_object::object_record! {
    /// One source candidate; absent affiliations differ from an empty source collection.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorHeader {
        /// Exact qualified provider record.
        pub id: AuthorId,
        /// Source display name, never a join key.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub name: Option<Text>,
        /// Institutions or organizations listed as affiliations for the author.
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "crate::absent_or_empty")
        )]
        pub affiliations: Option<Box<[Text]>>,
        /// Source record counts when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub counts: Option<AuthorCounts>,
    }
}
crate::serde_object::object_record! {
    /// Exact source author metadata without identity reconciliation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorCard {
        /// Exact source candidate.
        pub header: AuthorHeader,
        /// Provider record link.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One indexed paper in source order; identifiers come only from that source.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorPaperHeader {
        /// Semantic Scholar's identifier for the paper in its index.
        pub paper_id: SemanticScholarId,
        /// PubMed identifier for the paper, written as decimal digits.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub pmid: Option<Pmid>,
        /// PubMed Central accession for the paper, beginning with PMC.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub pmcid: Option<Pmcid>,
        /// Digital Object Identifier assigned to the publication.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub doi: Option<Doi>,
        /// Other external identifiers supplied for the paper.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub external_ids: Box<[AuthorPaperExternalId]>,
        /// Whole source title.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub title: Option<Text>,
        /// Source publication year.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub year: Option<u32>,
        /// Source venue when supplied and nonempty.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub venue: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Identifier for a paper in a named external service or database.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct AuthorPaperExternalId {
        /// Name of the identifier scheme used by the external service.
        pub namespace: Text,
        /// External identifier in namespace:local form.
        pub id: Curie,
    }
}
crate::serde_object::object_record! {
    /// One source byline row; repeated display names remain separate.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorByline {
        /// Source author ID when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub id: Option<SemanticScholarAuthorId>,
        /// Name shown for this author on the byline.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub name: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Access status and links for the paper as recorded by Semantic Scholar. Reuse rights depend on the license.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorPaperAccess {
        /// Web address for the paper's PDF.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
        /// Access category for the PDF as recorded by Semantic Scholar.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub status: Option<Text>,
        /// License label supplied for the PDF.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub license: Option<Text>,
        /// Text describing caveats on the PDF or its availability.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub disclaimer: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// Detailed metadata for an indexed paper, including publication and citation information.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorPaperDetail {
        /// Same compact paper identity.
        pub header: AuthorPaperHeader,
        /// Source abstract when available.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub abstract_text: Option<Text>,
        /// Publication date with the precision supplied by Semantic Scholar.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub publication_date: Option<PublisherDate>,
        /// Number of references cited by this paper that Semantic Scholar counts.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub reference_count: Option<u64>,
        /// Number of citations to this paper counted by Semantic Scholar.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub citation_count: Option<u64>,
        /// Number of citations to this paper classified as influential by Semantic Scholar.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        #[cfg_attr(feature = "serde", serde(default, deserialize_with = "crate::safe_integer::deserialize", serialize_with = "crate::safe_integer::serialize"))]
        #[cfg_attr(feature = "schema", schemars(transform = crate::safe_integer::bound_schema))]
        pub influential_citation_count: Option<u64>,
        /// Whether Semantic Scholar marks the paper as open access.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub is_open_access: Option<bool>,
        /// Access status, license and URL for the PDF when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub open_access_pdf: Option<AuthorPaperAccess>,
        /// Subject areas assigned to the paper by Semantic Scholar.
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "crate::absent_or_empty")
        )]
        pub fields_of_study: Option<Box<[Text]>>,
        /// Publication categories for the paper, such as journal article or review.
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "crate::absent_or_empty")
        )]
        pub publication_types: Option<Box<[Text]>>,
        /// Authors in byline order as indexed. The list may be incomplete.
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "crate::absent_or_empty")
        )]
        pub authors: Option<Box<[AuthorByline]>>,
    }
}
crate::serde_object::object_record! {
    /// The author names one paper's citation record states, in its order; equal names are not
    /// taken to be one person. `Article` holds the same list with the rest of the paper.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct AuthorList {
        /// Author names as the citation source writes them, in source order; a consumer may show
        /// only the first ones of a long list.
        pub authors: Box<[Text]>,
    }
}
