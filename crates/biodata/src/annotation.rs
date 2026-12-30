//! Neutral consequence and gene extent values.
use crate::{
    Accession, AlleleKey, Attribution, FrameworkCode, GeneRef, GenomicInterval, HgvsText, Region,
    Strand, Text,
};

/// A Sequence Ontology term with the fixed `so` coding system.
///
/// Terms: https://github.com/The-Sequence-Ontology/SO-Ontologies/blob/master/Ontology_Files/so.obo
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SoTerm {
    /// Synonymous variant, SO:0001819.
    Synonymous,
    /// 3-prime UTR variant, SO:0001624.
    ThreePrimeUtr,
    /// Splice acceptor variant, SO:0001574.
    SpliceAcceptor,
    /// Splice donor variant, SO:0001575.
    SpliceDonor,
    /// Splice region variant, SO:0001630.
    SpliceRegion,
    /// Intron variant, SO:0001627.
    Intron,
    /// 5-prime UTR variant, SO:0001623.
    FivePrimeUtr,
    /// Stop gained, SO:0001587.
    StopGained,
    /// Missense variant, SO:0001583.
    Missense,
    /// Inframe deletion, SO:0001822.
    InframeDeletion,
    /// Inframe insertion, SO:0001821.
    InframeInsertion,
    /// Frameshift variant, SO:0001589.
    Frameshift,
    /// Stop lost, SO:0001578.
    StopLost,
    /// Noncoding transcript variant, SO:0001619.
    NoncodingTranscript,
    /// Start lost, SO:0002012.
    StartLost,
    /// Protein altering variant, SO:0001818.
    ProteinAltering,
    /// Stop retained variant, SO:0001567.
    StopRetained,
    /// Upstream gene variant, SO:0001631.
    UpstreamGene,
    /// Downstream gene variant, SO:0001632.
    DownstreamGene,
    /// Complex transcript variant, SO:0001577.
    ComplexTranscript,
}
impl SoTerm {
    pub(crate) const ALL: [Self; 20] = [
        Self::Synonymous,
        Self::ThreePrimeUtr,
        Self::SpliceAcceptor,
        Self::SpliceDonor,
        Self::SpliceRegion,
        Self::Intron,
        Self::FivePrimeUtr,
        Self::StopGained,
        Self::Missense,
        Self::InframeDeletion,
        Self::InframeInsertion,
        Self::Frameshift,
        Self::StopLost,
        Self::NoncodingTranscript,
        Self::StartLost,
        Self::ProteinAltering,
        Self::StopRetained,
        Self::UpstreamGene,
        Self::DownstreamGene,
        Self::ComplexTranscript,
    ];
    /// Sequence Ontology is the coding system for every value.
    pub const fn system(self) -> &'static str {
        "so"
    }
    /// Stable Sequence Ontology accession.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Synonymous => "SO:0001819",
            Self::ThreePrimeUtr => "SO:0001624",
            Self::SpliceAcceptor => "SO:0001574",
            Self::SpliceDonor => "SO:0001575",
            Self::SpliceRegion => "SO:0001630",
            Self::Intron => "SO:0001627",
            Self::FivePrimeUtr => "SO:0001623",
            Self::StopGained => "SO:0001587",
            Self::Missense => "SO:0001583",
            Self::InframeDeletion => "SO:0001822",
            Self::InframeInsertion => "SO:0001821",
            Self::Frameshift => "SO:0001589",
            Self::StopLost => "SO:0001578",
            Self::NoncodingTranscript => "SO:0001619",
            Self::StartLost => "SO:0002012",
            Self::ProteinAltering => "SO:0001818",
            Self::StopRetained => "SO:0001567",
            Self::UpstreamGene => "SO:0001631",
            Self::DownstreamGene => "SO:0001632",
            Self::ComplexTranscript => "SO:0001577",
        }
    }
}

/// A checked RefSeq, Ensembl, or LRG transcript accession.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscriptAccession(Accession);
impl TranscriptAccession {
    /// Accept only accessions whose parsed kind names a transcript.
    pub fn new(accession: Accession) -> Option<Self> {
        accession.is_transcript().then_some(Self(accession))
    }
    /// The checked source accession, including its version when supplied.
    pub const fn accession(self) -> Accession {
        self.0
    }
}

/// SO consequences observed for one genomic allele on one transcript.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consequence {
    /// Genomic allele whose consequences were observed.
    pub allele: AlleleKey,
    /// Versioned transcript whose consequence was observed.
    pub transcript: TranscriptAccession,
    terms: Vec<SoTerm>,
}

impl Consequence {
    /// Construct a deterministic set without a severity ranking.
    pub fn new(allele: AlleleKey, transcript: TranscriptAccession, mut terms: Vec<SoTerm>) -> Self {
        terms.sort_unstable();
        terms.dedup();
        Self {
            allele,
            transcript,
            terms,
        }
    }

