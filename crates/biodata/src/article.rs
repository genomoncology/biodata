//! Bibliographic records and publication relations.
mod body;
mod citing;
mod files;
mod identity;
mod publication;
mod search;
mod sections;
use crate::{Doi, EuropePmcId, Pmcid, Pmid, PublisherDate, Text};
pub use body::{
    ArticleBodyBlock, ArticleBodyContext, ArticleBodyExcerpt, ArticleBodyPart, ArticleBodyPartKind,
    ArticleFrontMatter, ArticleParagraph, ArticleReference,
};
pub use citing::{ArticleAccess, CitationClassification, CitationContext};
pub use files::{
    FigureCaption, PmcRecordVersion, SupplementFile, SupplementFileKind, SupplementSheet,
    SupplementSheetRow,
};
pub use files::{SupplementCellText, SupplementUrl};
pub use identity::ArticleIdentity;
pub use publication::{
    AbstractPart, MeshHeading, MeshQualifier, PublicationRelation, PublicationRelationDirection,
    PublicationRelationKind,
};
pub use search::{ArticleSentence, CitationIntent, LitVarCandidate, LitVarId};
pub use sections::{
    Affiliation, AnnotatedEntity, AnnotationKind, ArticleCitationCounts, ArticleIndexing,
    ArticleTldr,
};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::canonical_enum! {
    /// Publication categories.
    PublicationType, SourceUnknown {
        /// Randomized controlled trial.
        RandomizedControlledTrial => "randomized-controlled-trial",
        /// Clinical trial.
        ClinicalTrial => "clinical-trial",
        /// Phase one trial.
        ClinicalTrialPhase1 => "clinical-trial-phase-1",
        /// Phase two trial.
        ClinicalTrialPhase2 => "clinical-trial-phase-2",
        /// Phase three trial.
        ClinicalTrialPhase3 => "clinical-trial-phase-3",
        /// Phase four trial.
        ClinicalTrialPhase4 => "clinical-trial-phase-4",
        /// Meta-analysis.
        MetaAnalysis => "meta-analysis",
        /// Systematic review.
        SystematicReview => "systematic-review",
        /// Review.
        Review => "review",
        /// Practice guideline.
        PracticeGuideline => "practice-guideline",
        /// Guideline.
        Guideline => "guideline",
        /// Case report.
        CaseReport => "case-report",
        /// Observational study.
        ObservationalStudy => "observational-study",
        /// Multicenter study.
        MulticenterStudy => "multicenter-study",
        /// Letter.
        Letter => "letter",
        /// Comment.
        Comment => "comment",
        /// Editorial.
        Editorial => "editorial",
        /// Preprint.
        Preprint => "preprint",
        /// Retracted publication.
        RetractedPublication => "retracted-publication",
        /// Retraction notice.
        RetractionNotice => "retraction-notice",
        /// Erratum.
        Erratum => "erratum",
    }
}
crate::serde_object::object_record! {
    /// Bibliographic metadata for a publication.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ArticleCitation {
        /// Checked PubMed identity.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Pmid"))]
        pub pmid: Option<Pmid>,
        /// Digital Object Identifier assigned to the cited publication, when available.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub doi: Option<Doi>,
        /// Checked PMC identity, when supplied.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub pmcid: Option<Pmcid>,
        /// Europe PMC source-local identity.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub europepmc_id: Option<EuropePmcId>,
        /// Whole source title.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub title: Option<Text>,
        /// Name of the journal in which the article was published.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub journal: Option<Text>,
        /// Publication date at source precision.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub date: Option<PublisherDate>,
        /// Electronic publication date when different from the publication date.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub electronic_date: Option<PublisherDate>,
        /// Clinical publication types.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub types: Box<[PublicationType]>,
        /// Publication categories outside the listed types, kept as the source wrote them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub unlisted_types: Box<[Text]>,
        /// The provider does not supply checked publication types.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        pub types_unknown: bool,
        /// First author in source order.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub first_author: Option<Text>,
        /// Semantic Scholar ID for the first author, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub first_author_id: Option<crate::SemanticScholarAuthorId>,
        /// Whole source author count.
        pub author_count: u32,
    }
}

#[cfg(feature = "serde")]
fn is_false(value: &bool) -> bool {
    !value
}

crate::serde_object::object_record! {
    /// A publication with a checked identity and source bibliographic content.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Article<A = Box<[Text]>> {
        /// Checked identifiers supplied for this publication.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub identity: ArticleIdentity,
        /// Whole title with inline text preserved.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub title: Option<Text>,
        /// Title of the containing book for a PubMed chapter.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub book_title: Option<Text>,
        /// The NCBI Bookshelf chapter identified by the PubMed book accession.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text", extend("format" = "uri")))]
        pub bookshelf_url: Option<Text>,
        /// Name of the journal in which the article was published.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub journal: Option<Text>,
        /// Publication date at source precision.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub date: Option<PublisherDate>,
        /// Electronic publication date when different from the publication date.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub electronic_date: Option<PublisherDate>,
        /// Publication categories supplied by the source.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub types: Box<[PublicationType]>,
        /// Publication categories outside the listed types, kept as the source wrote them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub unlisted_types: Box<[Text]>,
        /// Publisher-stated relationships to other publications.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub corrections: Box<[PublicationRelation]>,
        /// Authors in source order.
        pub authors: A,
        /// Whole abstract, preserving labels and source order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub abstract_parts: Box<[AbstractPart]>,
    }
}

impl<A> Article<A> {
    /// Transform the author collection while preserving the publication content.
    pub fn map_authors<B>(self, map: impl FnOnce(A) -> B) -> Article<B> {
        Article {
            identity: self.identity,
            title: self.title,
            book_title: self.book_title,
            bookshelf_url: self.bookshelf_url,
            journal: self.journal,
            date: self.date,
            electronic_date: self.electronic_date,
            types: self.types,
            unlisted_types: self.unlisted_types,
            corrections: self.corrections,
            authors: map(self.authors),
            abstract_parts: self.abstract_parts,
        }
    }
}
