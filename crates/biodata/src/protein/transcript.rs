use crate::{Error, Text, TranscriptId};

/// A versioned transcript that UniProt links to a protein isoform.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "schema",
    derive(schemars::JsonSchema),
    schemars(with = "Fields")
)]
pub struct ProteinIsoformTranscript(Fields);

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    /// Database that issued the accessions, such as RefSeq or Ensembl.
    database: Text,
    /// Transcript accession including its version.
    #[cfg_attr(feature = "schema", schemars(extend("pattern" = r"\.[0-9]+$")))]
    transcript: TranscriptId,
    /// Protein accession from the same cross-reference, when supplied.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    protein_id: Option<Text>,
}

impl ProteinIsoformTranscript {
    /// Keep both accessions together. The transcript must include its version.
    pub fn new(
        database: Text,
        transcript: TranscriptId,
        protein_id: Option<Text>,
    ) -> Result<Self, Error> {
        if transcript.accession().is_none() {
            return Err(Error::ProteinTranscriptVersionRequired);
        }
        Ok(Self(Fields {
            database,
            transcript,
            protein_id,
        }))
    }

    /// Database named by UniProt.
    pub fn database(&self) -> &Text {
        &self.0.database
    }

    /// Versioned transcript identifier.
    pub fn transcript(&self) -> TranscriptId {
        self.0.transcript
    }

    /// Protein identifier supplied alongside the transcript.
    pub fn protein_id(&self) -> Option<&Text> {
        self.0.protein_id.as_ref()
    }
}

#[cfg(feature = "serde")]
impl TryFrom<Fields> for ProteinIsoformTranscript {
    type Error = Error;
    fn try_from(fields: Fields) -> Result<Self, Error> {
        Self::new(fields.database, fields.transcript, fields.protein_id)
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(ProteinIsoformTranscript, Fields);
