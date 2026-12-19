use crate::{Curie, Error, SourceIdentifier, Text};

crate::serde_object::object_record! {
    /// One UniProt evidence code with its optional source reference.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinEvidence {
        /// Evidence and Conclusion Ontology identifier supplied by UniProt.
        pub code: Curie,
        /// Database or publication index cited for the evidence.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub source: Option<Text>,
        /// Identifier of the cited record in that source.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub id: Option<Text>,
    }
}

crate::serde_object::object_record! {
    /// A disease named in a UniProt comment.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinDisease {
        /// Disease name given in UniProt's diseaseId field.
        pub name: Text,
        /// UniProt disease accession, such as DI-00001.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub id: Option<Text>,
        /// Short form UniProt gives for this disease.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub acronym: Option<Text>,
        /// UniProt's description of the condition.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub description: Option<Text>,
        /// External database and identifier attached to the disease.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        pub xref: Option<SourceIdentifier<Text>>,
        /// Evidence attached directly to the structured disease.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub evidence: Box<[ProteinEvidence]>,
    }
}

crate::serde_object::object_record! {
    /// One note in a UniProt disease comment.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct ProteinDiseaseNote {
        /// Complete wording of this note.
        pub text: Text,
        /// Evidence attached to this note alone.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "<[_]>::is_empty"))]
        pub evidence: Box<[ProteinEvidence]>,
    }
}

/// A UniProt disease comment containing a named disease, one or more notes, or both.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Fields", extend("anyOf" = [
    {"required":["disease"],"properties":{"disease":{"type":"object","description":"Structured condition named by UniProt."}}},
    {"required":["notes"],"properties":{"notes":{"minItems":1,"description":"At least one statement when no condition is named."}}}
])))]
pub struct ProteinDiseaseComment(Fields);

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    /// Structured condition when UniProt names one.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    disease: Option<ProteinDisease>,
    /// Statements in publisher order, each with its own evidence.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "<[_]>::is_empty")
    )]
    notes: Box<[ProteinDiseaseNote]>,
    /// Protein or isoform label that scopes the whole comment.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    molecule: Option<Text>,
}

impl ProteinDiseaseComment {
    /// Keep the comment if it supplies a disease or at least one note.
    pub fn new(
        disease: Option<ProteinDisease>,
        notes: Box<[ProteinDiseaseNote]>,
        molecule: Option<Text>,
    ) -> Result<Self, Error> {
        if disease.is_none() && notes.is_empty() {
            return Err(Error::ProteinDiseaseEmpty);
        }
        Ok(Self(Fields {
            disease,
            notes,
            molecule,
        }))
    }

    /// Named disease, if present.
    pub fn disease(&self) -> Option<&ProteinDisease> {
        self.0.disease.as_ref()
    }

    /// All notes in the order supplied.
    pub fn notes(&self) -> &[ProteinDiseaseNote] {
        &self.0.notes
    }

    /// Molecule to which UniProt applies the comment.
    pub fn molecule(&self) -> Option<&Text> {
        self.0.molecule.as_ref()
    }
}

#[cfg(feature = "serde")]
impl TryFrom<Fields> for ProteinDiseaseComment {
    type Error = Error;
    fn try_from(fields: Fields) -> Result<Self, Error> {
        Self::new(fields.disease, fields.notes, fields.molecule)
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(ProteinDiseaseComment, Fields);