    /// Distinct SO terms without a severity ranking.
    pub fn terms(&self) -> &[SoTerm] {
        &self.terms
    }
}

crate::serde_object::object_record! {
    /// A program and its version that computed a record.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct Program {
        /// Name of the program that computed the value, in the program's own spelling.
        pub name: Text,
        /// Version of the program that computed the value, in the program's own spelling.
        pub version: Text,
    }
}

/// Whether a program predicted a protein change, had none to name, or refused to predict one.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum ProteinState {
    /// The protein change is predicted.
    Known,
    /// There is a protein, and nobody can say what becomes of it.
    Unknown,
    /// There is no protein change to name.
    Absent,
    /// The program gives no prediction and states its own refusal code.
    Refused {
        /// Program-defined refusal code explaining why no prediction was made.
        code: Text,
    },
}

#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum ProteinStateFields {
    Known {},
    Unknown {},
    Absent {},
    Refused { code: Text },
}

#[cfg(feature = "serde")]
impl From<ProteinStateFields> for ProteinState {
    fn from(fields: ProteinStateFields) -> Self {
        match fields {
            ProteinStateFields::Known {} => Self::Known,
            ProteinStateFields::Unknown {} => Self::Unknown,
            ProteinStateFields::Absent {} => Self::Absent,
            ProteinStateFields::Refused { code } => Self::Refused { code },
        }
    }
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(ProteinState, ProteinStateFields);

/// Sequence Ontology consequences for one transcript, stated by a publisher or computed by a program.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "TranscriptConsequenceFields"))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schema",
    schemars(with = "TranscriptConsequenceFields", transform = consequence_rules)
)]
pub struct TranscriptConsequence(TranscriptConsequenceFields);

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct TranscriptConsequenceFields {
    /// Transcript accession, with its version when supplied.
    transcript: Accession,
    /// Gene reference supplied with the transcript.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    gene: Option<GeneRef>,
    /// Strand of the transcript on the reference sequence.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    strand: Option<Strand>,
    /// Distinct Sequence Ontology consequence codes; nonempty when attributed to a publisher, and possibly empty when computed by a program.
    consequences: Vec<FrameworkCode>,
    /// HGVS expression for the coding change, when stated or predicted.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    coding_hgvs: Option<HgvsText>,
    /// HGVS expression for the protein change, when stated or predicted.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    protein_hgvs: Option<HgvsText>,
    /// Whether a computing program predicted a protein change, had none to name, or refused to predict one; absent on publisher records.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    protein_state: Option<ProteinState>,
    /// Exon or intron number, total and optional end distances along the transcript.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    region: Option<Region>,
    /// Publisher and record provenance when the consequence is stated by a source; mutually exclusive with `computed_by`.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Attribution"))]
    attribution: Option<Attribution>,
    /// Program and version that computed the consequence; mutually exclusive with `attribution`.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Program"))]
    computed_by: Option<Program>,
}
impl TranscriptConsequence {
    /// Retain a nonempty set of exact SO codes for a publisher-attributed transcript consequence.
    pub fn new(
        transcript: Accession,
        gene: Option<GeneRef>,
        consequences: Vec<FrameworkCode>,
        coding_hgvs: Option<HgvsText>,
        protein_hgvs: Option<HgvsText>,
        region: Option<Region>,
        attribution: Attribution,
    ) -> Result<Self, ConsequenceError> {
        Self::try_from(TranscriptConsequenceFields {
            transcript,
            gene,
            strand: None,
            consequences,
            coding_hgvs,
            protein_hgvs,
            protein_state: None,
            region,
            attribution: Some(attribution),
            computed_by: None,
        })
    }

    /// Retain distinct exact SO codes (possibly empty) for a program-computed transcript consequence.
    pub fn computed(
        transcript: Accession,
        consequences: Vec<FrameworkCode>,
        computed_by: Program,
    ) -> Result<Self, ConsequenceError> {
        Self::try_from(TranscriptConsequenceFields {
            transcript,
            gene: None,
            strand: None,
            consequences,
            coding_hgvs: None,
            protein_hgvs: None,
            protein_state: None,
            region: None,
            attribution: None,
            computed_by: Some(computed_by),
        })
    }

    /// Set the optional gene reference.
    pub fn with_gene(mut self, gene: Option<GeneRef>) -> Self {
        self.0.gene = gene;
        self
    }

    /// Set the optional transcript strand.
    pub const fn with_strand(mut self, strand: Option<Strand>) -> Self {
        self.0.strand = strand;
        self
    }

    /// Set the optional coding HGVS expression.
    pub fn with_coding_hgvs(mut self, coding_hgvs: Option<HgvsText>) -> Self {
        self.0.coding_hgvs = coding_hgvs;
        self
    }

