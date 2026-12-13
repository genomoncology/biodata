//! Gene-qualified protein residues and residue ranges.
use crate::{Accession, AccessionBase, GeneRef, Position1, Text};

/// A transcript spelling had no transcript accession: the text read as no accession, or as a
/// chromosome, genomic, gene or protein accession.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscriptReferenceError;
impl TranscriptReferenceError {
    /// Stable refusal code.
    pub const fn code(self) -> &'static str {
        "transcript.reference.invalid"
    }
}
impl std::fmt::Display for TranscriptReferenceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}
impl std::error::Error for TranscriptReferenceError {}

// The one checked state every transcript wrapper holds: a spelling has exactly one form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TranscriptForm {
    Versioned(Accession),
    Base(AccessionBase),
}
impl TranscriptForm {
    pub(crate) fn versioned(accession: Accession) -> Result<Self, TranscriptReferenceError> {
        if !accession.is_transcript() {
            return Err(TranscriptReferenceError);
        }
        // An LRG transcript has no version, so it keeps its base form.
        Ok(if accession.is_lrg() {
            Self::Base(accession.base())
        } else {
            Self::Versioned(accession)
        })
    }
    pub(crate) fn base(base: AccessionBase) -> Result<Self, TranscriptReferenceError> {
        if base.is_transcript() {
            Ok(Self::Base(base))
        } else {
            Err(TranscriptReferenceError)
        }
    }
    pub(crate) fn parse(text: &str) -> Result<Self, TranscriptReferenceError> {
        if let Ok(base) = text.parse::<AccessionBase>() {
            return Self::base(base);
        }
        Self::versioned(text.parse().map_err(|_| TranscriptReferenceError)?)
    }
    pub(crate) fn accession(self) -> Option<Accession> {
        match self {
            Self::Versioned(accession) => Some(accession),
            Self::Base(_) => None,
        }
    }
    pub(crate) fn without_version(self) -> AccessionBase {
        match self {
            Self::Versioned(accession) => accession.base(),
            Self::Base(base) => base,
        }
    }
}
impl std::fmt::Display for TranscriptForm {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Versioned(accession) => accession.fmt(formatter),
            Self::Base(base) => base.fmt(formatter),
        }
    }
}

// Declare a transcript wrapper over the shared checked form, with its string wire.
macro_rules! transcript_value {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name(crate::protein_site::TranscriptForm);
        impl $name {
            /// A versioned RefSeq or Ensembl transcript; an LRG transcript keeps its base form.
            /// Refuses a chromosome, genomic, gene or protein accession.
            pub fn versioned(
                accession: crate::Accession,
            ) -> Result<Self, crate::TranscriptReferenceError> {
                crate::protein_site::TranscriptForm::versioned(accession).map(Self)
            }
            /// An unversioned transcript; refuses any other accession family.
            pub fn base(base: crate::AccessionBase) -> Result<Self, crate::TranscriptReferenceError> {
                crate::protein_site::TranscriptForm::base(base).map(Self)
            }
            /// The versioned accession, present only when the source stated a version.
            pub fn accession(self) -> Option<crate::Accession> {
                self.0.accession()
            }
            /// The transcript without its version.
            pub fn without_version(self) -> crate::AccessionBase {
                self.0.without_version()
            }
        }
        impl std::str::FromStr for $name {
            type Err = crate::TranscriptReferenceError;
            fn from_str(text: &str) -> Result<Self, Self::Err> {
                crate::protein_site::TranscriptForm::parse(text).map(Self)
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(formatter)
            }
        }
        #[cfg(feature = "serde")]
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(self)
            }
        }
        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = <std::borrow::Cow<'de, str> as serde::Deserialize>::deserialize(deserializer)?;
                text.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}
pub(crate) use transcript_value;

transcript_value! {
    /// A transcript accession with its source-stated version status: versioned, or a base
    /// without a version. An LRG transcript is always a base.
    TranscriptReference
}

/// A residue or residue interval, without a variant assertion.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "ProteinSiteFields"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(!try_from, deny_unknown_fields))]
pub struct ProteinSite {
    /// Source gene identity.
    pub gene: GeneRef,
    /// Source transcript, with version status kept.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub transcript: Option<TranscriptReference>,
    /// Source protein accession.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub protein: Option<Accession>,
    /// First one-based residue.
    position: Position1,
    /// Last one-based residue, if a range.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    end: Option<Position1>,
    /// Source residue label, if stated.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub residue: Option<Text>,
}

impl ProteinSite {
    /// Refuse a residue range ending before its first residue.
    pub fn new(
        gene: GeneRef,
        transcript: Option<TranscriptReference>,
        protein: Option<Accession>,
        position: Position1,
        end: Option<Position1>,
        residue: Option<Text>,
    ) -> Result<Self, ProteinSiteError> {
        if !Self::ordered(position, end) {
            return Err(ProteinSiteError);
        }
        Ok(Self {
            gene,
            transcript,
            protein,
            position,
            end,
            residue,
        })
    }

    /// First one-based residue.
    pub fn position(&self) -> Position1 {
        self.position
    }

    /// Last one-based residue, if a range.
    pub fn end(&self) -> Option<Position1> {
        self.end
    }

    /// Change the last residue if the resulting range remains ordered.
    pub fn set_end(&mut self, end: Option<Position1>) -> Result<(), ProteinSiteError> {
        if !Self::ordered(self.position, end) {
            return Err(ProteinSiteError);
        }
        self.end = end;
        Ok(())
    }

    /// Change the first residue if the resulting range remains ordered.
    pub fn set_position(&mut self, position: Position1) -> Result<(), ProteinSiteError> {
        if !Self::ordered(position, self.end) {
            return Err(ProteinSiteError);
        }
        self.position = position;
        Ok(())
    }

    fn ordered(position: Position1, end: Option<Position1>) -> bool {
        end.is_none_or(|last| last >= position)
    }
}

/// An ordered protein site was invalid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProteinSiteError;

impl std::fmt::Display for ProteinSiteError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("protein.site.order")
    }
}

impl std::error::Error for ProteinSiteError {}

#[cfg(feature = "serde")]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
struct ProteinSiteFields {
    gene: GeneRef,
    transcript: Option<TranscriptReference>,
    protein: Option<Accession>,
    position: Position1,
    end: Option<Position1>,
    residue: Option<Text>,
}

#[cfg(feature = "serde")]
impl TryFrom<ProteinSiteFields> for ProteinSite {
    type Error = ProteinSiteError;

    fn try_from(fields: ProteinSiteFields) -> Result<Self, Self::Error> {
        Self::new(
            fields.gene,
            fields.transcript,
            fields.protein,
            fields.position,
            fields.end,
            fields.residue,
        )
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(ProteinSite, ProteinSiteFields);
