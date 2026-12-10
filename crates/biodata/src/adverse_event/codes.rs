//! FAERS codes paired with the meaning openFDA publishes for each, as seriousness flags are.
//!
//! Meanings come from openFDA's drug event field reference,
//! <https://open.fda.gov/apis/drug/event/searchable-fields/>. Every value keeps its original code,
//! and a code outside the published list keeps it with the meaning `unrecognized`.

// Declare one coded FAERS field: its closed meanings, the code and meaning pair, and the reader
// that refuses a meaning that does not match its code.
macro_rules! faers_code {
    (
        $(#[doc = $doc:literal])*
        $name:ident;
        $(#[doc = $meaning_doc:literal])*
        $meaning:ident;
        #[doc = $code_doc:literal]
        { $($(#[doc = $variant_doc:literal])* $code:literal => $variant:ident => $spelling:literal,)+ }
    ) => {
        crate::wire_enum! { described
            $(#[doc = $meaning_doc])*
            $meaning {
                $($(#[doc = $variant_doc])* $variant => $spelling,)+
                /// Any other code, including an empty string.
                Unrecognized => "unrecognized",
            }
        }

        $(#[doc = $doc])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize))]
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        pub struct $name {
            /// Meaning openFDA publishes for the code, or `unrecognized` for a code outside its list.
            meaning: $meaning,
            #[doc = $code_doc]
            code: Box<str>,
        }

        impl $name {
            /// Meaning of the published code.
            pub fn meaning(&self) -> $meaning {
                self.meaning
            }

            /// Unchanged published code.
            pub fn code(&self) -> &str {
                &self.code
            }
        }

        impl From<Box<str>> for $name {
            fn from(code: Box<str>) -> Self {
                let meaning = match code.as_ref() {
                    $($code => $meaning::$variant,)+
                    _ => $meaning::Unrecognized,
                };
                Self { meaning, code }
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                #[derive(serde::Deserialize)]
                struct Fields {
                    meaning: $meaning,
                    code: Box<str>,
                }
                let fields = crate::serde_object::deserialize::<Fields, D>(deserializer)?;
                let value = Self::from(fields.code);
                if value.meaning != fields.meaning {
                    return Err(serde::de::Error::custom(concat!(
                        stringify!($name),
                        " meaning does not match its code"
                    )));
                }
                Ok(value)
            }
        }
    };
}

faers_code! {
    /// The report-level seriousness code with its published meaning.
    FaersSerious;
    /// Meaning of FDA FAERS's report-level `serious` code.
    FaersSeriousMeaning;
    /// Original code from FDA FAERS's `serious`, including an empty or unrecognized string.
    {
        /// Code 1: the adverse event resulted in death, a life threatening condition, hospitalization, disability, congenital anomaly, or other serious condition.
        "1" => Serious => "serious",
        /// Code 2: the adverse event did not result in any of the above.
        "2" => NotSerious => "not_serious",
    }
}

faers_code! {
    /// The patient's sex code with its published meaning.
    FaersSex;
    /// Meaning of FDA FAERS's `patientsex` code.
    FaersSexMeaning;
    /// Original code from FDA FAERS's `patientsex`, including an empty or unrecognized string.
    {
        /// Code 0: Unknown.
        "0" => Unknown => "unknown",
        /// Code 1: Male.
        "1" => Male => "male",
        /// Code 2: Female.
        "2" => Female => "female",
    }
}

faers_code! {
    /// The unit code of the patient's age at onset with its published meaning.
    FaersAgeUnit;
    /// Meaning of FDA FAERS's `patientonsetageunit` code.
    FaersAgeUnitMeaning;
    /// Original code from FDA FAERS's `patientonsetageunit`, including an empty or unrecognized string.
    {
        /// Code 800: Decade.
        "800" => Decade => "decade",
        /// Code 801: Year.
        "801" => Year => "year",
        /// Code 802: Month.
        "802" => Month => "month",
        /// Code 803: Week.
        "803" => Week => "week",
        /// Code 804: Day.
        "804" => Day => "day",
        /// Code 805: Hour.
        "805" => Hour => "hour",
    }
}

faers_code! {
    /// The primary reporter's qualification code with its published meaning.
    FaersQualification;
    /// Meaning of FDA FAERS's `primarysource.qualification` code.
    FaersQualificationMeaning;
    /// Original code from FDA FAERS's `primarysource.qualification`, including an empty or unrecognized string.
    {
        /// Code 1: Physician.
        "1" => Physician => "physician",
        /// Code 2: Pharmacist.
        "2" => Pharmacist => "pharmacist",
        /// Code 3: Other health professional.
        "3" => OtherHealthProfessional => "other_health_professional",
        /// Code 4: Lawyer.
        "4" => Lawyer => "lawyer",
        /// Code 5: Consumer or non-health professional.
        "5" => Consumer => "consumer",
    }
}

faers_code! {
    /// The reporter's role code for a drug with its published meaning.
    FaersDrugRole;
    /// Meaning of FDA FAERS's `drugcharacterization` code.
    FaersDrugRoleMeaning;
    /// Original code from FDA FAERS's `drugcharacterization`, including an empty or unrecognized string.
    {
        /// Code 1: Suspect (the drug was considered by the reporter to be the cause).
        "1" => Suspect => "suspect",
        /// Code 2: Concomitant (the drug was reported as being taken along with the suspect drug).
        "2" => Concomitant => "concomitant",
        /// Code 3: Interacting (the drug was considered by the reporter to have interacted with the suspect drug).
        "3" => Interacting => "interacting",
    }
}

faers_code! {
    /// The code for the action taken with a drug, with its published meaning.
    FaersActionTaken;
    /// Meaning of FDA FAERS's `actiondrug` code.
    FaersActionTakenMeaning;
    /// Original code from FDA FAERS's `actiondrug`, including an empty or unrecognized string.
    {
        /// Code 1: Drug withdrawn.
        "1" => DrugWithdrawn => "drug_withdrawn",
        /// Code 2: Dose reduced.
        "2" => DoseReduced => "dose_reduced",
        /// Code 3: Dose increased.
        "3" => DoseIncreased => "dose_increased",
        /// Code 4: Dose not changed.
        "4" => DoseNotChanged => "dose_not_changed",
        /// Code 5: Unknown.
        "5" => Unknown => "unknown",
        /// Code 6: Not applicable.
        "6" => NotApplicable => "not_applicable",
    }
}

faers_code! {
    /// A reaction's outcome code with its published meaning.
    FaersReactionOutcome;
    /// Meaning of FDA FAERS's `reactionoutcome` code.
    FaersReactionOutcomeMeaning;
    /// Original code from FDA FAERS's `reactionoutcome`, including an empty or unrecognized string.
    {
        /// Code 1: Recovered/resolved.
        "1" => Recovered => "recovered",
        /// Code 2: Recovering/resolving.
        "2" => Recovering => "recovering",
        /// Code 3: Not recovered/not resolved.
        "3" => NotRecovered => "not_recovered",
        /// Code 4: Recovered/resolved with sequelae (consequent health issues).
        "4" => RecoveredWithSequelae => "recovered_with_sequelae",
        /// Code 5: Fatal.
        "5" => Fatal => "fatal",
        /// Code 6: Unknown.
        "6" => Unknown => "unknown",
    }
}
