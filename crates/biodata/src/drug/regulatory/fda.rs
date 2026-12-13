//! Drugs@FDA applications: products, ingredients, submissions, documents and approval summaries.
use super::AuthorizationEvent;
use crate::{PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::serde_object::object_record! {
    /// One product listed within a Drugs@FDA application, as Drugs@FDA states it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaProduct {
        /// Product number, scoped by its application.
        pub product_number: Text,
        /// Brand name as Drugs@FDA words it, without inferred ingredient equivalence.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub brand_name: Option<Text>,
        /// Every listed active ingredient with its strength.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub active_ingredients: Box<[DrugFdaIngredient]>,
        /// Dosage form as listed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub dosage_form: Option<Text>,
        /// Route of administration as listed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub route: Option<Text>,
        /// Product marketing status, independent of submission history.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub marketing_status: Option<Text>,
        /// Reference listed drug designation as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reference_drug: Option<Text>,
        /// Reference standard designation as published, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub reference_standard: Option<Text>,
        /// Therapeutic equivalence code, when supplied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub te_code: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One active ingredient and its strength as Drugs@FDA lists them, without normalization.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaIngredient {
        /// Ingredient name as listed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub name: Option<Text>,
        /// Strength wording as listed.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub strength: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One Drugs@FDA submission of an application: its regulator event and the submission's own codes.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaSubmission {
        /// Submission status, type and status date as a regulator event; no product applicability is implied.
        pub event: AuthorizationEvent,
        /// Submission number, scoped by application and submission type.
        pub submission_number: Text,
        /// FDA's review priority for the submission, such as STANDARD or PRIORITY, as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub review_priority: Option<Text>,
        /// FDA's code for the kind of change the submission makes, such as EFFICACY or LABELING.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submission_class_code: Option<Text>,
        /// Description Drugs@FDA gives the submission class code.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submission_class_code_description: Option<Text>,
        /// Submission property codes; a missing list stays missing and an empty list stays empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "crate::absent_or_empty")
        )]
        pub submission_property_type: Option<Box<[DrugFdaProperty]>>,
    }
}
crate::serde_object::object_record! {
    /// One submission property Drugs@FDA states, without interpretation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaProperty {
        /// Property code as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub code: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One application document Drugs@FDA links, such as a letter or label.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaDocument {
        /// Document identifier Drugs@FDA assigns.
        pub id: Text,
        /// Web address of the document.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
        /// Document date, separate from submission dates.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub date: Option<PublisherDate>,
        /// Document type as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub r#type: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// An application's original approval as Drugs@FDA states it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaOriginalApproval {
        /// Submission status date of the original submission.
        pub date: PublisherDate,
        /// Drugs@FDA's sequence number for the original submission within its application.
        pub submission_number: Text,
    }
}
crate::serde_object::object_record! {
    /// An application's most recent dated submission as Drugs@FDA states it; often a labeling or efficacy supplement.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaLatestSubmission {
        /// Submission status date.
        pub date: PublisherDate,
        /// Submission type, such as ORIG or SUPPL.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submission_type: Option<Text>,
        /// Submission number, scoped by application and type.
        pub submission_number: Text,
        /// Submission status, such as AP.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub status: Option<Text>,
        /// Submission class code, such as EFFICACY or LABELING.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub submission_class_code: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// The purpose an FDA letter states for an efficacy supplement, independent of the current label.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaLetterPurpose {
        /// Purpose wording from the letter, with its line wrapping joined by spaces.
        pub text: Text,
        /// Identifier of the letter among the submission's documents.
        pub document_id: Text,
        /// Web address of the letter.
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Text,
    }
}
crate::serde_object::object_record! {
    /// One Drugs@FDA application as a search row summarizes it: the brand its products share,
    /// its products, and its latest and original submissions.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaApplication {
        /// Exact brand wording shared by every product; omitted for zero or differing brands.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub name: Option<Text>,
        /// Every product the application lists, in Drugs@FDA's order.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub products: Box<[DrugFdaProduct]>,
        /// The submission with the latest status date; omitted when no submission is dated.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub latest_submission: Option<DrugFdaLatestSubmission>,
        /// The earliest approved original (ORIG, status AP) submission; omitted when there is none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub original_approval: Option<DrugFdaOriginalApproval>,
    }
}
crate::serde_object::object_record! {
    /// The FDA letter a submission links, named by its Drugs@FDA document identifier and address,
    /// without the purpose it states.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugFdaLetterReference {
        /// Identifier of the letter among the submission's documents, when one was linked.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub document_id: Option<Text>,
        /// Web address of the letter, when Drugs@FDA supplies one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}
