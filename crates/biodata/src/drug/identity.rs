use super::DrugId;
use crate::{Attribution, PublisherDate, Text};
#[cfg(feature = "serde")]
use serde::Serialize;
crate::canonical_enum! {
    /// Identity level established by the source endpoint or record type, never inferred from ID shape.
    DrugIdentityLevel, DrugIdentityLevelUnknown {
        /// Source-stated ingredient identity.
        Ingredient => "ingredient",
        /// Source-stated salt identity.
        Salt => "salt",
        /// Source-stated clinical formulation identity.
        ClinicalFormulation => "clinical_formulation",
        /// Source-stated branded product identity.
        BrandedProduct => "branded_product",
        /// Source-stated spl set identity.
        SplSet => "spl_set",
        /// Source-stated spl version identity.
        SplVersion => "spl_version",
        /// Source-stated ndc package identity.
        NdcPackage => "ndc_package",
        /// Source-stated fda application identity.
        FdaApplication => "fda_application",
        /// Source-stated fda product identity.
        FdaProduct => "fda_product",
        /// Source-stated ema authorization identity.
        EmaAuthorization => "ema_authorization",
        /// Source-stated ema application identity.
        EmaApplication => "ema_application",
        /// Source-stated orphan designation identity.
        OrphanDesignation => "orphan_designation",
        /// Source-stated unknown identity.
        Unknown => "unknown",
    }
}
crate::serde_object::object_record! {
    /// One source record identity, without any equivalence or authorization claim.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    #[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
    pub struct DrugIdentity {
        /// Identifier of the published drug record.
        pub id: DrugId,
        /// Source responsible for this identity.
        pub namespace: Text,
        /// Drug or product name as displayed by the publisher.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Text"))]
        pub name: Option<Text>,
        /// Level established by the endpoint or record type; unknown stays unknown.
        pub identity_level: DrugIdentityLevel,
        /// Publisher's category for this kind of drug record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub r#type: Option<Text>,
        /// Revision of the record as the publisher numbers it, such as a label's SPL version.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// Date the publisher states the record took effect, such as a label's effective time.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub effective_date: Option<PublisherDate>,
        /// Regulator application numbers the record names, such as NDA216340, as the publisher spells them.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub application_numbers: Box<[Text]>,
        /// Routes of administration the record states, such as ORAL or TOPICAL, as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub route: Box<[Text]>,
        /// Web address of the original drug record.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
        pub url: Option<Text>,
    }
}
crate::serde_object::object_record! {
    /// One explicitly source-stated identifier, parent, product or formulation relation.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugIdentityRelation {
        /// Identity at the other end of the source relation.
        pub identity: DrugIdentity,
        /// Publisher's label for the relationship between these drug records.
        pub relation: Text,
        /// Record supplying the relationship.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// A published drug product and the formulations explicitly linked to it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugProduct {
        /// Source-owned product identity.
        pub identity: DrugIdentity,
        /// Only formulation relations the source states.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub formulations: Box<[DrugIdentityRelation]>,
        /// Publisher and record information for the drug product.
        pub attribution: Attribution,
    }
}
crate::serde_object::object_record! {
    /// What a drug record states besides its identity and links: its other names, their kinds, and its revision.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugRecordDetails {
        /// Other names the record gives the drug, as published, of no kind listed beside them; each name appears in one list only.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub alternate_names: Box<[Text]>,
        /// Names the record types as official, such as INN, USAN, BAN, JAN or FDA names, as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub official_names: Box<[Text]>,
        /// Names the record types as brand or trade names, and not as official, as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub brand_names: Box<[Text]>,
        /// Names the record types as research or development codes, and not as official or brand names, as published.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub code_names: Box<[Text]>,
        /// Revision of the whole record as the publisher numbers it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub version: Option<Text>,
        /// Date the publisher states the record was last updated.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub updated: Option<PublisherDate>,
    }
}
impl DrugRecordDetails {
    /// The same details with each name listed once: as official, else brand, else code, else
    /// among the other names, keeping the publisher's order within each list. Only a repeat of a
    /// name already listed is left out.
    pub fn partitioned(mut self) -> Self {
        let mut seen = std::collections::BTreeSet::new();
        for list in [
            &mut self.official_names,
            &mut self.brand_names,
            &mut self.code_names,
            &mut self.alternate_names,
        ] {
            let kept: Vec<Text> = list
                .iter()
                .filter(|name| seen.insert(name.as_str().to_owned()))
                .cloned()
                .collect();
            *list = kept.into();
        }
        self
    }
}
crate::serde_object::object_record! {
    /// One published drug record as a whole: its identity, what it states besides that identity,
    /// and the cross-references, parents, products and formulations it names.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugRecord {
        /// The record's own identity, as its publisher states it.
        pub identity: DrugIdentity,
        /// The record's other names by kind, its revision and its update date; each name appears in one list only.
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub details: DrugRecordDetails,
        /// Identifiers the record states for the same drug in other sources, with the publisher's relation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub cross_references: Box<[DrugIdentityRelation]>,
        /// Parent records the record names, such as the ingredient of a salt, with the publisher's relation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub parents: Box<[DrugIdentityRelation]>,
        /// Products the record names, with the publisher's relation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub products: Box<[DrugIdentityRelation]>,
        /// Formulations the record names, with the publisher's relation.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
        )]
        pub formulations: Box<[DrugIdentityRelation]>,
    }
}