    /// Set the optional protein HGVS expression and protein state together, enforcing the state contract.
    pub fn with_protein(
        mut self,
        protein_hgvs: Option<HgvsText>,
        protein_state: Option<ProteinState>,
    ) -> Result<Self, ConsequenceError> {
        check_protein(
            self.0.attribution.is_some(),
            protein_hgvs.as_ref(),
            protein_state.as_ref(),
        )?;
        self.0.protein_hgvs = protein_hgvs;
        self.0.protein_state = protein_state;
        Ok(self)
    }

    /// Set the optional exon or intron region.
    pub const fn with_region(mut self, region: Option<Region>) -> Self {
        self.0.region = region;
        self
    }

    /// Versioned source transcript.
    pub const fn transcript(&self) -> Accession {
        self.0.transcript
    }

    /// Source gene identity, if stated.
    pub fn gene(&self) -> Option<&GeneRef> {
        self.0.gene.as_ref()
    }

    /// Strand of the transcript on the reference sequence, if stated.
    pub const fn strand(&self) -> Option<Strand> {
        self.0.strand
    }

    /// Source SO codings, without a severity order.
    pub fn consequences(&self) -> &[FrameworkCode] {
        &self.0.consequences
    }

    /// Coding HGVS expression, if stated or predicted.
    pub fn coding_hgvs(&self) -> Option<&HgvsText> {
        self.0.coding_hgvs.as_ref()
    }

    /// Protein HGVS expression, if stated or predicted.
    pub fn protein_hgvs(&self) -> Option<&HgvsText> {
        self.0.protein_hgvs.as_ref()
    }

    /// Computed protein prediction state, if stated.
    pub fn protein_state(&self) -> Option<&ProteinState> {
        self.0.protein_state.as_ref()
    }

    /// Exon or intron region, if stated.
    pub const fn region(&self) -> Option<Region> {
        self.0.region
    }

    /// Publisher attribution, present when the consequence was stated by a publisher.
    pub fn attribution(&self) -> Option<&Attribution> {
        self.0.attribution.as_ref()
    }

    /// Program and version, present when the consequence was computed by a program.
    pub fn computed_by(&self) -> Option<&Program> {
        self.0.computed_by.as_ref()
    }
}

fn check_protein(
    published: bool,
    protein_hgvs: Option<&HgvsText>,
    protein_state: Option<&ProteinState>,
) -> Result<(), ConsequenceError> {
    let Some(state) = protein_state else {
        return Ok(());
    };
    if published {
        return Err(ConsequenceError::ProteinState);
    }
    let valid = match state {
        ProteinState::Known => protein_hgvs.is_some(),
        ProteinState::Unknown => true,
        ProteinState::Absent | ProteinState::Refused { .. } => protein_hgvs.is_none(),
    };
    valid.then_some(()).ok_or(ConsequenceError::ProteinState)
}

/// A transcript consequence violates its source value contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsequenceError {
    /// The accession does not name a transcript.
    Transcript,
    /// No consequence was supplied for a publisher record.
    Empty,
    /// A consequence is outside Sequence Ontology.
    NotSo,
    /// The same SO code occurs twice.
    Duplicate,
    /// A consequence must carry either `attribution` or `computed_by`, never both or neither.
    Origin,
    /// A protein state is forbidden on a publisher record or disagrees with `protein_hgvs`.
    ProteinState,
}

impl ConsequenceError {
    /// Stable refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Transcript => "transcript.accession.invalid",
            Self::Empty => "consequence.list.empty",
            Self::NotSo => "consequence.so.unknown",
            Self::Duplicate => "consequence.list.duplicate",
            Self::Origin => "consequence.origin.invalid",
            Self::ProteinState => "consequence.protein_state.invalid",
        }
    }
}

impl std::fmt::Display for ConsequenceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ConsequenceError {}

impl TryFrom<TranscriptConsequenceFields> for TranscriptConsequence {
    type Error = ConsequenceError;

    fn try_from(fields: TranscriptConsequenceFields) -> Result<Self, Self::Error> {
        if TranscriptAccession::new(fields.transcript).is_none() {
            return Err(ConsequenceError::Transcript);
        }
        let published = match (fields.attribution.is_some(), fields.computed_by.is_some()) {
            (true, false) => true,
            (false, true) => false,
            (true, true) | (false, false) => return Err(ConsequenceError::Origin),
        };
        if published && fields.consequences.is_empty() {
            return Err(ConsequenceError::Empty);
        }
        if fields
            .consequences
            .iter()
            .any(|code| !matches!(code, FrameworkCode::So(crate::SoCode::Consequence(_))))
        {
            return Err(ConsequenceError::NotSo);
        }
        if fields.consequences.iter().enumerate().any(|(index, code)| {
            fields
                .consequences
                .get(..index)
                .is_some_and(|prior| prior.contains(code))
        }) {
            return Err(ConsequenceError::Duplicate);
        }
        check_protein(
            published,
            fields.protein_hgvs.as_ref(),
            fields.protein_state.as_ref(),
        )?;
        Ok(Self(fields))
    }
}

