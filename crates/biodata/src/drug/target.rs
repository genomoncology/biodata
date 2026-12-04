use super::{DrugIdentity, DrugNativeReference, DrugNativeTarget};
use crate::{Attribution, Error, SourceGeneRef, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A published relation between a drug and a target, with any statement about mechanism.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "Fields"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Fields", extend("anyOf" = [{"required":["target"]},{"required":["native_target"]}])))]
pub struct DrugTargetRelation(Fields);

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    /// Source drug identity.
    drug: DrugIdentity,
    /// Source-stated target gene, without using mechanism text as a gene label.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )
    )]
    #[cfg_attr(feature = "schema", schemars(with = "SourceGeneRef"))]
    target: Option<SourceGeneRef>,
    /// Target identifier supplied by the publisher, which can exist independently of a gene reference.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )
    )]
    #[cfg_attr(feature = "schema", schemars(with = "DrugNativeTarget"))]
    native_target: Option<DrugNativeTarget>,
    /// Label describing how the publisher links the drug and target.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    relation: Option<Text>,
    /// Publisher's wording about how the drug acts on its target.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    mechanism: Option<Text>,
    /// Supporting records or publications explicitly linked to the relation.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "<[ _ ]>::is_empty")
    )]
    references: Box<[DrugNativeReference]>,
    /// Publisher and source record for the relation.
    attribution: Attribution,
}
impl DrugTargetRelation {
    /// Keep a publisher target reference, a gene reference, or both. At least one is required.
    pub fn new(
        drug: DrugIdentity,
        target: Option<SourceGeneRef>,
        native_target: Option<DrugNativeTarget>,
        relation: Option<Text>,
        mechanism: Option<Text>,
        references: Box<[DrugNativeReference]>,
        attribution: Attribution,
    ) -> Result<Self, Error> {
        Self::try_from(Fields {
            drug,
            target,
            native_target,
            relation,
            mechanism,
            references,
            attribution,
        })
    }
    /// Source drug identity.
    pub fn drug(&self) -> &DrugIdentity {
        &self.0.drug
    }
    /// Source-stated gene, only when supplied.
    pub fn target(&self) -> Option<&SourceGeneRef> {
        self.0.target.as_ref()
    }
    /// Original source relationship label.
    pub fn relation(&self) -> Option<&Text> {
        self.0.relation.as_ref()
    }
    /// Borrow the wording supplied for how the drug acts on its target.
    pub fn mechanism(&self) -> Option<&Text> {
        self.0.mechanism.as_ref()
    }
    /// Borrow the references supplied in support of the relation.
    pub fn references(&self) -> &[DrugNativeReference] {
        &self.0.references
    }
    /// Source record provenance.
    pub fn attribution(&self) -> &Attribution {
        &self.0.attribution
    }
}
impl TryFrom<Fields> for DrugTargetRelation {
    type Error = Error;
    fn try_from(value: Fields) -> Result<Self, Error> {
        if value.target.is_none() && value.native_target.is_none() {
            return Err(Error::DrugTargetAbsent);
        }
        Ok(Self(value))
    }
}
#[cfg(feature = "serde")]
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(DrugTargetRelation, Fields);
