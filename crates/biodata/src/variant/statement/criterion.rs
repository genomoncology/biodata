//! One evidence criterion as a publisher applied it: its rule, and the strength when that was changed.
use super::{FrameworkCode, Term};
use crate::{Error, Text};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

crate::native_enum! {
    /// Strength at which a publisher applied an evidence criterion.
    EvidenceStrength {
        /// Enough on its own for a benign classification.
        StandAlone => "stand_alone",
        /// Very strong evidence.
        VeryStrong => "very_strong",
        /// Strong evidence.
        Strong => "strong",
        /// Moderate evidence.
        Moderate => "moderate",
        /// Supporting evidence.
        Supporting => "supporting",
    }
}

impl EvidenceStrength {
    /// Map ClinGen's exact spelling of a strength.
    fn from_clingen(word: &str) -> Option<Self> {
        match word {
            "Stand Alone" => Some(Self::StandAlone),
            "Very Strong" => Some(Self::VeryStrong),
            "Strong" => Some(Self::Strong),
            "Moderate" => Some(Self::Moderate),
            "Supporting" => Some(Self::Supporting),
            _ => None,
        }
    }
}

/// An evidence criterion as a publisher applied it, with the strength only where the publisher changed it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[cfg_attr(
    feature = "schema",
    derive(schemars::JsonSchema),
    schemars(
        with = "AppliedCriterionFields",
        extend("not" = {"anyOf": [
            {"required": ["strength"], "properties": {
                "strength": {"type": "string", "pattern": "^\\s*$", "description": "A blank strength, which is refused."}
            }},
            {"required": ["rule", "strength"], "properties": {
                "rule": {"description": "A rule with a known code.", "required": ["codings"], "properties": {"codings": {"description": "Codes that include one of the direction refused here.", "contains": {
                    "required": ["system", "code"],
                    "properties": {
                        "system": {"const": "acmg_amp_2015_criterion", "description": "2015 ACMG/AMP evidence criteria."},
                        "code": {"pattern": "^P", "description": "A pathogenic criterion."}
                    }
                }}}},
                "strength": {"const": "stand_alone", "description": "Strength that only a benign criterion can have."}
            }},
            {"required": ["rule", "strength"], "properties": {
                "rule": {"description": "A rule with a known code.", "required": ["codings"], "properties": {"codings": {"description": "Codes that include one of the direction refused here.", "contains": {
                    "required": ["system", "code"],
                    "properties": {
                        "system": {"const": "acmg_amp_2015_criterion", "description": "2015 ACMG/AMP evidence criteria."},
                        "code": {"pattern": "^B", "description": "A benign criterion."}
                    }
                }}}},
                "strength": {"const": "very_strong", "description": "Strength that only a pathogenic criterion can have."}
            }}
        ]})
    )
)]
pub struct AppliedCriterion(AppliedCriterionFields);

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct AppliedCriterionFields {
    /// Rule as the publisher names it, with its `acmg_amp_2015_criterion` code when known.
    rule: Term,
    /// Strength the publisher applied in place of the rule's own; absent when the publisher states none, never filled in.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    strength: Option<EvidenceStrength>,
}

impl AppliedCriterion {
    /// Keep a rule and its changed strength, refusing a blank strength and a pair known to contradict.
    ///
    /// An `Unknown` strength that spells a known word becomes that word, so JSON and Rust agree.
    pub fn new(rule: Term, strength: Option<EvidenceStrength>) -> Result<Self, Error> {
        let strength = match strength {
            Some(EvidenceStrength::Unknown(word)) if word.as_str().trim().is_empty() => {
                return Err(Error::CriterionPartEmpty);
            }
            Some(EvidenceStrength::Unknown(word)) => Some(word.into_string().into()),
            stated => stated,
        };
        let contradicts = rule.codings.iter().any(|coding| match coding {
            FrameworkCode::AcmgAmp2015Criterion(code) if code.is_pathogenic() => {
                strength == Some(EvidenceStrength::StandAlone)
            }
            FrameworkCode::AcmgAmp2015Criterion(_) => {
                strength == Some(EvidenceStrength::VeryStrong)
            }
            _ => false,
        });
        if contradicts {
            return Err(Error::CriterionStrengthMismatch);
        }
        Ok(Self(AppliedCriterionFields { rule, strength }))
    }

    /// Read one criterion as ClinGen's Evidence Repository writes it, such as `PM3` or `PM3_Very Strong`.
    ///
    /// After a known rule, a suffix that isn't one of ClinGen's strengths is kept as `Unknown`.
    /// When neither the rule nor the suffix is known, nothing says that the suffix is a strength,
    /// so the whole text stays the rule's label.
    pub fn parse_clingen(text: &str) -> Result<Self, Error> {
        let text = text.trim();
        if text.is_empty() || text.starts_with('_') || text.ends_with('_') {
            return Err(Error::CriterionPartEmpty);
        }
        let code = |rule| FrameworkCode::from_system_code("acmg_amp_2015_criterion", rule).ok();
        if let Some((rule, word)) = text.split_once('_')
            && let Some(code) = code(rule)
        {
            let strength = EvidenceStrength::from_clingen(word)
                .unwrap_or_else(|| EvidenceStrength::Unknown(word.into()));
            return Self::new(term(rule, Some(code))?, Some(strength));
        }
        if let Some((rule, word)) = text.rsplit_once('_')
            && let Some(strength) = EvidenceStrength::from_clingen(word)
        {
            return Self::new(term(rule, None)?, Some(strength));
        }
        Self::new(term(text, code(text))?, None)
    }

    /// Rule as the publisher names it.
    pub fn rule(&self) -> &Term {
        &self.0.rule
    }

    /// Strength the publisher applied in place of the rule's own, when stated.
    pub fn strength(&self) -> Option<&EvidenceStrength> {
        self.0.strength.as_ref()
    }
}

fn term(label: &str, code: Option<FrameworkCode>) -> Result<Term, Error> {
    let mut term = Term::new(Text::new(label)?);
    term.codings = code.into_iter().collect();
    Ok(term)
}

#[cfg(feature = "serde")]
impl TryFrom<AppliedCriterionFields> for AppliedCriterion {
    type Error = Error;

    fn try_from(fields: AppliedCriterionFields) -> Result<Self, Self::Error> {
        Self::new(fields.rule, fields.strength)
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(AppliedCriterion, AppliedCriterionFields);