#[cfg(feature = "schema")]
fn consequence_rules(schema: &mut schemars::Schema) {
    let rules = schemars::json_schema!({"oneOf": [publisher_rule(), computed_rule()]});
    if let Some(branches) = rules.get("oneOf") {
        schema.insert("oneOf".into(), branches.clone());
    }
}

#[cfg(feature = "schema")]
fn publisher_rule() -> schemars::Schema {
    schemars::json_schema!({
        "required": ["attribution"],
        "not": {"anyOf": [
            {"required": ["computed_by"]},
            {"properties": {"consequences": {"description": "Empty list, refused on publisher records.", "type": "array", "maxItems": 0}}},
            {"required": ["protein_state"], "properties": {"protein_state": {"description": "Computed protein prediction state, forbidden on publisher records.", "type": "object"}}}
        ]}
    })
}

#[cfg(feature = "schema")]
fn computed_rule() -> schemars::Schema {
    let hgvs = schemars::json_schema!({"description": "Present protein HGVS expression.", "type": "string"});
    schemars::json_schema!({
        "required": ["computed_by"],
        "not": {"anyOf": [
            {"required": ["attribution"]},
            {
                "required": ["protein_state"],
                "properties": {"protein_state": {
                    "description": "Known state requires a predicted protein HGVS expression.",
                    "type": "object",
                    "required": ["kind"],
                    "properties": {"kind": {"description": "Selects the known protein prediction state.", "const": "known"}}
                }},
                "not": {"required": ["protein_hgvs"], "properties": {"protein_hgvs": hgvs.clone()}}
            },
            {
                "required": ["protein_state", "protein_hgvs"],
                "properties": {
                    "protein_state": {
                        "description": "Absent or refused state forbids a protein HGVS expression.",
                        "type": "object",
                        "required": ["kind"],
                        "properties": {"kind": {"description": "Selects the absent or refused protein prediction state.", "enum": ["absent", "refused"]}}
                    },
                    "protein_hgvs": hgvs
                }
            }
        ]}
    })
}

#[cfg(feature = "serde")]
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// A caller's named rule set for an NMD escape prediction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NmdRuleId(&'static str);
impl NmdRuleId {
    /// Refuse an empty rule-set identifier.
    pub const fn new(value: &'static str) -> Option<Self> {
        if value.is_empty() {
            None
        } else {
            Some(Self(value))
        }
    }
    /// Caller-supplied rule-set identifier.
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// A reason for predicting escape from nonsense-mediated decay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = crate::schema_pattern::closed_choice))]
pub enum NmdEscapeReason {
    /// Premature stop in the last exon.
    #[cfg_attr(feature = "serde", serde(rename = "last_exon"))]
    LastExon,
    /// Premature stop near the last exon junction.
    #[cfg_attr(feature = "serde", serde(rename = "near_last_junction"))]
    NearLastExonJunction,
    /// Premature stop near the coding start.
    #[cfg_attr(feature = "serde", serde(rename = "near_coding_start"))]
    NearCodingStartSite,
    /// Premature stop in a long exon.
    #[cfg_attr(feature = "serde", serde(rename = "long_exon"))]
    LongExon,
}
impl NmdEscapeReason {
    /// Stable reason code, without a threshold.
    pub const fn code(self) -> &'static str {
        match self {
            Self::LastExon => "last_exon",
            Self::NearLastExonJunction => "near_last_junction",
            Self::NearCodingStartSite => "near_coding_start",
            Self::LongExon => "long_exon",
        }
    }
}

/// A predicted NMD escape reason and the exact policy that selected it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NmdEscape {
    rule: NmdRuleId,
    reason: NmdEscapeReason,
}
impl NmdEscape {
    /// Attach caller-selected provenance to a neutral reason.
    pub const fn new(rule: NmdRuleId, reason: NmdEscapeReason) -> Self {
        Self { rule, reason }
    }
    /// The caller's policy identifier.
    pub const fn rule(self) -> NmdRuleId {
        self.rule
    }
    /// The selected reason.
    pub const fn reason(self) -> NmdEscapeReason {
        self.reason
    }
}

/// A gene's identity and genomic extent on a stated reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneExtent {
    /// Source gene identity and label.
    pub gene: GeneRef,
    /// Genomic bounds and optional strand.
    pub interval: GenomicInterval,
}

#[cfg(feature = "serde")]
crate::serde_object::object_deserialize!(TranscriptConsequence, TranscriptConsequenceFields);
