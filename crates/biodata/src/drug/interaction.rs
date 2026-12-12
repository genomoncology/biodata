use super::DrugIdentity;
use crate::{Attribution, Error, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A published drug interaction pair with the source's description of its level.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "Fields"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Fields"))]
pub struct DrugInteractionClaim(Fields);
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    /// Drug selected as the starting point for the interaction record.
    anchor: DrugIdentity,
    /// Other drug named in the interaction pair.
    partner: DrugIdentity,
    /// Source label for the interaction level, without a calculated severity.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    level: Option<Text>,
    /// Primary pair record and bundle provenance.
    attribution: Attribution,
    /// Further distinct provenance, excluding the primary attribution.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
    )]
    #[cfg_attr(feature = "schema", schemars(extend("uniqueItems" = true)))]
    additional_attributions: Box<[Attribution]>,
}
impl DrugInteractionClaim {
    /// Keep primary and further origins; reject exact duplicate provenance records.
    pub fn new(
        anchor: DrugIdentity,
        partner: DrugIdentity,
        level: Option<Text>,
        attribution: Attribution,
        additional_attributions: Box<[Attribution]>,
    ) -> Result<Self, Error> {
        Self::try_from(Fields {
            anchor,
            partner,
            level,
            attribution,
            additional_attributions,
        })
    }
    /// Borrow the drug selected as the starting point of the pair.
    pub fn anchor(&self) -> &DrugIdentity {
        &self.0.anchor
    }
    /// Borrow the other drug in the interaction pair.
    pub fn partner(&self) -> &DrugIdentity {
        &self.0.partner
    }
    /// Borrow the source's assessment of the interaction level.
    pub fn level(&self) -> Option<&Text> {
        self.0.level.as_ref()
    }
    /// Primary source record or bundle provenance.
    pub fn attribution(&self) -> &Attribution {
        &self.0.attribution
    }
}
impl TryFrom<Fields> for DrugInteractionClaim {
    type Error = Error;
    fn try_from(value: Fields) -> Result<Self, Error> {
        let mut seen = vec![&value.attribution];
        for item in &value.additional_attributions {
            if seen.contains(&item) {
                return Err(Error::DrugAttributionDuplicate);
            }
            seen.push(item);
        }
        Ok(Self(value))
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(DrugInteractionClaim, Fields);
crate::serde_object::object_record! {
    /// A drug interaction level as the source publishes it, without a calculated severity.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct DrugInteractionLevel {
        /// Source label for the interaction level, such as Major; absent when the source row gives none.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        pub level: Option<Text>,
    }
}
