//! Object values refuse positional arrays at their public boundary.
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn refuses_array<T: DeserializeOwned + Serialize>(
    object: Value,
    order: &[&str],
) -> Result<(), serde_json::Error> {
    let parsed: T = serde_json::from_value(object.clone())?;
    let output = serde_json::to_value(parsed)?;
    assert!(output.is_object(), "object output shape");
    let array = Value::Array(
        order
            .iter()
            .map(|key| object.get(*key).cloned().unwrap_or(Value::Null))
            .collect(),
    );
    assert!(
        serde_json::from_value::<T>(array).is_err(),
        "{} must refuse positional arrays",
        std::any::type_name::<T>()
    );
    let roundtrip: T = serde_json::from_value(output.clone())?;
    assert_eq!(
        serde_json::to_value(roundtrip)?,
        output,
        "object output stays stable"
    );
    Ok(())
}

macro_rules! witness {
    ($name:ident, $ty:ty, $object:expr, [$($field:literal),*]) => {
        #[test]
        fn $name() -> Result<(), serde_json::Error> {
            refuses_array::<$ty>($object, &[$($field),*])
        }
    };
}

fn gene() -> Value {
    json!({"label":"SYNTH1"})
}
fn attribution() -> Value {
    json!({"source":"synthetic source"})
}
fn identity() -> Value {
    json!({"id":"CHEMBL1","namespace":"chembl","name":"synthetic drug","identity_level":"unknown"})
}
fn interval() -> Value {
    json!({"build":"GRCh38","chromosome":"1","span":{"start":0,"end":1}})
}

witness!(
    iscn_band,
    biodata::iscn::Band,
    json!({"region":2,"band":2,"sub":1}),
    ["region", "band", "sub"]
);
witness!(
    panel_bands,
    biodata::PanelBands,
    json!({"chromosome":"x","first":{"arm":"p"},"last":{"arm":"q"}}),
    ["chromosome", "first", "last"]
);
witness!(
    panel_stretch,
    biodata::PanelStretch,
    json!({"gene":gene(),"transcript":"not_stated","first":2,"last":4}),
    ["gene", "transcript", "first", "last"]
);
witness!(
    panel_target,
    biodata::PanelTarget,
    json!({"change":"whole_sample_score","subject":{"score":"tumor_mutational_burden"},"method":"not_stated","detection_limit":"not_stated"}),
    ["change", "subject", "method", "detection_limit"]
);
witness!(
    panel_use,
    biodata::PanelUse,
    json!({"from":"not_stated","until":"not_stated"}),
    ["from", "until"]
);
witness!(
    panel_version,
    biodata::PanelVersion,
    json!({"laboratory":"Example Laboratory","name":"Example Panel","version":"not_stated",
        "in_use":{"from":"not_stated","until":"not_stated"},"samples":"not_stated",
        "source":{"document":"Example gene list","checked":"not_stated"},"targets":"no_fixed_list"}),
    [
        "laboratory",
        "name",
        "version",
        "in_use",
        "samples",
        "source",
        "targets"
    ]
);
witness!(
    protein_disease_comment,
    biodata::ProteinDiseaseComment,
    json!({"notes":[{"text":"synthetic"}]}),
    ["disease", "notes", "molecule"]
);
witness!(
    protein_isoform_transcript,
    biodata::ProteinIsoformTranscript,
    json!({"database":"RefSeq","transcript":"NM_123456.1"}),
    ["database", "transcript", "protein_id"]
);
witness!(
    span,
    biodata::Span0,
    json!({"start":0,"end":1}),
    ["start", "end"]
);
witness!(
    bound,
    biodata::Bound,
    json!({"min":0,"max":1}),
    ["min", "max"]
);
witness!(
    uncertain_span,
    biodata::UncertainSpan0,
    json!({"start":{"min":0,"max":0},"end":{"min":1,"max":1},"start_approximate":true,"end_approximate":true}),
    ["start", "end", "start_approximate", "end_approximate"]
);
witness!(
    symbol_gene,
    biodata::GeneRef,
    gene(),
    ["hgnc_id", "ncbi_gene_id", "ensembl_gene_id", "label"]
);
witness!(
    source_gene,
    biodata::SourceGeneRef,
    gene(),
    ["hgnc_id", "ncbi_gene_id", "ensembl_gene_id", "label"]
);
witness!(
    mane,
    biodata::Mane,
    json!({"status":"select","refseq":"NM_000001.1","ensembl":"ENST00000000001.1"}),
    ["status", "refseq", "ensembl"]
);
witness!(
    region,
    biodata::Region,
    json!({"kind":"exon","number":1,"total":2,"bases_to_start":0,"bases_to_end":1}),
    ["kind", "number", "total", "bases_to_start", "bases_to_end"]
);
witness!(
    representation,
    biodata::Representation,
    json!({"source":"synthetic text","expression":{"syntax":"hgvs.c","value":"NM_000001.1:c.1A>G"},"build":null,"allele":null,"assembly":"NCBI36"}),
    ["source", "expression", "build", "assembly", "allele"]
);
witness!(
    protein_site,
    biodata::ProteinSite,
    json!({"gene":gene(),"position":1}),
    [
        "gene",
        "transcript",
        "protein",
        "position",
        "end",
        "residue"
    ]
);
witness!(
    coordinates,
    biodata::TrialCoordinates,
    json!({"latitude":1.0,"longitude":2.0}),
    ["latitude", "longitude"]
);
witness!(
    allele,
    biodata::Allele,
    json!({"location":{"sequence":"NC_000001.11","span":{"start":0,"end":1}},"reference":"A","alternate":"T"}),
    ["location", "reference", "alternate"]
);
witness!(
    expression,
    biodata::Expression,
    json!({"syntax":"hgvs.c","value":"NM_000001.1:c.1A>G"}),
    ["syntax", "value", "syntax_version"]
);
witness!(
    scientific_p_value,
    biodata::ScientificPValue,
    json!({"mantissa":"1","exponent":-2}),
    ["mantissa", "exponent"]
);
witness!(
    profile_expression,
    biodata::ProfileExpression,
    json!({"source":"#VID1","tree":{"operator":"member","record":"civic:1"}}),
    ["source", "tree"]
);
witness!(
    consequence,
    biodata::TranscriptConsequence,
    json!({"transcript":"NM_000001.1","consequences":[{"system":"so","code":"SO:0001583"}],"attribution":attribution()}),
    [
        "transcript",
        "gene",
        "strand",
        "consequences",
        "coding_hgvs",
        "protein_hgvs",
        "protein_state",
        "region",
        "attribution",
        "computed_by"
    ]
);
witness!(
    interaction,
    biodata::DrugInteractionClaim,
    json!({"anchor":identity(),"partner":{"id":"CHEMBL2","namespace":"chembl","name":"synthetic partner","identity_level":"unknown"},"attribution":attribution(),"additional_attributions":[]}),
    [
        "anchor",
        "partner",
        "level",
        "attribution",
        "additional_attributions"
    ]
);
witness!(
    target_relation,
    biodata::DrugTargetRelation,
    json!({"drug":identity(),"target":gene(),"native_target":{"namespace":"chembl","id":"CHEMBL3"},"references":[],"attribution":attribution()}),
    [
        "drug",
        "target",
        "native_target",
        "relation",
        "mechanism",
        "references",
        "attribution"
    ]
);
witness!(
    population,
    biodata::PopulationFrequency,
    json!({"subject":{"level":"protein","gene":gene(),"label":"p.A1T"},"build":"GRCh38","dataset":"synthetic dataset","dataset_version":"1","filters":[],"attribution":attribution()}),
    [
        "subject",
        "build",
        "dataset",
        "dataset_version",
        "data_type",
        "ancestry_group",
        "sex",
        "subset",
        "allele_count",
        "allele_number",
        "allele_frequency",
        "homozygote_count",
        "hemizygote_count",
        "faf95",
        "filters",
        "genotype_filter",
        "grpmax_group",
        "heterozygote_count",
        "homoplasmic_count",
        "heteroplasmic_count",
        "homoplasmic_frequency",
        "heteroplasmic_frequency",
        "attribution"
    ]
);
witness!(
    gene_subject,
    biodata::Subject,
    json!({"level":"gene","label":"SYNTH1"}),
    [
        "level",
        "hgnc_id",
        "ncbi_gene_id",
        "ensembl_gene_id",
        "label"
    ]
);
witness!(
    region_subject,
    biodata::Subject,
    json!({"level":"region","interval":interval(),"label":"synthetic region"}),
    ["level", "interval", "label", "record"]
);

fn method_relation() -> Value {
    json!({"kind":"method","relation":{"test_id":"GTR000000001.1","list":"methods","index":0,"value":"synthetic method"}})
}
witness!(
    coding,
    biodata::FrameworkCode,
    json!({"system":"so","code":"SO:0001583"}),
    ["system", "code"]
);
witness!(
    pathway_id,
    biodata::PathwayId,
    json!({"namespace":"wikipathways","id":"WP1"}),
    ["namespace", "id"]
);
witness!(
    gtr_relation,
    biodata::GtrTestRelation,
    method_relation(),
    ["kind", "relation"]
);
witness!(
    vcf_site,
    biodata::vcf::Site,
    json!({"chromosome":"chr1","position":1,"reference":"A","alternates":["T","*"]}),
    ["chromosome", "position", "id", "reference", "alternates"]
);
witness!(
    diagnostic_record,
    biodata::DiagnosticRecord,
    json!({"kind":"gtr_test_relation","record":method_relation()}),
    ["kind", "record"]
);

// A binary format can present a record as a sequence. Keep that derived reader
// without adding a second serialization library just for the input witness.
struct BinaryRecord(Value);
impl<'de> serde::Deserializer<'de> for BinaryRecord {
    type Error = serde_json::Error;
    fn is_human_readable(&self) -> bool {
        false
    }
    fn deserialize_any<V: serde::de::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        serde::Deserializer::deserialize_any(self.0, visitor)
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes
        byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct
        map struct enum identifier ignored_any
    }
}

fn plain_record<T: DeserializeOwned + Serialize>(
    object: Value,
    order: &[&str],
) -> Result<(), serde_json::Error> {
    let parsed: T = serde_json::from_value(object.clone())?;
    let output = serde_json::to_value(parsed)?;
    let array = Value::Array(
        order
            .iter()
            .map(|key| object.get(*key).cloned().unwrap_or(Value::Null))
            .collect(),
    );
    let binary: T = serde::Deserialize::deserialize(BinaryRecord(array))?;
    assert_eq!(
        serde_json::to_value(binary)?,
        output,
        "binary field positions stay stable"
    );
    refuses_array::<T>(object, order)
}

// A flattened record keeps its fields in a map even in non-human-readable formats.
fn flattened_record<T: DeserializeOwned + Serialize>(
    object: Value,
    order: &[&str],
) -> Result<(), serde_json::Error> {
    let parsed: T = serde::Deserialize::deserialize(BinaryRecord(object.clone()))?;
    assert_eq!(
        serde_json::to_value(parsed)?,
        object,
        "flattened binary map is stable"
    );
    refuses_array::<T>(object, order)
}

// Count declarations from the source, including records that bypass the macro.
// Adding either kind without a witness must fail this walk.
#[expect(
    clippy::disallowed_methods,
    reason = "This test reads the source tree to detect records without witnesses"
)]
fn source_plain_records(
    folder: &std::path::Path,
) -> std::io::Result<std::collections::BTreeMap<String, bool>> {
    let mut records = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            records.extend(source_plain_records(&path)?);
            continue;
        }
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(path)?;
        let mut attributes = String::new();
        let mut depth = 0_i32;
        let mut quoted = false;
        let mut escaped = false;
        let mut shared = false;
        for line in source.lines().map(str::trim) {
            if line.starts_with("crate::serde_object::object_record!") {
                shared = true;
            }
            if depth > 0 || line.starts_with("#[") {
                attributes.push_str(line);
                for character in line.chars() {
                    if escaped {
                        escaped = false;
                        continue;
                    }
                    if quoted && character == '\\' {
                        escaped = true;
                        continue;
                    }
                    if character == '"' {
                        quoted = !quoted;
                    }
                    if !quoted {
                        if character == '[' {
                            depth += 1;
                        }
                        if character == ']' {
                            depth -= 1;
                        }
                    }
                }
                continue;
            }
            if let Some(declaration) = line.strip_prefix("pub struct ") {
                if declaration.contains('{')
                    && (shared
                        || (attributes.contains("Deserialize") && !attributes.contains("from =")))
                {
                    let name = declaration
                        .split(['<', ' ', '{'])
                        .next()
                        .unwrap_or(declaration);
                    assert!(
                        records.insert(name.to_owned(), shared).is_none(),
                        "duplicate record {name}"
                    );
                }
                shared = false;
            }
            if !line.starts_with("///") && !line.is_empty() {
                attributes.clear();
            }
        }
    }
    Ok(records)
}

macro_rules! plain_records {
    (@check $ty:ty, $object:expr, $order:expr) => {
        plain_record::<$ty>($object, $order)
    };
    (@check $ty:ty, $object:expr, $order:expr, $check:ident) => {
        $check::<$ty>($object, $order)
    };
    ($($name:ident => $ty:ty, $object:expr, [$($field:literal),*] $(, $check:ident)?;)*) => {
        #[test]
        fn every_plain_record_requires_an_object() -> Result<(), Box<dyn std::error::Error>> {
            let source = source_plain_records(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))?;
            let witnesses: std::collections::BTreeSet<_> = [$(stringify!($name).to_owned()),*].into_iter().collect();
            assert_eq!(source.keys().cloned().collect::<std::collections::BTreeSet<_>>(), witnesses,
                "every source record needs an object/array witness");
            let mut failures = Vec::new();
            $(if let Err(error) = plain_records!(@check $ty, $object, &[$($field),*] $(, $check)?) {
                failures.push(format!("{}: {error}", stringify!($name)));
            })*
            assert!(failures.is_empty(), "invalid synthetic witnesses: {failures:?}");
            assert!(source.values().all(|shared| *shared), "every plain record must use the shared declaration");
            Ok(())
        }
    };
}

// Synthetic source-shaped objects; no fixture comes from a patient or publication.
plain_records! {
    AbstractPart => biodata::AbstractPart, json!({"label": "Synthetic label", "text": "Synthetic abstract"}), ["label", "text"];
    AdverseEventReportSummary => biodata::AdverseEventReportSummary, json!({"id":"000001","version":null,"serious":null,"event_type":null,"first_received":null}), ["id", "version", "serious", "event_type", "first_received"];
    AlleleKey => biodata::AlleleKey, json!({"build":"GRCh38","allele":{"location":{"sequence":"NC_000001.11","span":{"start":0,"end":1}},"reference":"A","alternate":"T"}}), ["build", "allele"];
    AlphaGenomeBiosample => biodata::AlphaGenomeBiosample, json!({"type":null,"unlisted_type":99,"name":"synthetic sample","stage":null}), ["type", "unlisted_type", "name", "stage"];
    AlphaGenomeGene => biodata::AlphaGenomeGene, json!({"gene_id":"ENSG00000000001","name":null,"strand":null,"unlisted_strand":7,"type":null,"junction_start":null,"junction_end":null}), ["gene_id", "name", "strand", "unlisted_strand", "type", "junction_start", "junction_end"];
    AlphaGenomeOntology => biodata::AlphaGenomeOntology, json!({"namespace":"ONTOLOGY_TYPE_CL","id":1}), ["namespace", "id"];
    AlphaGenomeTrack => biodata::AlphaGenomeTrack, json!({"name":"synthetic track","strand":"STRAND_POSITIVE","unlisted_strand":null,"ontology_term":{"namespace":"ONTOLOGY_TYPE_UBERON","id":1},"unlisted_ontology_namespace":null,"unlisted_ontology_id":null,"biosample":{"type":"BIOSAMPLE_TYPE_TISSUE","unlisted_type":null,"name":"synthetic sample","stage":null},"assay":null,"histone_mark_code":null,"transcription_factor_code":null,"gtex_tissue":null,"data_source":null,"endedness":null,"unlisted_endedness":null,"genetically_modified":null,"nonzero_mean":0.5}), ["name", "strand", "unlisted_strand", "ontology_term", "unlisted_ontology_namespace", "unlisted_ontology_id", "biosample", "assay", "histone_mark_code", "transcription_factor_code", "gtex_tissue", "data_source", "endedness", "unlisted_endedness", "genetically_modified", "nonzero_mean"];
    AlphaGenomeValue => biodata::AlphaGenomeValue, json!({"tensor_index":[0,0,0],"value":{"kind":"nan"},"track":{"name":"synthetic track","strand":"STRAND_POSITIVE","unlisted_strand":null,"ontology_term":{"namespace":"ONTOLOGY_TYPE_UBERON","id":1},"unlisted_ontology_namespace":null,"unlisted_ontology_id":null,"biosample":{"type":"BIOSAMPLE_TYPE_TISSUE","unlisted_type":null,"name":"synthetic sample","stage":null},"assay":null,"histone_mark_code":null,"transcription_factor_code":null,"gtex_tissue":null,"data_source":null,"endedness":null,"unlisted_endedness":null,"genetically_modified":null,"nonzero_mean":0.5},"gene":{"gene_id":"ENSG00000000001","name":null,"strand":null,"unlisted_strand":7,"type":null,"junction_start":null,"junction_end":null}}), ["tensor_index", "value", "track", "gene"];
    AnnotatedEntity => biodata::AnnotatedEntity, json!({"kind":"gene","name":null,"count":1,"entrez_id":null,"mesh":null,"identifier":null,"hgvs":null,"rsid":null}), ["kind", "name", "count", "entrez_id", "mesh", "identifier", "hgvs", "rsid"];
    Article => biodata::Article, json!({"pmid": "1", "authors": [],"unlisted_types":["synthetic publication type"]}), ["europepmc_id", "pmid", "doi", "pmcid", "semantic_scholar_id", "title", "book_title", "bookshelf_url", "journal", "date", "electronic_date", "types", "unlisted_types", "corrections", "authors", "abstract_parts"], flattened_record;
    ArticleCitation => biodata::ArticleCitation, json!({"pmid": "1", "author_count": 0, "types": [], "types_unknown": false,"unlisted_types":["synthetic publication type"]}), ["pmid", "doi", "pmcid", "europepmc_id", "title", "journal", "date", "electronic_date", "types", "unlisted_types", "types_unknown", "first_author", "first_author_id", "author_count"];
    ArticleAccess => biodata::ArticleAccess, json!({"open_access":null,"license":null}), ["open_access", "license"];
    ArticleBodyBlock => biodata::ArticleBodyBlock, json!({"plain":"synthetic text","markdown":"synthetic *text*","references":[],"paragraphs":[]}), ["plain", "markdown", "references", "paragraphs"];
    ArticleBodyContext => biodata::ArticleBodyContext, json!({"heading_path":[],"table_heading":null}), ["heading_path", "table_heading"];
    ArticleBodyExcerpt => biodata::ArticleBodyExcerpt, json!({"markdown":"synthetic text","heading_path":[]}), ["markdown", "heading_path"];
    ArticleBodyPart => biodata::ArticleBodyPart, json!({"title":null,"kind":"section"}), ["title", "kind"];
    ArticleCitationCounts => biodata::ArticleCitationCounts, json!({"cited_by":null,"cited_by_clinical":null,"references":null,"rcr":null}), ["cited_by", "cited_by_clinical", "references", "rcr"];
    ArticleFrontMatter => biodata::ArticleFrontMatter, json!({"title":null,"identifiers":[]}), ["title", "identifiers"];
    ArticleIndexing => biodata::ArticleIndexing, json!({"mesh":[],"keywords":[],"affiliations":[],"orcids":[]}), ["mesh", "keywords", "affiliations", "orcids"];
    ArticleParagraph => biodata::ArticleParagraph, json!({"markdown":"","references":[]}), ["markdown", "references"];
    ArticleReference => biodata::ArticleReference, json!({"id":"synthetic-ref1","pmid":null,"doi":null}), ["id", "pmid", "doi"];
    ArticleSentence => biodata::ArticleSentence, json!({"license":null,"section":null,"text":null}), ["license", "section", "text"];
    ArticleTldr => biodata::ArticleTldr, json!({"text":null,"model":null,"machine_written":true,"cited_by":null,"influential_cited_by":null}), ["text", "model", "machine_written", "cited_by", "influential_cited_by"];
    AssertionAssessment => biodata::AssertionAssessment, json!({"criterion":null,"criterion_id":null,"criterion_iri":null,"default_strength":null,"default_strength_id":null,"default_strength_iri":null,"outcome":null,"outcome_id":null,"outcome_iri":null}), ["criterion", "criterion_id", "criterion_iri", "default_strength", "default_strength_id", "default_strength_iri", "outcome", "outcome_id", "outcome_iri"];
    AssertionCondition => biodata::AssertionCondition, json!({"database":null,"accession":null,"id":null,"label":null}), ["database", "accession", "id", "label"];
    AssertionConditionRelationship => biodata::AssertionConditionRelationship, json!({"relationship_type":null,"source_conditions":[],"related_conditions":[]}), ["relationship_type", "source_conditions", "related_conditions"];
    AssertionObservation => biodata::AssertionObservation, json!({"origin":"germline","species":null,"affected_status":null,"method":null}), ["origin", "species", "affected_status", "method"];
    AssertionDetail => biodata::AssertionDetail, json!({"impact_assertion_type":null,"impact_clinical_significance":null,"impact_therapies":null,"comments":[],"methods":[],"conditions":[],"conditions_missing":false,"condition_relationships":[],"observations":[],"references":[],"summary":null,"unmet_criteria":[],"met_criteria":[],"gene_context":null,"published":null,"approved":null,"document":null,"versions":[]}), ["impact_assertion_type", "impact_clinical_significance", "impact_therapies", "comments", "methods", "conditions", "conditions_missing", "condition_relationships", "observations", "references", "summary", "unmet_criteria", "met_criteria", "gene_context", "published", "approved", "document", "versions"];
    AssertionDocument => biodata::AssertionDocument, json!({"uuid":"synthetic text","native_id":"synthetic text","document_type":"synthetic text","outcome_id":null,"outcome_iri":null,"assessments":[]}), ["uuid", "native_id", "document_type", "outcome_id", "outcome_iri", "assessments"];
    Attribution => biodata::Attribution, json!({"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}), ["approved", "published", "source", "record", "version", "release", "submitter", "evaluated", "url"];
    AuthorByline => biodata::AuthorByline, json!({"id":null,"name":null}), ["id", "name"];
    AuthorCard => biodata::AuthorCard, json!({"header":{"id":"semantic-scholar:1","name":null,"affiliations":null,"counts":null},"url":null}), ["header", "url"];
    AuthorCounts => biodata::AuthorCounts, json!({"scope":"provider_record","paper_count":null,"citation_count":null,"h_index":null}), ["scope", "paper_count", "citation_count", "h_index"];
    AuthorHeader => biodata::AuthorHeader, json!({"id":"semantic-scholar:1","name":null,"affiliations":null,"counts":null}), ["id", "name", "affiliations", "counts"];
    AuthorPaperAccess => biodata::AuthorPaperAccess, json!({"url":null,"status":null,"license":null,"disclaimer":null}), ["url", "status", "license", "disclaimer"];
    AuthorPaperDetail => biodata::AuthorPaperDetail, json!({"header":{"paper_id":"0000000000000000000000000000000000000000","pmid":null,"pmcid":null,"doi":null,"external_ids":[],"title":null,"year":null,"venue":null},"abstract_text":null,"publication_date":null,"reference_count":null,"citation_count":null,"influential_citation_count":null,"is_open_access":null,"open_access_pdf":null,"fields_of_study":null,"publication_types":null,"authors":null}), ["header", "abstract_text", "publication_date", "reference_count", "citation_count", "influential_citation_count", "is_open_access", "open_access_pdf", "fields_of_study", "publication_types", "authors"];
    AuthorPaperExternalId => biodata::AuthorPaperExternalId, json!({"namespace":"synthetic text","id":"synthetic:1"}), ["namespace", "id"];
    AuthorPaperHeader => biodata::AuthorPaperHeader, json!({"paper_id":"0000000000000000000000000000000000000000","pmid":null,"pmcid":null,"doi":null,"external_ids":[],"title":null,"year":null,"venue":null}), ["paper_id", "pmid", "pmcid", "doi", "external_ids", "title", "year", "venue"];
    AuthorizationDate => biodata::AuthorizationDate, json!({"role":"synthetic text","date":"2026-01-01"}), ["role", "date"];
    AuthorizationDateRole => biodata::AuthorizationDateRole, json!({"role":"synthetic text","label":null,"procedure":null}), ["role", "label", "procedure"];
    AuthorizationEvent => biodata::AuthorizationEvent, json!({"record":"CHEMBL1","product_number":null,"jurisdiction":null,"status":null,"kind":null,"dates":[],"indication":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["record", "product_number", "jurisdiction", "status", "kind", "dates", "indication", "attribution"];
    CancerPtpm => biodata::CancerPtpm, json!({"tissue":"synthetic cancer","ptpm":{"value":1.5,"unit":"pTPM"}}), ["tissue", "ptpm"];
    CellLineChemblRecord => biodata::CellLineChemblRecord, json!({"id":"CHEMBL1","cell_id":{"namespace":"ChEMBL","id":1},"cellosaurus_id":"CVCL_0001","name":null,"description":null,"organism":null,"taxon":null,"tissue":null,"clo":null,"efo":null}), ["id", "cell_id", "cellosaurus_id", "name", "description", "organism", "taxon", "tissue", "clo", "efo"];
    CitationClassification => biodata::CitationClassification, json!({"intents":null,"unlisted_intents":[],"influential":null}), ["intents", "unlisted_intents", "influential"];
    CellLineEntryDates => biodata::CellLineEntryDates, json!({"created":null,"updated":null,"version":null}), ["created", "updated", "version"];
    CellLineGene => biodata::CellLineGene, json!({"reference":{"namespace":"synthetic text","id":"synthetic text","label":null,"url":null,"category":null,"iri":null,"discontinued":null},"hgnc":null}), ["reference", "hgnc"];
    CellLineIdentity => biodata::CellLineIdentity, json!({"accession":"CVCL_0001","name":"synthetic text","category":"synthetic text","species":[],"diseases":[],"age":null,"sex":null}), ["accession", "name", "category", "species", "diseases", "age", "sex"];
    CellLineName => biodata::CellLineName, json!({"kind":"synthetic text","value":"synthetic text"}), ["kind", "value"];
    CellLineProvenance => biodata::CellLineProvenance, json!({"reference":null,"institution":null,"value":null,"xref":null}), ["reference", "institution", "value", "xref"];
    CellLineReference => biodata::CellLineReference, json!({"resource_internal_ref":"synthetic text"}), ["resource_internal_ref"];
    CellLineVariation => biodata::CellLineVariation, json!({"variation_type":null,"mutation_type":null,"description":null,"note":null,"zygosity":null,"genes":[],"references":[],"provenance":[]}), ["variation_type", "mutation_type", "description", "note", "zygosity", "genes", "references", "provenance"];
    CellLineWarning => biodata::CellLineWarning, json!({"scope":"synthetic text","text":"synthetic text"}), ["scope", "text"];
    CellLineXref => biodata::CellLineXref, json!({"namespace":"synthetic text","id":"synthetic text","label":null,"url":null,"category":null,"iri":null,"discontinued":null}), ["namespace", "id", "label", "url", "category", "iri", "discontinued"];
    CivicCommonStatement => biodata::CivicCommonStatement, json!({"subject":{"level":"gene","label":"SYNTH1"},"proposition":"pathogenicity","classification":{"label":"synthetic text"},"attribution":{"source":"synthetic text"},"therapy_interaction_type":"COMBINATION"}), ["method", "mode_of_inheritance", "criteria_not_met", "status", "subject", "proposition", "predicate", "direction", "classification", "strength", "condition", "therapies", "allele_origin", "gene_context", "criteria", "citations", "attribution", "therapy_interaction_type"], flattened_record;
    CivicGene => biodata::CivicGene, json!({"id":{"namespace":"unknown","id":1},"variant_count":null,"url":null,"description":null}), ["id", "variant_count", "url", "description"];
    CivicMember => biodata::CivicMember, json!({"record":{"namespace":"unknown","id":"1","url":null},"label":null,"feature":null,"feature_record":null,"feature_type":null,"ncit_id":null,"iscn_name":null,"hgvs_descriptions":[],"subject":null,"reference_build":null}), ["record", "label", "feature", "feature_record", "feature_type", "ncit_id", "iscn_name", "hgvs_descriptions", "subject", "reference_build"];
    CivicNativeClaim => biodata::CivicNativeClaim, json!({"classification":null,"strength":null,"condition":null,"therapies":[],"allele_origin":null,"citations":[],"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["classification", "strength", "condition", "therapies", "allele_origin", "citations", "attribution"];
    CivicProfile => biodata::CivicProfile, json!({"record":{"namespace":"unknown","id":"1","url":null},"label":null,"raw_name":null,"subject":null,"compound":null,"members":[]}), ["record", "label", "raw_name", "subject", "compound", "members"];
    CivicProfileName => biodata::CivicProfileName, json!({"id":"1","label":null,"compound":null}), ["id", "label", "compound"];
    CivicStatement => biodata::CivicStatement, json!({"statement_unmapped":true,"statement":null,"native":null,"record":{"namespace":"unknown","id":"1","url":null},"references":[],"kind":null,"status":null,"direction":null,"significance":null,"amp_level":null,"therapy_interaction_type":null}), ["statement_unmapped", "statement", "native", "record", "references", "kind", "status", "direction", "significance", "amp_level", "therapy_interaction_type"];
    CivicTherapy => biodata::CivicTherapy, json!({"id":null,"label":null}), ["id", "label"];
    ClinGenActionabilityPair => biodata::ClinGenActionabilityPair, json!({"outcome":"synthetic text","intervention":"synthetic text","severity":"2","likelihood":"2C","nature_of_intervention":"2","effectiveness":"2B","overall":"8CB"}), ["outcome", "intervention", "severity", "likelihood", "nature_of_intervention", "effectiveness", "overall"];
    ClinGenActionabilityRow => biodata::ClinGenActionabilityRow, json!({"disease":"synthetic condition","status":"synthetic text","early_rule_out":"synthetic text","report_url":"https://example.org/report/1","pair":null}), ["disease", "status", "early_rule_out", "report_url", "pair"];
    ClinGenDosage => biodata::ClinGenDosage, json!({"haploinsufficiency":null,"triplosensitivity":null,"dosage_date":null}), ["haploinsufficiency", "triplosensitivity", "dosage_date"];
    ClinGenGeneDosage => biodata::ClinGenGeneDosage, json!({"score":null,"pmids":[]}), ["score", "pmids"];
    ClinGenRegion => biodata::ClinGenRegion, json!({"id":"ISCA-00001","name":null,"cytoband":null,"location":null,"haploinsufficiency":null,"triplosensitivity":null,"date":null}), ["id", "name", "cytoband", "location", "haploinsufficiency", "triplosensitivity", "date"];
    ClinGenRegionDosage => biodata::ClinGenRegionDosage, json!({"score":0,"description":null,"pmids":[],"disease_id":null}), ["score", "description", "pmids", "disease_id"];
    ClinGenValidity => biodata::ClinGenValidity, json!({"disease":null,"mondo_id":"MONDO:0000001","mode_of_inheritance":{"label":"synthetic text","codings":[]},"sop":null,"classification":null,"classification_date":null,"expert_panel":null,"report_url":null}), ["disease", "mondo_id", "mode_of_inheritance", "sop", "classification", "classification_date", "expert_panel", "report_url"];
    ClinvarHaplotype => biodata::ClinvarHaplotype, json!({"kind":"Haplotype","id":"clinvar:1","accession":"VCV000000001","version":"synthetic text","number_of_chromosomes":"synthetic text","members":[]}), ["kind", "id", "accession", "version", "number_of_chromosomes", "members"];
    ClinvarHaplotypeMember => biodata::ClinvarHaplotypeMember, json!({"id":"clinvar:1","allele_id":"1"}), ["id", "allele_id"];
    ClinvarIncluded => biodata::ClinvarIncluded, json!({"record":"VCV000000001","version":null,"included_in":[]}), ["record", "version", "included_in"];
    ClinvarSummaryClassification => biodata::ClinvarSummaryClassification, json!({"domain":"germline","classification":"synthetic"}), ["domain","classification","review_status","evaluated"];
    ClinvarVariationTitle => biodata::ClinvarVariationTitle, json!({"label":null,"classifications":[]}), ["label","classifications"];
    CohortObservation => biodata::CohortObservation, json!({"subject":{"level":"protein","gene":{"label":"SYNTH1"},"label":"p.A1T"},"dataset":"synthetic text","dataset_version":null,"unit":"samples","sample_count":1,"profiled_sample_count":null,"cohort_sample_count":null,"by_condition":[],"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["subject", "dataset", "dataset_version", "unit", "sample_count", "profiled_sample_count", "cohort_sample_count", "by_condition", "attribution"];
    CompanionBiomarkerText => biodata::CompanionBiomarkerText, json!({"biomarker":null,"biomarker_details":null}), ["biomarker", "biomarker_details"];
    CompanionGroupCells => biodata::CompanionGroupCells, json!({"Diagnostic Name\n(Manufacturer)":{"text":"synthetic text","links":[]},"Indication(s) - Sample Type":{"text":"synthetic text","links":[]},"PMA (Approval Date)":{"text":"synthetic text","links":[]},"Device Indication for a Specific Group of Oncology Therapeutic Products and Trade Name (Generic) – NDA/BLA":{"text":"synthetic text","links":[]}}), ["Diagnostic Name\n(Manufacturer)", "Indication(s) - Sample Type", "PMA (Approval Date)", "Device Indication for a Specific Group of Oncology Therapeutic Products and Trade Name (Generic) – NDA/BLA"];
    CompanionIndividualCells => biodata::CompanionIndividualCells, json!({"Diagnostic Name (Manufacturer)":{"text":"synthetic text","links":[]},"Indication - Sample Type":{"text":"synthetic text","links":[]},"Drug Trade Name (Generic) NDA / BLA":{"text":"synthetic text","links":[]},"Biomarker(s)":{"text":"synthetic text","links":[]},"Biomarker(s) (Details)":{"text":"synthetic text","links":[]},"PMA / 510(k) /\n513(f)(2) / HDE (Approval / Clearance / Grant Date)":{"text":"synthetic text","links":[]}}), ["Diagnostic Name (Manufacturer)", "Indication - Sample Type", "Drug Trade Name (Generic) NDA / BLA", "Biomarker(s)", "Biomarker(s) (Details)", "PMA / 510(k) /\n513(f)(2) / HDE (Approval / Clearance / Grant Date)"];
    CompanionRowLinks => biodata::CompanionRowLinks, json!({"diagnostic":[],"indication":[],"device":[],"drug":[],"biomarker":[],"biomarker_details":[]}), ["diagnostic", "indication", "device", "drug", "biomarker", "biomarker_details"];
    CompanionRowText => biodata::CompanionRowText, json!({"row_date":null,"diagnostic":null,"indication":null,"device":null,"drug":null}), ["row_date", "diagnostic", "indication", "device", "drug"];
    SourceConcept => biodata::SourceConcept, json!({"id":null,"label":"synthetic text"}), ["id", "label"];
    ConditionCount => biodata::ConditionCount, json!({"condition":{"id":null,"label":"synthetic text"},"count":1,"profiled_sample_count":null}), ["condition", "count", "profiled_sample_count"];
    Constraint => biodata::Constraint, json!({"pli":null,"loeuf":null,"oe_lof":null,"obs_lof":null,"exp_lof":null,"mis_z":null,"syn_z":null,"flags":[],"transcript":"NM_000001","version":"synthetic text"}), ["pli", "loeuf", "oe_lof", "obs_lof", "exp_lof", "mis_z", "syn_z", "flags", "transcript", "version"];
    CopyNumberChange => biodata::CopyNumberChange, json!({"location":{"sequence":"NC_000001.11","span":{"start":{"min":0,"max":0},"end":{"min":1,"max":1}}},"copy_change":"loss"}), ["location", "copy_change"];
    CopyNumberCount => biodata::CopyNumberCount, json!({"location":{"sequence":"NC_000001.11","span":{"start":{"min":0,"max":0},"end":{"min":1,"max":1}}},"copies":{"min":1,"max":1}}), ["location", "copies"];
    CosmicRecord => biodata::CosmicRecord, json!({"cosmic_id":"COSM999999","reference":"A","alternate":"T","chromosome":"1","hg19":{"build":"GRCh37","chromosome":"1","span":{"start":0,"end":1}},"mut_nt":"synthetic text","mut_freq":null,"tumor_site":["synthetic site"]}), ["cosmic_id", "reference", "alternate", "chromosome", "hg19", "mut_nt", "mut_freq", "tumor_site"];
    CuratedImplication => biodata::CuratedImplication, json!({"level":null,"tumor_type":null,"drugs":[],"alterations":[],"statement":null,"statement_unmapped":true,"citations":[],"abstracts":[],"description":null,"excluded_tumor_types":[],"approved_indications":[],"fda_level":null}), ["level", "tumor_type", "drugs", "alterations", "statement", "statement_unmapped", "citations", "abstracts", "description", "excluded_tumor_types", "approved_indications", "fda_level"];
    CuratedVariant => biodata::CuratedVariant, json!({"hugo_symbol":null,"alteration":null,"data_version":null,"last_update":null,"variant_exist":null,"gene_exist":null,"vus":null,"hotspot":null,"allele_exist":null}), ["hugo_symbol", "alteration", "data_version", "last_update", "variant_exist", "gene_exist", "vus", "hotspot", "allele_exist"];
    DeviceClearance => biodata::DeviceClearance, json!({"k_number":"K000001","device_name":null,"applicant":null,"decision_code":null,"decision_description":null,"decision_date":null,"date_received":null,"product_code":null}), ["k_number", "device_name", "applicant", "decision_code", "decision_description", "decision_date", "date_received", "product_code"];
    DeviceRecall => biodata::DeviceRecall, json!({"header":{"recall_number":"Z-0001-2026","event_number":null,"firm":null,"product_code":null,"status":null,"initiated":null},"reason":null,"root_cause":null,"product_description":null,"distribution_pattern":null,"classification":null,"voluntary_mandated":null,"initial_firm_notification":null,"product_quantity":null,"classified":null,"reported":null,"k_numbers":null,"pma_numbers":null}), ["header", "reason", "root_cause", "product_description", "distribution_pattern", "classification", "voluntary_mandated", "initial_firm_notification", "product_quantity", "classified", "reported", "k_numbers", "pma_numbers"];
    DeviceRecallHeader => biodata::DeviceRecallHeader, json!({"recall_number":"Z-0001-2026","event_number":null,"firm":null,"product_code":null,"status":null,"initiated":null}), ["recall_number", "event_number", "firm", "product_code", "status", "initiated"];
    DeviceRecallSummary => biodata::DeviceRecallSummary, json!({"header":{"recall_number":"Z-0001-2026","event_number":null,"firm":null,"product_code":null,"status":null,"initiated":null},"classification":null,"product_description":null,"reason":null}), ["header", "classification", "product_description", "reason"];
    DeviceSubmission => biodata::DeviceSubmission, json!({"pma_number":"P000001","supplement_number":null,"trade_name":null,"applicant":null,"generic_name":null,"decision_date":null,"decision_code":null,"date_received":null,"fed_reg_notice_date":null,"advisory_committee":null,"advisory_committee_description":null,"product_code":null,"supplement_type":null,"supplement_reason":null,"ao_statement":null,"docket_number":null,"expedited_review_flag":null}), ["pma_number", "supplement_number", "trade_name", "applicant", "generic_name", "decision_date", "decision_code", "date_received", "fed_reg_notice_date", "advisory_committee", "advisory_committee_description", "product_code", "supplement_type", "supplement_reason", "ao_statement", "docket_number", "expedited_review_flag"];
    DeviceSubmissionHeader => biodata::DeviceSubmissionHeader, json!({"pma_number":"P000001","supplement_number":null,"trade_name":null,"applicant":null,"decision_date":null,"decision_code":null}), ["pma_number", "supplement_number", "trade_name", "applicant", "decision_date", "decision_code"];
    DeviceSubmissionMetadata => biodata::DeviceSubmissionMetadata, json!({"date_received":null,"fed_reg_notice_date":null,"advisory_committee":null,"advisory_committee_description":null,"product_code":null,"supplement_type":null,"supplement_reason":null}), ["date_received", "fed_reg_notice_date", "advisory_committee", "advisory_committee_description", "product_code", "supplement_type", "supplement_reason"];
    DiagnosticCell => biodata::DiagnosticCell, json!({"text":"synthetic text","links":[]}), ["text", "links"];
    DiagnosticCellLink => biodata::DiagnosticCellLink, json!({"href":"synthetic text","label":null}), ["href", "label"];
    DiagnosticDrugApplication => biodata::DiagnosticDrugApplication, json!({"id":"NDA000001","url":"synthetic text"}), ["id", "url"];
    Disease => biodata::Disease, json!({"concept": {"label": "Synthetic condition"}, "attribution": attribution()}), ["concept", "definition", "disorder_type", "obsolete", "consider", "replaced_by", "attribution"];
    DiseaseAssociation => biodata::DiseaseAssociation, json!({"requested_id":"synthetic:1","subject":{"id":"synthetic:1","label":null},"subject_taxon":null,"predicate":"synthetic:1","object":{"id":"synthetic:1","label":null},"original_subject":null,"original_object":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null},"primary_knowledge_source":null,"aggregator_knowledge_source":null,"provided_by":null,"evidence":null,"qualifiers":[],"publications":[],"original_predicate":null,"category":null,"agent_type":null,"knowledge_level":null,"evidence_count":null,"negated":null,"has_count":null,"has_total":null,"has_percentage":null,"has_quotient":null,"subject_closure":[],"object_closure":[]}), ["requested_id", "subject", "subject_taxon", "predicate", "object", "original_subject", "original_object", "attribution", "primary_knowledge_source", "aggregator_knowledge_source", "provided_by", "evidence", "qualifiers", "publications", "original_predicate", "category", "agent_type", "knowledge_level", "evidence_count", "negated", "has_count", "has_total", "has_percentage", "has_quotient", "subject_closure", "object_closure"];
    DiseaseAssociationQualifier => biodata::DiseaseAssociationQualifier, json!({"field":"synthetic text","id":"synthetic:1","label":null}), ["field", "id", "label"];
    DiseaseAssociationReference => biodata::DiseaseAssociationReference, json!({"id":"synthetic:1","label":null,"url":null}), ["id", "label", "url"];
    DiseaseConcept => biodata::DiseaseConcept, json!({"label": "Synthetic condition"}), ["id", "label"];
    DiseaseEndpoint => biodata::DiseaseEndpoint, json!({"id":"synthetic:1","label":null}), ["id", "label"];
    DiseaseRelation => biodata::DiseaseRelation, json!({"description":null,"subject":{"id":"synthetic:1","label":null},"predicate":"synthetic:1","object":{"id":"synthetic:1","label":null},"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["description", "subject", "predicate", "object", "attribution"];
    DiseaseSite => biodata::DiseaseSite, json!({"code":"synthetic text","label":null,"active":null}), ["code", "label", "active"];
    DiseaseStatistic => biodata::DiseaseStatistic, json!({"requested_site":"synthetic text","requested_selectors":[],"returned_selectors":[],"year":null,"measure":"synthetic text","observed":null,"modeled":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["requested_site", "requested_selectors", "returned_selectors", "year", "measure", "observed", "modeled", "attribution"];
    DiseaseSynonym => biodata::DiseaseSynonym, json!({"value":"synthetic text","scope":null,"language":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["value", "scope", "language", "attribution"];
    DiseaseXref => biodata::DiseaseXref, json!({"subject":{"id":"synthetic:1"},"predicate":"synthetic:1","object":{"id":"synthetic:2"},"attribution":{"source":"synthetic text"},"target_url":"https://example.org/synthetic"}), ["description", "subject", "predicate", "object", "attribution", "target_url"], flattened_record;
    DrugConcept => biodata::DrugConcept, json!({"id":null,"label":null}), ["id", "label"];
    DrugDiseaseReference => biodata::DrugDiseaseReference, json!({"namespace":"synthetic text","id":"synthetic text","label":null}), ["namespace", "id", "label"];
    DrugIdentity => biodata::DrugIdentity, json!({"id":"CHEMBL1","namespace":"synthetic text","name":null,"identity_level":"unknown","type":null,"version":null,"effective_date":null,"application_numbers":[],"route":[],"url":null}), ["id", "namespace", "name", "identity_level", "type", "version", "effective_date", "application_numbers", "route", "url"];
    DrugIdentityRelation => biodata::DrugIdentityRelation, json!({"identity":{"id":"CHEMBL1","namespace":"synthetic text","name":null,"identity_level":"unknown","type":null,"url":null},"relation":"synthetic text","attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["identity", "relation", "attribution"];
    DrugIndicationClaim => biodata::DrugIndicationClaim, json!({"drug":{"id":"CHEMBL1","namespace":"synthetic text","identity_level":"unknown"},"indication":"synthetic text","attribution":{"source":"synthetic text"}}), ["drug", "indication", "disease_references", "stage", "references", "population", "combination", "attribution"], flattened_record;
    DrugIndication => biodata::DrugIndication, json!({"indication":null,"disease_references":[],"stage":null,"references":[],"population":null,"combination":[]}), ["indication", "disease_references", "stage", "references", "population", "combination"];
    DrugLabelReference => biodata::DrugLabelReference, json!({"id":"CHEMBL1","version":null,"revised":null,"url":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["id", "version", "revised", "url", "attribution"];
    DrugInteractionLevel => biodata::DrugInteractionLevel, json!({"level":null}), ["level"];
    DrugLabelHeading => biodata::DrugLabelHeading, json!({"heading":"1 SYNTHETIC USAGE"}), ["heading"];
    DrugLabelOutline => biodata::DrugLabelOutline, json!({"recent_major_changes":[],"sections":[]}), ["recent_major_changes", "sections"];
    DrugLabelPassage => biodata::DrugLabelPassage, json!({"heading":null}), ["heading"];
    DrugLabelSection => biodata::DrugLabelSection, json!({"label":{"id":"CHEMBL1","version":null,"revised":null,"url":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}},"heading":"synthetic text","text":"synthetic text"}), ["label", "heading", "text"];
    DrugLabelVersion => biodata::DrugLabelVersion, json!({"approved":null,"submission":"SUPPL 1","label":null,"letter":null}), ["approved", "submission", "label", "letter"];
    DrugMarketAuthorization => biodata::DrugMarketAuthorization, json!({"record":null,"name":null,"holder":null,"status":[],"first_approval":null,"url":null}), ["record", "name", "holder", "status", "first_approval", "url"];
    DrugNativeReference => biodata::DrugNativeReference, json!({"ref_type":"synthetic text","ref_id":null,"ref_url":null}), ["ref_type", "ref_id", "ref_url"];
    DrugNativeTarget => biodata::DrugNativeTarget, json!({"namespace":"synthetic text","id":"synthetic text","label":null,"url":null}), ["namespace", "id", "label", "url"];
    DrugProduct => biodata::DrugProduct, json!({"identity":{"id":"CHEMBL1","namespace":"synthetic text","name":null,"identity_level":"unknown","type":null,"url":null},"formulations":[],"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["identity", "formulations", "attribution"];
    DrugRecord => biodata::DrugRecord, json!({"identity":{"id":"CHEMBL1","namespace":"synthetic text","identity_level":"unknown"}}), ["identity", "alternate_names", "official_names", "brand_names", "code_names", "version", "updated", "cross_references", "parents", "products", "formulations"], flattened_record;
    DrugRecordDetails => biodata::DrugRecordDetails, json!({"alternate_names":[],"official_names":[],"brand_names":[],"code_names":[],"version":null,"updated":null}), ["alternate_names", "official_names", "brand_names", "code_names", "version", "updated"];
    DrugStage => biodata::DrugStage, json!({"field":"synthetic text","value":"synthetic text"}), ["field", "value"];
    FaersDrug => biodata::FaersDrug, json!({"product_name":null,"role":null,"indication":null,"administration_route":null,"authorization_number":null,"batch_number":null,"cumulative_dose":null,"cumulative_dose_unit":null,"dose_form":null,"dosage_text":null,"end_date":null,"end_date_format":null,"dose_interval_definition":null,"dose_interval_unit_number":null,"readministration_result":null,"separate_dose_count":null,"start_date":null,"start_date_format":null,"structured_dose":null,"structured_dose_unit":null,"treatment_duration":null,"treatment_duration_unit":null,"action_taken":null,"additional_information":null,"identifiers":null}), ["product_name", "role", "indication", "administration_route", "authorization_number", "batch_number", "cumulative_dose", "cumulative_dose_unit", "dose_form", "dosage_text", "end_date", "end_date_format", "dose_interval_definition", "dose_interval_unit_number", "readministration_result", "separate_dose_count", "start_date", "start_date_format", "structured_dose", "structured_dose_unit", "treatment_duration", "treatment_duration_unit", "action_taken", "additional_information", "identifiers"];
    FaersPatient => biodata::FaersPatient, json!({"age":null,"sex":null,"weight":null}), ["age", "sex", "weight"];
    FaersReaction => biodata::FaersReaction, json!({"term":null,"vocabulary_version":null,"outcome":null}), ["term", "vocabulary_version", "outcome"];
    FaersReactionCount => biodata::FaersReactionCount, json!({"term":"Synthetic reaction","count":1}), ["term", "count"];
    FaersReport => biodata::FaersReport, json!({"report_id":"000001"}), ["report_id", "report_version", "received", "received_format", "latest_received", "latest_received_format", "transmitted", "transmitted_format", "serious", "seriousness", "patient", "reporter", "case_event_date", "drugs", "reactions"], flattened_record;
    FaersReportHead => biodata::FaersReportHead, json!({"report_id":"000001","report_version":null,"received":null,"received_format":null,"latest_received":null,"latest_received_format":null,"transmitted":null,"transmitted_format":null,"serious":null,"seriousness":null,"patient":null,"reporter":null,"case_event_date":null}), ["report_id", "report_version", "received", "received_format", "latest_received", "latest_received_format", "transmitted", "transmitted_format", "serious", "seriousness", "patient", "reporter", "case_event_date"];
    FaersReporter => biodata::FaersReporter, json!({"qualification":null,"country":null}), ["qualification", "country"];
    FaersSeriousness => biodata::FaersSeriousness, json!({"death":null,"life_threatening":null,"hospitalization":null,"disability":null,"congenital_anomaly":null,"other":null}), ["death", "life_threatening", "hospitalization", "disability", "congenital_anomaly", "other"];
    FigureCaption => biodata::FigureCaption, json!({"label":null,"caption":"synthetic caption"}), ["label", "caption"];
    GenccSubmission => biodata::GenccSubmission, json!({"id":"synthetic text","version":null,"disease_id":null,"disease":null,"classification":null,"mode_of_inheritance":null,"submitter_id":null,"submitter":null,"evaluated_date":null,"submitted_date":null,"report_url":null}), ["id", "version", "disease_id", "disease", "classification", "mode_of_inheritance", "submitter_id", "submitter", "evaluated_date", "submitted_date", "report_url"];
    Gene => biodata::Gene, json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1","entrez_id":null,"ensembl_id":null,"status":"approved","unlisted_status":null,"locus_group":null,"locus_type":null,"location":null,"previous_symbols":[],"aliases":[],"uniprot":[],"omim":[],"mane":[],"spans":[],"name":null,"summary":null,"unlisted_locus_group":"synthetic locus group","unlisted_locus_type":"synthetic locus type"}), ["hgnc_id", "symbol", "entrez_id", "ensembl_id", "status", "unlisted_status", "locus_group", "unlisted_locus_group", "locus_type", "unlisted_locus_type", "location", "previous_symbols", "aliases", "uniprot", "omim", "mane", "spans", "name", "summary"];
    GeneExpression => biodata::GeneExpression, json!({"rna_tissue_specificity":null,"rna_tissue_distribution":null,"rna_tissue_ntpm":[],"rna_cancer_specificity":null,"rna_cancer_ptpm":[],"subcellular_main":[],"subcellular_additional":[]}), ["rna_tissue_specificity", "rna_tissue_distribution", "rna_tissue_ntpm", "rna_cancer_specificity", "rna_cancer_ptpm", "subcellular_main", "subcellular_additional"];
    GeneSearchRow => biodata::GeneSearchRow, json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1","locus_group":null,"location":null,"status":"approved","unlisted_status":null,"name":null,"unlisted_locus_group":"synthetic locus group"}), ["hgnc_id", "symbol", "locus_group", "unlisted_locus_group", "location", "status", "unlisted_status", "name"];
    GenomicInterval => biodata::GenomicInterval, json!({"build":null,"chromosome":"1","span":{"start":0,"end":1},"strand":null}), ["build", "chromosome", "span", "strand"];
    GnomadCounts => biodata::GnomadCounts, json!({"frequency":null,"data_type":"exomes","group_id":null,"ancestry_group":null,"sex":null,"ac":null,"an":null,"homozygote_count":null,"hemizygote_count":null,"filters":null}), ["frequency", "data_type", "group_id", "ancestry_group", "sex", "ac", "an", "homozygote_count", "hemizygote_count", "filters"];
    GnomadPopulation => biodata::GnomadPopulation, json!({"variant":"1-1000-A-T","dataset":"synthetic_dataset","build":"GRCh38","dataset_version":null,"exome":null,"genome":null}), ["variant", "dataset", "build", "dataset_version", "exome", "genome"];
    Grant => biodata::Grant, json!({"project":"synthetic text","subproject":null,"core_project":null,"fiscal_year":2024,"title":null,"activity":null,"institute":null,"organization":null,"award_amount":null,"start":null,"end":null,"investigators":[],"url":null}), ["project", "subproject", "core_project", "fiscal_year", "title", "activity", "institute", "organization", "award_amount", "start", "end", "investigators", "url"];
    GrantInstitute => biodata::GrantInstitute, json!({"abbreviation":"synthetic text","name":null}), ["abbreviation", "name"];
    GrantInvestigator => biodata::GrantInvestigator, json!({"name":"synthetic text","contact":false,"profile_id":null}), ["name", "contact", "profile_id"];
    GrantOrganization => biodata::GrantOrganization, json!({"name":null,"city":null,"state":null,"country":null}), ["name", "city", "state", "country"];
    GtrConditionMention => biodata::GtrConditionMention, json!({"id":"synthetic:1","label":null}), ["id", "label"];
    GtrConditionReference => biodata::GtrConditionReference, json!({"id":"synthetic:1","label":null}), ["id", "label"];
    GtrConditionRelation => biodata::GtrConditionRelation, json!({"test_id":"GTR000000001.1","test_type":null,"condition":{"id":"synthetic:1","label":null},"mim_number":"synthetic text","snomed_ct_id":"synthetic text","unlisted_test_type":"synthetic test type"}), ["test_id", "test_type", "unlisted_test_type", "condition", "mim_number", "snomed_ct_id"];
    GtrConditionRow => biodata::GtrConditionRow, json!({"test_type":null,"condition":{"id":null,"label":"synthetic text"},"mim_number":"synthetic text","snomed_ct_id":"synthetic text","unlisted_test_type":"synthetic test type"}), ["test_type", "unlisted_test_type", "condition", "mim_number", "snomed_ct_id"];
    GtrGeneReference => biodata::GtrGeneReference, json!({"label":null,"ncbi_gene_id":null}), ["label", "ncbi_gene_id"];
    GtrGeneRelation => biodata::GtrGeneRelation, json!({"test_id":"GTR000000001.1","test_type":null,"gene":{"label":null,"ncbi_gene_id":null},"native_gene_or_snomed_ct_id":null,"native_medgen":null,"mim_number":"synthetic text","object_name":"synthetic text","unlisted_test_type":"synthetic test type"}), ["test_id", "test_type", "unlisted_test_type", "gene", "native_gene_or_snomed_ct_id", "native_medgen", "mim_number", "object_name"];
    GtrGeneRow => biodata::GtrGeneRow, json!({"test_type":null,"gene":{"label":null,"ncbi_gene_id":null},"native_gene_or_snomed_ct_id":null,"native_medgen":null,"mim_number":"synthetic text","object_name":"synthetic text","unlisted_test_type":"synthetic test type"}), ["test_type", "unlisted_test_type", "gene", "native_gene_or_snomed_ct_id", "native_medgen", "mim_number", "object_name"];
    GtrLabAddress => biodata::GtrLabAddress, json!({"lines":[],"city":null,"state":null,"postcode":null,"country":null}), ["lines", "city", "state", "postcode", "country"];
    GtrLabCertification => biodata::GtrLabCertification, json!({"name":"synthetic text","number":null,"expiration_date":null}), ["name", "number", "expiration_date"];
    GtrLaboratory => biodata::GtrLaboratory, json!({"id":"synthetic text","name":null,"institution":null,"state":null,"postcode":null,"country":null}), ["id", "name", "institution", "state", "postcode", "country"];
    GtrMethod => biodata::GtrMethod, json!({"test_id":"GTR000000001.1","list":"methods","index":1,"value":"synthetic text"}), ["test_id", "list", "index", "value"];
    GtrNativeStatus => biodata::GtrNativeStatus, json!({"now_current":"1","test_currStat":"1","test_pubStat":"1","lab_currStat":"1","lab_pubStat":"1"}), ["now_current", "test_currStat", "test_pubStat", "lab_currStat", "lab_pubStat"];
    GtrTestDetails => biodata::GtrTestDetails, json!({"native_status":{"now_current":"1","test_currStat":"1","test_pubStat":"1","lab_currStat":"1","lab_pubStat":"1"},"last_touch_date":null,"test_create_date":null,"test_deletion_date":"synthetic text","manufacturer_test_name":"synthetic text","test_development":"synthetic text","lab_test_id":"synthetic text","test_order_code":"synthetic text","clia_number":"synthetic text","state_licenses":"synthetic text","state_license_numbers":"synthetic text","laboratory_certifications":[],"laboratory_address":null,"laboratory_directors":[],"order_url":null,"test_url":null}), ["native_status", "last_touch_date", "test_create_date", "test_deletion_date", "manufacturer_test_name", "test_development", "lab_test_id", "test_order_code", "clia_number", "state_licenses", "state_license_numbers", "laboratory_certifications", "laboratory_address", "laboratory_directors", "order_url", "test_url"];
    GtrTestHeader => biodata::GtrTestHeader, json!({"id":"GTR000000001.1","name":null,"laboratory":null,"method_categories":[],"specimens":[]}), ["id", "name", "laboratory", "method_categories", "specimens"];
    GtrTestVersion => biodata::GtrTestVersion, json!({"id":"GTR000000001.1","native_status":{"now_current":"1","test_currStat":"1","test_pubStat":"1","lab_currStat":"1","lab_pubStat":"1"},"test_deletion_date":"synthetic text","manufacturer_test_name":"synthetic text","test_development":"synthetic text","lab_test_id":"synthetic text","test_order_code":"synthetic text","clia_number":"synthetic text","state_licenses":"synthetic text","state_license_numbers":"synthetic text","genes":"synthetic text","condition_identifiers":"synthetic text","indication_types":"synthetic text","inheritances":"synthetic text","methods":"synthetic text","platforms":"synthetic text","drug_responses":"synthetic text"}), ["id", "name", "laboratory", "method_categories", "specimens", "native_status", "last_touch_date", "test_create_date", "test_deletion_date", "manufacturer_test_name", "test_development", "lab_test_id", "test_order_code", "clia_number", "state_licenses", "state_license_numbers", "laboratory_certifications", "laboratory_address", "laboratory_directors", "order_url", "test_url", "genes", "condition_identifiers", "indication_types", "inheritances", "methods", "platforms", "drug_responses"], flattened_record;
    GwasAncestry => biodata::GwasAncestry, json!({"stage":null,"number_of_individuals":null,"ancestry_groups":[],"country_of_origin":[],"country_of_recruitment":[],"source_url":"https://example.org/ancestry/1"}), ["stage", "number_of_individuals", "ancestry_groups", "country_of_origin", "country_of_recruitment", "source_url"];
    GwasAssociation => biodata::GwasAssociation, json!({"id":"association:1","study":null,"traits":[],"ontology_traits":[],"alleles":[],"catalog_alleles":[],"multi_snp_haplotype":false,"snp_interaction":false,"p_value":null,"exact_p_value":null,"author":null,"mapped_genes":[],"locations":[],"ci_lower":null,"ci_upper":null,"beta":null,"odds_ratio":null,"risk_frequency":null,"interval":null,"publication":null}), ["id", "study", "traits", "ontology_traits", "alleles", "catalog_alleles", "multi_snp_haplotype", "snp_interaction", "p_value", "exact_p_value", "author", "mapped_genes", "locations", "ci_lower", "ci_upper", "beta", "odds_ratio", "risk_frequency", "interval", "publication"];
    GwasCatalogAllele => biodata::GwasCatalogAllele, json!({"identifier":"chr1:1000","kind":"position","allele":null}), ["identifier", "kind", "allele"];
    GwasCountry => biodata::GwasCountry, json!({"country":null,"major_area":null,"region":null}), ["country", "major_area", "region"];
    GwasEffectAllele => biodata::GwasEffectAllele, json!({"rs_id":"rs1","allele":null}), ["rs_id", "allele"];
    GwasLocus => biodata::GwasLocus, json!({"description":null,"strongest_risk_alleles":[],"author_reported_genes":[],"source_url":null}), ["description", "strongest_risk_alleles", "author_reported_genes", "source_url"];
    GwasReportedGene => biodata::GwasReportedGene, json!({"name":null,"ensembl_ids":[],"entrez_ids":[]}), ["name", "ensembl_ids", "entrez_ids"];
    GwasStudy => biodata::GwasStudy, json!({"id":"GCST000001","unpublished":false,"publication":null,"reported_traits":[],"ontology_traits":[],"initial_sample_description":null,"replication_sample_description":null,"samples":[],"discovery_ancestries":[],"replication_ancestries":[],"genotyping_technologies":[],"snp_count":null,"platforms":null,"array_manufacturers":null,"gxe":null,"gxg":null,"imputed":null,"pooled":null,"user_requested":null,"summary_statistics_available":null,"summary_statistics_url":null,"license_url":null}), ["id", "unpublished", "publication", "reported_traits", "ontology_traits", "initial_sample_description", "replication_sample_description", "samples", "discovery_ancestries", "replication_ancestries", "genotyping_technologies", "snp_count", "platforms", "array_manufacturers", "gxe", "gxg", "imputed", "pooled", "user_requested", "summary_statistics_available", "summary_statistics_url", "license_url"];
    GwasStudySample => biodata::GwasStudySample, json!({"ancestry":"synthetic text","count":1}), ["ancestry", "count"];
    GwasTrait => biodata::GwasTrait, json!({"namespace":"EFO","id":"EFO_0000001","label":null}), ["namespace", "id", "label"];
    HotspotAlternate => biodata::HotspotAlternate, json!({"amino_acid":"T","count":1}), ["amino_acid", "count"];
    HotspotRecord => biodata::HotspotRecord, json!({"gene":"SYNTH1","transcript":null,"residue":"A1","tumor_count":2,"alternates":[{"amino_acid":"T","count":null}]}), ["gene", "transcript", "residue", "tumor_count", "alternates"];
    HpoDiseaseMatch => biodata::HpoDiseaseMatch, json!({"id":"synthetic:1","label":"synthetic text","matches":[{"requested":"HP:0000001","annotated":["HP:0000001"]}],"gene_links":[],"gene_links_missing":true}), ["id", "label", "matches", "gene_links", "gene_links_missing"];
    HpoGeneLink => biodata::HpoGeneLink, json!({"id":"synthetic:1","symbol":"synthetic text","association_type":"synthetic text","source":"synthetic text"}), ["id", "symbol", "association_type", "source"];
    HpoTermMatch => biodata::HpoTermMatch, json!({"requested":"HP:0000001","annotated":["HP:0000001","HP:0000002"]}), ["requested", "annotated"];
    SourceIdentifier => biodata::SourceIdentifier<i64>, json!({"namespace":"synthetic","id":1}), ["namespace", "id"];
    InteractionEvidence => biodata::InteractionEvidence, json!({"experiments":null,"databases":null,"textmining":null,"coexpression":null,"neighborhood":null,"fusion":null,"cooccurrence":null}), ["experiments", "databases", "textmining", "coexpression", "neighborhood", "fusion", "cooccurrence"];
    LitVarCandidate => biodata::LitVarCandidate, json!({"rsid":null,"gene":[],"name":null,"count":null}), ["rsid", "gene", "name", "count"];
    MaudeDevice => biodata::MaudeDevice, json!({"sequence":null,"brand_name":null,"generic_name":null,"manufacturer":null,"product_code":null,"model_number":null,"catalog_number":null,"udi_di":null,"udi_public":null,"lot_number":null,"device_operator":null,"implant_flag":null,"implanted":null,"removal_flag":null,"removed":null,"device_age_text":null,"expiration_date":null,"availability":null,"manufacturer_evaluation":null,"device_event_id":null,"received":null,"other_id":null,"combination_product_flag":null,"third_party_service_flag":null}), ["sequence", "brand_name", "generic_name", "manufacturer", "product_code", "model_number", "catalog_number", "udi_di", "udi_public", "lot_number", "device_operator", "implant_flag", "implanted", "removal_flag", "removed", "device_age_text", "expiration_date", "availability", "manufacturer_evaluation", "device_event_id", "received", "other_id", "combination_product_flag", "third_party_service_flag"];
    MaudeNarrative => biodata::MaudeNarrative, json!({"narrative_id":null,"patient_sequence":null,"kind_code":null,"text":null}), ["narrative_id", "patient_sequence", "kind_code", "text"];
    MaudeReport => biodata::MaudeReport, json!({"report_id":"000001"}), ["report_id", "report_number", "event_type", "event_date", "received", "report_date", "reported", "reported_to_fda", "reported_device_count", "reported_patient_count", "devices", "narrative"], flattened_record;
    MaudeReportHead => biodata::MaudeReportHead, json!({"report_id":"000001","report_number":null,"event_type":null,"event_date":null,"received":null,"report_date":null,"reported":null,"reported_to_fda":null,"reported_device_count":null,"reported_patient_count":null}), ["report_id", "report_number", "event_type", "event_date", "received", "report_date", "reported", "reported_to_fda", "reported_device_count", "reported_patient_count"];
    MeshHeading => biodata::MeshHeading, json!({"descriptor": "Synthetic topic", "major": true, "qualifiers": []}), ["descriptor", "major", "qualifiers"];
    MeshQualifier => biodata::MeshQualifier, json!({"name": "Synthetic qualifier", "major": false}), ["name", "major"];
    Method => biodata::Method, json!({"label":"synthetic text","version":null}), ["label", "version"];
    Oncokb => biodata::Oncokb, json!({"version":null,"summary":null,"background":null,"grch37":{"isoform":null,"refseq":null},"grch38":{"isoform":null,"refseq":null}}), ["version", "summary", "background", "grch37", "grch38"];
    OncokbCard => biodata::OncokbCard, json!({"gene_type":null,"gene_type_code":null,"highest_sensitive_level":null,"highest_resistance_level":null,"version":null}), ["gene_type", "gene_type_code", "highest_sensitive_level", "highest_resistance_level", "version"];
    OncokbTranscript => biodata::OncokbTranscript, json!({"isoform":null,"refseq":null}), ["isoform", "refseq"];
    OrcidAssertionSource => biodata::OrcidAssertionSource, json!({"source_orcid":null,"source_client_id":null,"source_name":null,"assertion_origin_orcid":null,"assertion_origin_client_id":null,"assertion_origin_name":null}), ["source_orcid", "source_client_id", "source_name", "assertion_origin_orcid", "assertion_origin_client_id", "assertion_origin_name"];
    OrcidExternalId => biodata::OrcidExternalId, json!({"namespace":"synthetic","id":"synthetic text","relationship":null,"url":null}), ["namespace", "id", "relationship", "url"];
    OrcidWorkAssertion => biodata::OrcidWorkAssertion, json!({"put_code":1,"title":null,"subtitle":null,"translated_title":null,"work_type":null,"publication_date":null,"journal_title":null,"url":null,"external_ids":[],"source":null,"visibility":"public","display_index":null}), ["put_code", "title", "subtitle", "translated_title", "work_type", "publication_date", "journal_title", "url", "external_ids", "source", "visibility", "display_index"];
    OrcidWorkGroup => biodata::OrcidWorkGroup, json!({"external_ids":[],"assertions":[]}), ["external_ids", "assertions"];
    OrphanetEpidemiology => biodata::OrphanetEpidemiology, json!({"id":"synthetic:1","label":null,"disorder_type":null,"prevalence":[],"onset":["synthetic text"],"inheritance":[],"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["id", "label", "disorder_type", "prevalence", "onset", "inheritance", "attribution"];
    OrphanetPrevalence => biodata::OrphanetPrevalence, json!({"id":null,"kind":"synthetic text","qualification":null,"class":null,"value":null,"geography":null,"source":null,"pmids":["1"],"validation":null}), ["id", "kind", "qualification", "class", "value", "geography", "source", "pmids", "validation"];
    PanelExactChange => biodata::PanelExactChange, json!({"change":"SYNA1 V60E","transcript":"not_stated"}), ["change", "transcript"];
    PanelGene => biodata::PanelGene, json!({"gene":{"label":"SYNA1"},"extent":"not_stated"}), ["gene", "extent"];
    PanelGenePart => biodata::PanelGenePart, json!({"gene":{"label":"SYNA1"},"part":"promoter"}), ["gene", "part"];
    PanelProtein => biodata::PanelProtein, json!({"name":"Synthetin A","accession":"not_stated"}), ["name", "accession"];
    PanelRearrangedGene => biodata::PanelRearrangedGene, json!({"gene":{"label":"SYNA1"},"partner":"not_stated"}), ["gene", "partner"];
    PanelSource => biodata::PanelSource, json!({"document":"Example gene list","checked":"not_stated"}), ["document", "checked"];
    PanelStain => biodata::PanelStain, json!({"clone":"not_stated"}), ["clone"];
    Pathway => biodata::Pathway, json!({"id":{"namespace":"wikipathways","id":"WP1"},"name":null,"species":"Homo sapiens","description":null,"summations":null,"references":null,"cited_in":null,"version":null,"revision":null}), ["id", "name", "species", "description", "summations", "references", "cited_in", "version", "revision"];
    PathwayLiteratureRef => biodata::PathwayLiteratureRef, json!({"db_id":{"namespace":"synthetic","id":1},"pubmed":null,"title":null,"url":null}), ["db_id", "pubmed", "title", "url"];
    PathwayMember => biodata::PathwayMember, json!({"node_id":null,"reference":{"namespace":"synthetic","id":"synthetic text"},"name":null,"source_url":null,"gene":null,"schema_class":null,"physical_context_count":1,"participants":null}), ["node_id", "reference", "name", "source_url", "gene", "schema_class", "physical_context_count", "participants"];
    PathwayParticipant => biodata::PathwayParticipant, json!({"db_id":{"namespace":"synthetic","id":1},"name":null,"schema_class":null}), ["db_id", "name", "schema_class"];
    PathwayRef => biodata::PathwayRef, json!({"id":"R-HSA-1","name":null}), ["id", "name"];
    PathwaySourceRef => biodata::PathwaySourceRef, json!({"namespace":"synthetic","id":"synthetic text"}), ["namespace", "id"];
    PathwaySummation => biodata::PathwaySummation, json!({"db_id":{"namespace":"synthetic","id":1},"text":null}), ["db_id", "text"];
    PgxAllelePhenotype => biodata::PgxAllelePhenotype, json!({"id":{"namespace":"synthetic","id":1},"allele":null,"limitedEvidence":null,"phenotype":null}), ["id", "allele", "limitedEvidence", "phenotype"];
    PgxAnnotationDetail => biodata::PgxAnnotationDetail, json!({"id":{"namespace":"synthetic","id":1},"accessionId":"PA1","allele_phenotypes":[],"conflicting_variant_annotation_ids":[],"history":[],"levelOfEvidence":null,"location":null,"name":null,"objCls":null,"overrideLevel":null,"pediatric":null,"related_alleles":[],"related_chemicals":[],"relatedChemicalsLogic":null,"related_diseases":[],"related_guidelines":[],"related_labels":[],"score":null,"scoreDetails":null,"types":[],"override_level_description":null}), ["id", "accessionId", "allele_phenotypes", "conflicting_variant_annotation_ids", "history", "levelOfEvidence", "location", "name", "objCls", "overrideLevel", "pediatric", "related_alleles", "related_chemicals", "relatedChemicalsLogic", "related_diseases", "related_guidelines", "related_labels", "score", "scoreDetails", "types", "override_level_description"];
    PgxAnnotationHeader => biodata::PgxAnnotationHeader, json!({"id":{"namespace":"synthetic","id":1},"accessionId":"PA1","levelOfEvidence":null,"location":null,"name":null,"related_chemicals":[],"relatedChemicalsLogic":null,"related_guidelines":[],"related_labels":[],"types":[]}), ["id", "accessionId", "levelOfEvidence", "location", "name", "related_chemicals", "relatedChemicalsLogic", "related_guidelines", "related_labels", "types"];
    PgxAnnotationHistory => biodata::PgxAnnotationHistory, json!({"id":{"namespace":"synthetic","id":1},"date":null,"type":null,"version":null,"description":null}), ["id", "date", "type", "version", "description"];
    PgxAnnotationReference => biodata::PgxAnnotationReference, json!({"objCls":"synthetic text","id":"PA1","name":null,"cross_references":[]}), ["objCls", "id", "name", "cross_references"];
    PgxCrossReference => biodata::PgxCrossReference, json!({"id":{"namespace":"synthetic","id":1},"resource":null,"resourceId":null,"_url":null,"name":null}), ["id", "resource", "resourceId", "_url", "name"];
    PgxDiplotypeReference => biodata::PgxDiplotypeReference, json!({"id":{"namespace":"synthetic","id":1}}), ["id"];
    PgxDiplotypeResult => biodata::PgxDiplotypeResult, json!({"genesymbol":"SYNTH1","diplotype":"synthetic text","function1":null,"function2":null,"activityvalue1":null,"activityvalue2":null,"totalactivityscore":null,"description":null,"diplotypekey":null,"generesult":null,"ehrpriority":null,"consultationtext":null,"lookupkey":null}), ["genesymbol", "diplotype", "function1", "function2", "activityvalue1", "activityvalue2", "totalactivityscore", "description", "diplotypekey", "generesult", "ehrpriority", "consultationtext", "lookupkey"];
    PgxDrugIdentity => biodata::PgxDrugIdentity, json!({"name":"synthetic drug","clinpgxid":null}), ["name", "clinpgxid"];
    PgxDrugRecommendation => biodata::PgxDrugRecommendation, json!({"id":{"namespace":"synthetic","id":1},"guidelineid":null,"drugid":"synthetic:1","implications":null,"drugrecommendation":null,"classification":null,"phenotypes":null,"activityscore":null,"allelestatus":null,"lookupkey":{},"population":null,"comments":null,"version":null,"dosinginformation":null,"alternatedrugavailable":null,"otherprescribingguidance":null}), ["id", "guidelineid", "drugid", "implications", "drugrecommendation", "classification", "phenotypes", "activityscore", "allelestatus", "lookupkey", "population", "comments", "version", "dosinginformation", "alternatedrugavailable", "otherprescribingguidance"];
    PgxEvidenceTerm => biodata::PgxEvidenceTerm, json!({"id":{"namespace":"synthetic","id":1},"resource":null,"term":null,"termId":null,"synonyms":null,"valid":null}), ["id", "resource", "term", "termId", "synonyms", "valid"];
    PgxGeneIdentity => biodata::PgxGeneIdentity, json!({"symbol":"SYNTH1","hgncid":null,"ncbiid":null,"ensemblid":null,"clinpgxid":null,"lookupmethod":null,"version":null}), ["symbol", "hgncid", "ncbiid", "ensemblid", "clinpgxid", "lookupmethod", "version"];
    PgxGuidelineGene => biodata::PgxGuidelineGene, json!({"url":null,"symbol":"SYNTH1"}), ["url", "symbol"];
    PgxGuidelineReference => biodata::PgxGuidelineReference, json!({"guideline_name":"synthetic text","guideline_url":null,"drugs":[],"genes":[]}), ["guideline_name", "guideline_url", "drugs", "genes"];
    PgxLocation => biodata::PgxLocation, json!({"id":{"namespace":"synthetic","id":1},"build_version":null,"chromosome_id":null,"chromosome_name":null,"copyNumber":null,"diplotypes":[],"displayName":null,"genes":[],"gpPosition":null,"haplotypes":[],"linked_objects":[],"ref_seq_cross_reference":null,"refSeqPosition":null,"rsid":null,"tagGene":null,"type":null,"variant":null}), ["id", "build_version", "chromosome_id", "chromosome_name", "copyNumber", "diplotypes", "displayName", "genes", "gpPosition", "haplotypes", "linked_objects", "ref_seq_cross_reference", "refSeqPosition", "rsid", "tagGene", "type", "variant"];
    PgxObjectReference => biodata::PgxObjectReference, json!({"obj_cls":null,"id":"PA1","name":null,"symbol":null}), ["obj_cls", "id", "name", "symbol"];
    PgxPair => biodata::PgxPair, json!({"pairid":{"namespace":"synthetic","id":1},"drugid":null,"drugname":null,"genesymbol":"SYNTH1","guidelinename":null,"guidelineurl":null,"cpiclevel":null,"clinpgxlevel":null,"pgxtesting":null,"pmids":null,"usedforrecommendation":null,"provisional":null}), ["pairid", "drugid", "drugname", "genesymbol", "guidelinename", "guidelineurl", "cpiclevel", "clinpgxlevel", "pgxtesting", "pmids", "usedforrecommendation", "provisional"];
    PgxRecommendation => biodata::PgxRecommendation, json!({"recommendationid":{"namespace":"synthetic","id":1},"lookupkey":{},"drugname":null,"guidelinename":null,"guidelineurl":null,"implications":null,"drugrecommendation":null,"classification":null,"phenotypes":null,"activityscore":null,"population":null,"comments":null}), ["recommendationid", "lookupkey", "drugname", "guidelinename", "guidelineurl", "implications", "drugrecommendation", "classification", "phenotypes", "activityscore", "population", "comments"];
    PhenotypeAncestor => biodata::PhenotypeAncestor, json!({"id":"HP:0000001","label":null}), ["id", "label"];
    PhenotypeAssociationCount => biodata::PhenotypeAssociationCount, json!({"key":"synthetic:1","category":"synthetic:1","label":null,"count":null,"count_direct":null,"count_with_orthologs":null}), ["key", "category", "label", "count", "count_direct", "count_with_orthologs"];
    PhenotypeBestMatch => biodata::PhenotypeBestMatch, json!({"term":"HP:0000001","matched":"HP:0000002","matched_label":null,"ancestor":null,"ancestor_label":null,"score":1.5}), ["term", "matched", "matched_label", "ancestor", "ancestor_label", "score"];
    PhenotypeHeader => biodata::PhenotypeHeader, json!({"id":"HP:0000001","label":null,"match_score":null,"matched_field":null,"match_type":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["id", "label", "match_score", "matched_field", "match_type", "attribution"];
    PhenotypeHierarchyLink => biodata::PhenotypeHierarchyLink, json!({"id":"synthetic:1","label":null,"relation":"super_classes","attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["id", "label", "relation", "attribution"];
    PhenotypeMatch => biodata::PhenotypeMatch, json!({"rank":1,"id":"synthetic:1","label":null,"category":null,"score":1.5,"subject_to_object_score":null,"object_to_subject_score":null,"best_matches":[]}), ["rank", "id", "label", "category", "score", "subject_to_object_score", "object_to_subject_score", "best_matches"];
    PhenotypeMatchMethod => biodata::PhenotypeMatchMethod, json!({"metric":"synthetic text","directionality":null,"search_mode":null,"information_content":null,"engine":null}), ["metric", "directionality", "search_mode", "information_content", "engine"];
    PhenotypeMatchTerm => biodata::PhenotypeMatchTerm, json!({"id":"HP:0000001","label":null}), ["id", "label"];
    PhenotypeSynonym => biodata::PhenotypeSynonym, json!({"value":"synthetic text","relationship":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["value", "relationship", "attribution"];
    PhenotypeTermStatus => biodata::PhenotypeTermStatus, json!({"obsolete":true,"replaced_by":[{"id":"HP:0000002","label":null}]}), ["obsolete", "replaced_by"];
    PhenotypeXref => biodata::PhenotypeXref, json!({"id":"synthetic:1","predicate":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["id", "predicate", "attribution"];
    PmaIdentity => biodata::PmaIdentity, json!({"pma_number":"P000001","supplement_number":null}), ["pma_number", "supplement_number"];
    PmcRecordVersion => biodata::PmcRecordVersion, json!({"processing_version":null,"manuscript":null}), ["processing_version", "manuscript"];
    PredictorContext => biodata::PredictorContext, json!({"field":"synthetic.field","values":["synthetic text"]}), ["field", "values"];
    PredictorScore => biodata::PredictorScore, json!({"gene":null,"transcript":null,"subject":{"level":"protein","gene":{"label":"SYNTH1"},"label":"p.A1T"},"method":"synthetic text","score":1,"label":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["gene", "transcript", "subject", "method", "score", "label", "attribution"];
    Program => biodata::Program, json!({"name":"example-program","version":"1.4.0"}), ["name", "version"];
    Protein => biodata::Protein, json!({"accession":"P00001","name":null,"length":null,"function":[],"subcellular_locations":[]}), ["accession", "name", "length", "function", "subcellular_locations"];
    ProteinAudit => biodata::ProteinAudit, json!({"entry_version":null,"sequence_version":null,"first_public":null,"last_annotation_update":null,"last_sequence_update":null,"release":null}), ["entry_version", "sequence_version", "first_public", "last_annotation_update", "last_sequence_update", "release"];
    ProteinChemblTarget => biodata::ProteinChemblTarget, json!({"id":"CHEMBL1","name":null,"organism":null,"assay_count":0,"activity_count":0}), ["id", "name", "organism", "assay_count", "activity_count"];
    ProteinComplexHeader => biodata::ProteinComplexHeader, json!({"id":"CPX-1","name":null,"taxon":1,"predicted":null,"participant_total":1,"matched_participant":"synthetic text","url":"synthetic text"}), ["id", "name", "taxon", "predicted", "participant_total", "matched_participant", "url"];
    ProteinComplexMember => biodata::ProteinComplexMember, json!({"id":"synthetic text","participant_type":"synthetic text","taxon":null,"organism":null,"name":null,"stoichiometry":null,"xrefs":[],"protein":null}), ["id", "participant_type", "taxon", "organism", "name", "stoichiometry", "xrefs", "protein"];
    ProteinDomainFragment => biodata::ProteinDomainFragment, json!({"span":{"start":{"min":0,"max":0},"end":{"min":1,"max":1}},"dc_status":null}), ["span", "dc_status"];
    ProteinDomainLocation => biodata::ProteinDomainLocation, json!({"fragments":[]}), ["fragments"];
    ProteinDomainMatch => biodata::ProteinDomainMatch, json!({"id":"IPR000001","name":null,"entry_type":null,"protein":"P00001","protein_length":null,"taxon":null,"locations":[],"member_signatures":[],"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["id", "name", "entry_type", "protein", "protein_length", "taxon", "locations", "member_signatures", "attribution"];
    ProteinFeature => biodata::ProteinFeature, json!({"feature":{"protein":"P00001","span":{"start":{"min":0,"max":0},"end":{"min":1,"max":1}},"kind":{"label":"synthetic text","codings":[]},"description":null,"id":null,"original":null,"alternative":[],"evidence":[]},"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null},"source_coordinates":"one_based_inclusive"}), ["feature", "attribution", "source_coordinates"];
    ProteinDisease => biodata::ProteinDisease, json!({"name":"synthetic","evidence":[]}), ["name","id","acronym","description","xref","evidence"];
    ProteinDiseaseNote => biodata::ProteinDiseaseNote, json!({"text":"synthetic","evidence":[]}), ["text","evidence"];
    ProteinEvidence => biodata::ProteinEvidence, json!({"code":"ECO:0000001"}), ["code","source","id"];
    ProteinFunction => biodata::ProteinFunction, json!({"molecule":null,"text":"synthetic text","evidence":[]}), ["molecule", "text", "evidence"];
    ProteinHeader => biodata::ProteinHeader, json!({"protein":{"accession":"P00001","name":null,"length":null,"function":[],"subcellular_locations":[]},"entry_id":null,"gene_names":[],"gene_ids":[],"taxon":1,"reviewed":false,"url":"synthetic text"}), ["protein", "entry_id", "gene_names", "gene_ids", "taxon", "reviewed", "url"];
    ProteinInteraction => biodata::ProteinInteraction, json!({"name":"synthetic text","string_id":"synthetic text","score":0.5,"evidence":{}}), ["name", "string_id", "score", "evidence"];
    ProteinIsoform => biodata::ProteinIsoform, json!({"ids":[],"name":null,"synonyms":[],"sequence_status":null,"sequence_ids":[],"direct_sequence":"not_checked","unlisted_sequence_status":"synthetic sequence status","transcripts":[]}), ["ids", "name", "synonyms", "sequence_status", "unlisted_sequence_status", "sequence_ids", "direct_sequence", "transcripts"];
    ProteinMemberSignature => biodata::ProteinMemberSignature, json!({"namespace":"synthetic text","id":"synthetic text","name":null}), ["namespace", "id", "name"];
    ProteinSequence => biodata::ProteinSequence, json!({"accession":"P00001","sequence":"AC","length":1,"crc64":null,"md5":null,"audit":{"entry_version":null,"sequence_version":null,"first_public":null,"last_annotation_update":null,"last_sequence_update":null,"release":null}}), ["accession", "sequence", "length", "crc64", "md5", "audit"];
    ProteinStructureProperty => biodata::ProteinStructureProperty, json!({"key":"synthetic text","value":"synthetic text"}), ["key", "value"];
    ProteinStructureRef => biodata::ProteinStructureRef, json!({"namespace":"synthetic text","id":"synthetic text","url":null,"properties":[]}), ["namespace", "id", "url", "properties"];
    PublicationRelation => biodata::PublicationRelation, json!({"kind": "erratum", "relation": "notice", "raw_relation": "ErratumIn", "pmid": "2"}), ["kind", "relation", "raw_relation", "pmid"];
    PublisherRecord => biodata::PublisherRecord, json!({"namespace":"unknown","id":"1","url":null}), ["namespace", "id", "url"];
    SequenceLocation => biodata::SequenceLocation, json!({"sequence":"NC_000001.11","span":{"start":0,"end":1}}), ["sequence", "span"];
    SourceRelease => biodata::SourceRelease, json!({"version":null,"updated":null}), ["version", "updated"];
    Statement => biodata::Statement, json!({"method":null,"mode_of_inheritance":null,"criteria_not_met":[],"status":null,"subject":{"level":"gene","label":"SYNTH1"},"proposition":"pathogenicity","predicate":null,"direction":null,"classification":{"label":"synthetic text","codings":[]},"strength":null,"condition":null,"therapies":[],"allele_origin":null,"gene_context":null,"criteria":[],"citations":[],"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}}), ["method", "mode_of_inheritance", "criteria_not_met", "status", "subject", "proposition", "predicate", "direction", "classification", "strength", "condition", "therapies", "allele_origin", "gene_context", "criteria", "citations", "attribution"];
    StatisticEstimate => biodata::StatisticEstimate, json!({"value":null,"standard_error":null,"lower_ci":null,"upper_ci":null,"count":null}), ["value", "standard_error", "lower_ci", "upper_ci", "count"];
    StatisticSelector => biodata::StatisticSelector, json!({"name":"synthetic text","code":"synthetic text","label":null}), ["name", "code", "label"];
    Study => biodata::Study, json!({"header":{"studyId":"synthetic_study","name":null,"cancerTypeId":null,"allSampleCount":null,"pmids":null,"citation":null,"referenceGenome":null},"description":null,"sequencedSampleCount":null,"cnaSampleCount":null,"structuralVariantCount":null,"treatmentCount":null,"patientCount":null,"resourceCounts":[],"importDate":null,"groups":"synthetic text","readPermission":false,"publicStudy":false}), ["header", "description", "sequencedSampleCount", "cnaSampleCount", "structuralVariantCount", "treatmentCount", "patientCount", "resourceCounts", "importDate", "groups", "readPermission", "publicStudy"];
    StudyCopyNumberCounts => biodata::StudyCopyNumberCounts, json!({"study_id":"synthetic_study","molecular_profile_id":"synthetic_profile","entrez_gene_id":"1","number_of_samples":1,"amplified":0,"deep_deleted":0}), ["study_id", "molecular_profile_id", "entrez_gene_id", "number_of_samples", "amplified", "deep_deleted"];
    StudyFile => biodata::StudyFile, json!({"name":"synthetic text","path":"synthetic text","htmlUrl":"synthetic text","downloadUrl":null,"sha":"0000000000000000000000000000000000000000","repositoryBlobSize":1,"kind":"file"}), ["name", "path", "htmlUrl", "downloadUrl", "sha", "repositoryBlobSize", "kind"];
    StudyHeader => biodata::StudyHeader, json!({"studyId":"synthetic_study","name":null,"cancerTypeId":null,"allSampleCount":null,"pmids":null,"citation":null,"referenceGenome":null}), ["studyId", "name", "cancerTypeId", "allSampleCount", "pmids", "citation", "referenceGenome"];
    StudyMutation => biodata::StudyMutation, json!({"sample_id":"synthetic text","protein_change":null,"mutation_type":null}), ["sample_id", "protein_change", "mutation_type"];
    StudyMutationAllele => biodata::StudyMutationAllele, json!({"sample_id":"synthetic text","chromosome":null,"start_position":null,"end_position":null,"reference_allele":null,"variant_allele":null,"ncbi_build":null}), ["sample_id", "chromosome", "start_position", "end_position", "reference_allele", "variant_allele", "ncbi_build"];
    StudyProfile => biodata::StudyProfile, json!({"molecularProfileId":"synthetic_profile","studyId":"synthetic_study","molecularAlterationType":null,"datatype":null,"name":null,"description":null,"genericAssayType":null,"patientLevel":null,"showProfileInAnalysisTab":null}), ["molecularProfileId", "studyId", "molecularAlterationType", "datatype", "name", "description", "genericAssayType", "patientLevel", "showProfileInAnalysisTab"];
    SourceReference => biodata::SourceReference, json!({"role":"method","method":"synthetic method","system":"other","system_name":"synthetic system","id":"synthetic id"}), ["role", "method", "system", "system_name", "id"];
    StudyResourceCount => biodata::StudyResourceCount, json!({"resourceId":"synthetic_resource","displayName":null,"description":null,"resourceType":null,"priority":null,"openByDefault":false,"cancerStudyIdentifier":"synthetic_study","sampleCount":null,"patientCount":null}), ["resourceId", "displayName", "description", "resourceType", "priority", "openByDefault", "cancerStudyIdentifier", "sampleCount", "patientCount"];
    StudySample => biodata::StudySample, json!({"sample_id":"synthetic text","sample_type":null}), ["sample_id", "sample_type"];
    StudySampleList => biodata::StudySampleList, json!({"sampleListId":"synthetic_list","studyId":"synthetic_study","category":null,"name":null,"description":null,"sampleCount":null}), ["sampleListId", "studyId", "category", "name", "description", "sampleCount"];
    StudyStructuralVariant => biodata::StudyStructuralVariant, json!({"sample_id":"synthetic text","site1_hugo_symbol":null,"site2_hugo_symbol":null,"variant_class":null,"event_info":null}), ["sample_id", "site1_hugo_symbol", "site2_hugo_symbol", "variant_class", "event_info"];
    Summary => biodata::Summary, json!({"text":"synthetic text","source":"refseq","dated":null}), ["text", "source", "dated"];
    SupplementFile => biodata::SupplementFile, json!({"name":"synthetic.csv","kind":"csv","label":null,"caption":null,"url":null}), ["name", "kind", "label", "caption", "url"];
    SupplementSheet => biodata::SupplementSheet, json!({"name":"synthetic sheet","rows":0}), ["name", "rows"];
    SupplementSheetRow => biodata::SupplementSheetRow, json!({"sheet":null,"row":1,"cells":[]}), ["sheet", "row", "cells"];
    Term => biodata::Term, json!({"label":"synthetic text","codings":[]}), ["label", "codings"];
    TextCitation => biodata::TextCitation, json!({"text":null,"link":null}), ["text", "link"];
    TissueNtpm => biodata::TissueNtpm, json!({"tissue":"synthetic tissue","ntpm":{"value":1.5,"unit":"nTPM"}}), ["tissue", "ntpm"];
    TrialArm => biodata::TrialArm, json!({"label":null,"kind":null,"unlisted_kind":null,"description":null,"intervention_names":[]}), ["label", "kind", "unlisted_kind", "description", "intervention_names"];
    TrialProtocol => biodata::TrialProtocol, json!({"id":{"namespace":"nct","id":"NCT00000001"},"secondary_ids":[{"namespace":"sponsor","id":"SP-00001"}],"status":"RECRUITING","phases":["PHASE1"],"url":"synthetic text"}), ["id", "title", "acronym", "official_title", "status", "why_stopped", "phases", "primary_purpose", "sponsor", "start", "primary_completion", "updated", "has_results", "url", "secondary_ids", "study_type", "enrollment", "conditions", "interventions", "completion", "updated_kind", "updated_unlisted_kind", "results_first_posted", "brief_summary"], flattened_record;
    TrialProtocolSummary => biodata::TrialProtocolSummary, json!({"title":null,"acronym":null,"official_title":null,"status":"RECRUITING","why_stopped":null,"phases":["PHASE1"],"primary_purpose":null,"sponsor":null,"start":null,"primary_completion":null,"updated":null,"has_results":null,"url":"synthetic text"}), ["title", "acronym", "official_title", "status", "why_stopped", "phases", "primary_purpose", "sponsor", "start", "primary_completion", "updated", "has_results", "url"];
    TrialContact => biodata::TrialContact, json!({"name":null,"role":null,"phone":null,"phone_ext":null,"email":null,"unlisted_role":"synthetic contact role"}), ["name", "role", "unlisted_role", "phone", "phone_ext", "email"];
    TrialDate => biodata::TrialDate, json!({"date":"2026-01-01","kind":null,"unlisted_kind":null}), ["date", "kind", "unlisted_kind"];
    TrialDocument => biodata::TrialDocument, json!({"filename":"synthetic text","url":"synthetic text","kind":null,"label":null,"date":null,"uploaded":null,"size":null,"has_protocol":null,"has_sap":null,"has_icf":null,"license":"cc_by"}), ["filename", "url", "kind", "label", "date", "uploaded", "size", "has_protocol", "has_sap", "has_icf", "license"];
    TrialEligibility => biodata::TrialEligibility, json!({"minimum_age":null,"maximum_age":null,"sex":null,"unlisted_sex":null,"healthy_volunteers":null,"criteria":null}), ["minimum_age", "maximum_age", "sex", "unlisted_sex", "healthy_volunteers", "criteria"];
    TrialIdentifier => biodata::TrialIdentifier, json!({"namespace":"sponsor","id":"SP-00001","id_type":"OTHER"}), ["namespace", "id", "id_type"];
    TrialIntervention => biodata::TrialIntervention, json!({"name":null,"kind":null,"unlisted_kind":null,"description":null,"arm_group_labels":[],"other_names":[]}), ["name", "kind", "unlisted_kind", "description", "arm_group_labels", "other_names"];
    TrialLocation => biodata::TrialLocation, json!({"facility":null,"city":null,"state":null,"zip":null,"country":null,"status":null,"coordinates":null,"contacts":[],"unlisted_status":"synthetic site status"}), ["facility", "city", "state", "zip", "country", "status", "unlisted_status", "coordinates", "contacts"];
    TrialOfficial => biodata::TrialOfficial, json!({"name":null,"affiliation":null,"role":null,"unlisted_role":"synthetic official role"}), ["name", "affiliation", "role", "unlisted_role"];
    TrialOutcome => biodata::TrialOutcome, json!({"kind":"primary","measure":null,"description":null,"time_frame":null}), ["kind", "measure", "description", "time_frame"];
    TrialReference => biodata::TrialReference, json!({"pmid":null,"kind":null,"citation":null,"unlisted_kind":"synthetic reference kind"}), ["pmid", "kind", "unlisted_kind", "citation"];
    BiomarkerConcept => biodata::BiomarkerConcept, json!({"codes":["C0001"],"name":null,"type":[],"count":null}), ["codes", "name", "type", "count"];
    BiomarkerConceptDetail => biodata::BiomarkerConceptDetail, json!({"header":{"codes":["C0001"],"name":null,"type":[],"count":null},"synonyms":null,"parent_ids":null,"ancestor_ids":null,"eligibility_criterion":null}), ["header", "synonyms", "parent_ids", "ancestor_ids", "eligibility_criterion"];
    TrialBiomarker => biodata::TrialBiomarker, json!({"ncit_id":"C0001","eligibility_criterion":null,"inclusion":null}), ["ncit_id", "eligibility_criterion", "inclusion"];
    TrialCodedArm => biodata::TrialCodedArm, json!({"label":null,"kind":null,"unlisted_kind":null,"description":null}), ["label", "kind", "unlisted_kind", "description"];
    TrialCodedOutcome => biodata::TrialCodedOutcome, json!({"kind":null,"kind_code":null,"measure":null,"description":null,"time_frame":null}), ["kind", "kind_code", "measure", "description", "time_frame"];
    TrialCriterion => biodata::TrialCriterion, json!({"description":null,"inclusion":null,"display_order":null}), ["description", "inclusion", "display_order"];
    TrialDisease => biodata::TrialDisease, json!({"name":null,"ncit_id":"C0001","inclusion":null,"lead":null,"type":[],"parents":[],"synonyms":[]}), ["name", "ncit_id", "inclusion", "lead", "type", "parents", "synonyms"];
    TrialDiseaseRef => biodata::TrialDiseaseRef, json!({"name":null,"ncit_id":"C0001"}), ["name", "ncit_id"];
    TrialInterventionConcept => biodata::TrialInterventionConcept, json!({"name":null,"description":null,"ncit_id":"C0001","type":null,"category":null,"inclusion":null,"parents":[],"synonyms":[]}), ["name", "description", "ncit_id", "type", "category", "inclusion", "parents", "synonyms"];
    TrialOrganization => biodata::TrialOrganization, json!({"name":null,"count":null,"city":null,"state_or_province":null,"country":null,"address_line_1":null,"address_line_2":null,"postal_code":null,"family":null,"email":null,"fax":null,"contact_name":null,"contact_phone":null,"contact_email":null,"coordinates":null,"va":null}), ["name", "count", "city", "state_or_province", "country", "address_line_1", "address_line_2", "postal_code", "family", "email", "fax", "contact_name", "contact_phone", "contact_email", "coordinates", "va"];
    TrialSiteSummary => biodata::TrialSiteSummary, json!({"name":"synthetic text","city":null,"state_or_province":null,"recruitment_status":null}), ["name", "city", "state_or_province", "recruitment_status"];
    TrialStructuredEligibility => biodata::TrialStructuredEligibility, json!({"sex":"ALL"}), ["minimum_age", "maximum_age", "sex", "unlisted_sex", "healthy_volunteers", "criteria", "minimum_age_number", "maximum_age_number", "minimum_age_in_years", "maximum_age_in_years"], flattened_record;
    TrialEnrollment => biodata::TrialEnrollment, json!({"count":1,"kind":null,"unlisted_kind":null}), ["count", "kind", "unlisted_kind"];
    TrialPostedOutcome => biodata::TrialPostedOutcome, json!({"type":null,"title":null,"description":null,"populationDescription":null,"reportingStatus":null,"paramType":null,"dispersionType":null,"unitOfMeasure":null,"timeFrame":null,"typeUnits":null,"denomUnits":null,"calculatePct":null,"groups":[],"denoms":[],"classes":[],"analyses":[]}), ["type", "title", "description", "populationDescription", "reportingStatus", "paramType", "dispersionType", "unitOfMeasure", "timeFrame", "typeUnits", "denomUnits", "calculatePct", "groups", "denoms", "classes", "analyses"];
    TrialResultGroup => biodata::TrialResultGroup, json!({"id":null,"title":null,"description":null}), ["id", "title", "description"];
    TrialResultDenominator => biodata::TrialResultDenominator, json!({"units":null,"counts":[]}), ["units", "counts"];
    TrialResultCount => biodata::TrialResultCount, json!({"groupId":null,"value":null}), ["groupId", "value"];
    TrialResultClass => biodata::TrialResultClass, json!({"title":null,"denoms":[],"categories":[]}), ["title", "denoms", "categories"];
    TrialResultCategory => biodata::TrialResultCategory, json!({"title":null,"measurements":[]}), ["title", "measurements"];
    TrialResultMeasurement => biodata::TrialResultMeasurement, json!({"groupId":null,"value":null,"spread":null,"lowerLimit":null,"upperLimit":null,"comment":null}), ["groupId", "value", "spread", "lowerLimit", "upperLimit", "comment"];
    TrialResultAnalysis => biodata::TrialResultAnalysis, json!({"groupIds":[],"groupDescription":null,"nonInferiorityType":null,"nonInferiorityComment":null,"pValue":null,"pValueComment":null,"statisticalMethod":null,"statisticalComment":null,"paramType":null,"paramValue":null,"dispersionType":null,"dispersionValue":null,"ciPctValue":null,"ciNumSides":null,"ciLowerLimit":null,"ciUpperLimit":null,"ciLowerLimitComment":null,"ciUpperLimitComment":null,"estimateComment":null,"otherAnalysisDescription":null}), ["groupIds", "groupDescription", "nonInferiorityType", "nonInferiorityComment", "pValue", "pValueComment", "statisticalMethod", "statisticalComment", "paramType", "paramValue", "dispersionType", "dispersionValue", "ciPctValue", "ciNumSides", "ciLowerLimit", "ciUpperLimit", "ciLowerLimitComment", "ciUpperLimitComment", "estimateComment", "otherAnalysisDescription"];
    TrialAdverseEvents => biodata::TrialAdverseEvents, json!({"frequencyThreshold":null,"timeFrame":null,"description":null}), ["frequencyThreshold", "timeFrame", "description"];
    TrialEventGroup => biodata::TrialEventGroup, json!({"id":null,"title":null,"description":null,"deathsNumAffected":null,"deathsNumAtRisk":null,"seriousNumAffected":null,"seriousNumAtRisk":null,"otherNumAffected":null,"otherNumAtRisk":null}), ["id", "title", "description", "deathsNumAffected", "deathsNumAtRisk", "seriousNumAffected", "seriousNumAtRisk", "otherNumAffected", "otherNumAtRisk"];
    TrialEvent => biodata::TrialEvent, json!({"term":null,"organSystem":null,"sourceVocabulary":null,"assessmentType":null,"notes":null,"stats":[]}), ["term", "organSystem", "sourceVocabulary", "assessmentType", "notes", "stats"];
    TrialEventStats => biodata::TrialEventStats, json!({"groupId":null,"numEvents":null,"numAffected":null,"numAtRisk":null}), ["groupId", "numEvents", "numAffected", "numAtRisk"];
    TrialParticipantFlow => biodata::TrialParticipantFlow, json!({"preAssignmentDetails":null,"recruitmentDetails":null,"typeUnitsAnalyzed":null}), ["preAssignmentDetails", "recruitmentDetails", "typeUnitsAnalyzed"];
    TrialFlowPeriod => biodata::TrialFlowPeriod, json!({"title":null,"milestones":[],"dropWithdraws":[]}), ["title", "milestones", "dropWithdraws"];
    TrialFlowMilestone => biodata::TrialFlowMilestone, json!({"type":null,"comment":null,"achievements":[]}), ["type", "comment", "achievements"];
    TrialFlowAchievement => biodata::TrialFlowAchievement, json!({"groupId":null,"comment":null,"numSubjects":null,"numUnits":null}), ["groupId", "comment", "numSubjects", "numUnits"];
    TrialFlowDrop => biodata::TrialFlowDrop, json!({"type":null,"comment":null,"reasons":[]}), ["type", "comment", "reasons"];
    TrialFlowReason => biodata::TrialFlowReason, json!({"groupId":null,"comment":null,"numSubjects":null}), ["groupId", "comment", "numSubjects"];
    TrialBaseline => biodata::TrialBaseline, json!({"populationDescription":null,"typeUnitsAnalyzed":null,"denoms":[]}), ["populationDescription", "typeUnitsAnalyzed", "denoms"];
    TrialBaselineMeasure => biodata::TrialBaselineMeasure, json!({"title":null,"description":null,"populationDescription":null,"paramType":null,"dispersionType":null,"unitOfMeasure":null,"calculatePct":null,"denomUnitsSelected":null,"denoms":[],"classes":[]}), ["title", "description", "populationDescription", "paramType", "dispersionType", "unitOfMeasure", "calculatePct", "denomUnitsSelected", "denoms", "classes"];
    UncertainLocation => biodata::UncertainLocation, json!({"sequence":"NC_000001.11","span":{"start":{"min":0,"max":0},"end":{"min":1,"max":1}}}), ["sequence", "span"];
    UncheckedRepresentation => biodata::UncheckedRepresentation, json!({"source":"synthetic text","notation":"CM000001.1:g.1A>G","assembly":"GRCh38"}), ["source", "notation", "assembly"];
    UniProtFeature => biodata::UniProtFeature, json!({"protein":"P00001","span":{"start":{"min":0,"max":0},"end":{"min":1,"max":1}},"kind":{"label":"synthetic text","codings":[]},"description":null,"id":null,"original":null,"alternative":[],"evidence":[]}), ["protein", "span", "kind", "description", "id", "original", "alternative", "evidence"];
    UnmappedAssertion => biodata::UnmappedAssertion, json!({"classification":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null},"review_status":null,"conditions":[]}), ["classification", "attribution", "review_status", "conditions"];
    VaersNotice => biodata::VaersNotice, json!({"kind":"message","text":"Synthetic notice"}), ["kind", "text"];
    VaersRow => biodata::VaersRow, json!({"label":{"l":"Synthetic"},"reports":{"v":"1"},"percent":{"v":"100"}}), ["label", "reports", "percent"];
    VaersScope => biodata::VaersScope, json!({"variable":{"code":"D8.V12"},"value":{"code":"00"}}), ["variable", "value"];
    VaersTable => biodata::VaersTable, json!({"vaccine":{},"scope":{"variable":{},"value":{}},"grouping":{},"dataset":{},"measures":[],"measure_metadata":[],"report_total":"1","footer":{"label":{},"reports":{},"percent":{}},"rows":[],"notices":[]}), ["vaccine", "scope", "grouping", "dataset", "measures", "measure_metadata", "report_total", "footer", "rows", "notices"];
    Variant => biodata::Variant, json!({"ids":[],"representations":[],"genes":[],"unchecked_representations":[{"source":"synthetic text","notation":"CM000001.1:g.1A>G","assembly":"synthetic assembly"}]}), ["ids", "representations", "genes", "unchecked_representations"];
    VariantAssertion => biodata::VariantAssertion, json!({"kind":"scv","domain":"germline","record":null,"submitter":null,"statement_unmapped":false,"statement":null,"unmapped":null,"detail":null}), ["kind", "domain", "record", "submitter", "statement_unmapped", "statement", "unmapped", "detail"];
    VariantTranscript => biodata::VariantTranscript, json!({"component":"synthetic.ann","transcript":"NM_000000.1","gene":null,"hgvs_c":"c.1A>T","hgvs_p":null}), ["component", "transcript", "gene", "hgvs_c", "hgvs_p"];
    VocabularyTerm => biodata::VocabularyTerm, json!({"id":"a","parents":["b"],"apart":["c"],"other_names":["d"]}), ["id", "parents", "apart", "other_names"];
    WhoIvdProduct => biodata::WhoIvdProduct, json!({"id":"0001-001-00","native_rows":[]}), ["id", "native_rows"];
    WhoIvdRow => biodata::WhoIvdRow, json!({"product_name":"synthetic text","product_code":"synthetic text","assay_format":"synthetic text","manufacturer":"synthetic text","marker":"synthetic text","regulatory_version":"synthetic text","prequalification_year":"synthetic text"}), ["product_name", "product_code", "assay_format", "manufacturer", "marker", "regulatory_version", "prequalification_year"];
    WhoIvdSummary => biodata::WhoIvdSummary, json!({"id":"0466-046-00","product_name":"synthetic text","manufacturer":"synthetic text","marker":"synthetic text","prequalification_year":"synthetic text"}), ["id", "product_name", "manufacturer", "marker", "prequalification_year"];
    WithUnit => biodata::WithUnit<i64>, json!({"value":1,"unit":null}), ["value", "unit"];
    WithdrawnGene => biodata::WithdrawnGene, json!({"hgnc_id":"HGNC:1","symbol":"SYNTH1","hgnc_status":"entry_withdrawn","unlisted_hgnc_status":null,"merged_into":[]}), ["hgnc_id", "symbol", "hgnc_status", "unlisted_hgnc_status", "merged_into"];
    DrugEssentialMedicineDecision => biodata::DrugEssentialMedicineDecision, json!({"decision":"DecisionToAdd","date":null,"list":null}), ["decision", "date", "list"];
    DrugEssentialMedicineListing => biodata::DrugEssentialMedicineListing, json!({"id":"1","url":"https://example.org/eml/1","alternative_to":null,"list":null,"section":null,"indication":null,"icd11":null,"status":null,"added":null,"decisions":[],"children":null,"alternatives":[],"atc":[],"formulations":[],"committee":null}), ["id", "url", "alternative_to", "list", "section", "indication", "icd11", "status", "added", "decisions", "children", "alternatives", "atc", "formulations", "committee"];
    DrugFdaDocument => biodata::DrugFdaDocument, json!({"id":"synthetic text","url":null,"date":null,"type":null}), ["id", "url", "date", "type"];
    DrugFdaIngredient => biodata::DrugFdaIngredient, json!({"name":null,"strength":null}), ["name", "strength"];
    DrugFdaLatestSubmission => biodata::DrugFdaLatestSubmission, json!({"date":"2001-01-01","submission_type":null,"submission_number":"1","status":null,"submission_class_code":null}), ["date", "submission_type", "submission_number", "status", "submission_class_code"];
    DrugFdaLetterPurpose => biodata::DrugFdaLetterPurpose, json!({"text":"synthetic text","document_id":"synthetic text","url":"https://example.org/letter.pdf"}), ["text", "document_id", "url"];
    DrugFdaOriginalApproval => biodata::DrugFdaOriginalApproval, json!({"date":"2001-01-01","submission_number":"1"}), ["date", "submission_number"];
    DrugFdaProduct => biodata::DrugFdaProduct, json!({"product_number":"001","brand_name":null,"active_ingredients":[],"dosage_form":null,"route":null,"marketing_status":null,"reference_drug":null,"reference_standard":null,"te_code":null}), ["product_number", "brand_name", "active_ingredients", "dosage_form", "route", "marketing_status", "reference_drug", "reference_standard", "te_code"];
    DrugFdaProperty => biodata::DrugFdaProperty, json!({"code":null}), ["code"];
    DrugFdaSubmission => biodata::DrugFdaSubmission, json!({"event":{"record":"NDA000001","product_number":null,"jurisdiction":null,"status":null,"kind":null,"dates":[],"indication":null,"attribution":{"approved":null,"published":null,"source":"synthetic text","record":null,"version":null,"release":null,"submitter":null,"evaluated":null,"url":null}},"submission_number":"1","review_priority":null,"submission_class_code":null,"submission_class_code_description":null,"submission_property_type":null}), ["event", "submission_number", "review_priority", "submission_class_code", "submission_class_code_description", "submission_property_type"];
    DrugRecall => biodata::DrugRecall, json!({"header":{"recall_number":"D-0001-2026","classification":null,"status":null,"firm":null,"product_description":null,"initiated":null,"reported":null},"reason":null,"distribution_pattern":null,"code_info":null,"voluntary_mandated":null}), ["header", "reason", "distribution_pattern", "code_info", "voluntary_mandated"];
    DrugRecallHeader => biodata::DrugRecallHeader, json!({"recall_number":"D-0001-2026","classification":null,"status":null,"firm":null,"product_description":null,"initiated":null,"reported":null}), ["recall_number", "classification", "status", "firm", "product_description", "initiated", "reported"];
    DrugSafetyCommunication => biodata::DrugSafetyCommunication, json!({"id":"synthetic text","title":"synthetic text","date":null,"issued":null,"updated":null,"url":"https://example.org/dsc","applications":[],"drugs":[]}), ["id", "title", "date", "issued", "updated", "url", "applications", "drugs"];
    DrugSafetySignal => biodata::DrugSafetySignal, json!({"product":"synthetic text","signal":"synthetic text","additional_information":"","quarter":"synthetic text","url":"https://example.org/signals"}), ["product", "signal", "additional_information", "quarter", "url"];
    DrugWhoRow => biodata::DrugWhoRow, json!({"reference":"SYN001","inn_dosage_form_strength":"","product_type":"","therapeutic_area":"","applicant":"","dosage_form":"","basis_of_listing":"","date_of_prequalification":"","prequalified_on":null,"prequalified_on_status":null}), ["reference", "inn_dosage_form_strength", "product_type", "therapeutic_area", "applicant", "dosage_form", "basis_of_listing", "date_of_prequalification", "prequalified_on", "prequalified_on_status"];
    DrugWithdrawal => biodata::DrugWithdrawal, json!({"drug":"synthetic drug","indication":"synthetic indication","approval_date":"","withdrawal_date":"","url":"https://example.org/withdrawals","indication_url":null}), ["drug", "indication", "approval_date", "withdrawal_date", "url", "indication_url"];
    PurpleBookDesignationCount => biodata::PurpleBookDesignationCount, json!({"license_type":"351(k) Biosimilar","unlisted_license_type":null,"count":1}), ["license_type", "unlisted_license_type", "count"];
    PurpleBookLicensedProduct => biodata::PurpleBookLicensedProduct, json!({"number":"000001","brand":"synthetic brand","proper":"synthetic proper"}), ["number", "brand", "proper"];
    PurpleBookPresentation => biodata::PurpleBookPresentation, json!({"bla":"BLA000001","product_number":"001","name":"synthetic name","proper_name":"synthetic proper","applicant":null,"reference_name":"","reference_proper_name":"","reference_bla":null,"reference_bla_candidates":[],"strength":null,"device":null,"route":null,"license_type":"351(a)","unlisted_license_type":null,"interchangeable":false,"approval_date":null,"interchangeability_date":null,"first_interchangeable_exclusivity_expiration":null}), ["bla", "product_number", "name", "proper_name", "applicant", "reference_name", "reference_proper_name", "reference_bla", "reference_bla_candidates", "strength", "device", "route", "license_type", "unlisted_license_type", "interchangeable", "approval_date", "interchangeability_date", "first_interchangeable_exclusivity_expiration"];
    PurpleBookProduct => biodata::PurpleBookProduct, json!({"bla":"BLA000001","name":"synthetic name","other_names":[],"proper_name":"synthetic proper","other_proper_names":[],"applicant":null,"other_applicants":[],"references":[],"presentation_count":1,"designations":[],"earliest_approval_date":null,"approval_dates":[],"approval_date_unreported":null,"earliest_interchangeability_date":null,"interchangeability_dates":[],"interchangeability_date_unreported":null,"first_interchangeable_exclusivity_expirations":[],"first_interchangeable_exclusivity_expiration_unreported":null}), ["bla", "name", "other_names", "proper_name", "other_proper_names", "applicant", "other_applicants", "references", "presentation_count", "designations", "earliest_approval_date", "approval_dates", "approval_date_unreported", "earliest_interchangeability_date", "interchangeability_dates", "interchangeability_date_unreported", "first_interchangeable_exclusivity_expirations", "first_interchangeable_exclusivity_expiration_unreported"];
    PurpleBookReference => biodata::PurpleBookReference, json!({"name":"synthetic name","proper_name":"synthetic proper","bla":null,"bla_candidates":[]}), ["name", "proper_name", "bla", "bla_candidates"];
    AuthorList => biodata::AuthorList, json!({"authors":["Synthetic A"]}), ["authors"];
    DeviceProductCodeCount => biodata::DeviceProductCodeCount, json!({"product_code":"XXX","count":1}), ["product_code", "count"];
    DrugFdaApplication => biodata::DrugFdaApplication, json!({"name":null,"products":[],"latest_submission":null,"original_approval":null}), ["name", "products", "latest_submission", "original_approval"];
    DrugFdaLetterReference => biodata::DrugFdaLetterReference, json!({"document_id":"synthetic text","url":null}), ["document_id", "url"];
    DrugLabelTableContext => biodata::DrugLabelTableContext, json!({"table_header":null,"table_caption":"synthetic caption"}), ["table_header", "table_caption"];
    DrugSafetySignalReport => biodata::DrugSafetySignalReport, json!({"caution":"synthetic caution"}), ["caution"];
    HgvsNormalization => biodata::HgvsNormalization, json!({"normalized":null,"corrected":null,"mappings":[],"version":[],"hgvs":null,"fits":[]}), ["normalized", "corrected", "mappings", "version", "hgvs", "fits"];
    HgvsNormalizationField => biodata::HgvsNormalizationField, json!({"field":"synthetic field","value":""}), ["field", "value"];
    HgvsTranscriptFit => biodata::HgvsTranscriptFit, json!({"hgvs":"NM_000001.1:c.1A>T","genomic":null}), ["hgvs", "genomic"];
    TrialDocumentCover => biodata::TrialDocumentCover, json!({"version":null}), ["version"];
    GeneMatch => biodata::GeneMatch, json!({"kind":"alias","text":"SYNTH1A"}), ["kind", "text"];
}
