# Neutral types left in BioMCP

This review lists the public types in BioMCP's `biomcp-types` and `biomcp-adapters` crates that hold content BioData's boundary covers. It counts every other public type in those crates as BioMCP's own, by kind. It moves nothing and changes nothing in BioMCP.

## Sources read

- BioMCP: `origin/main` at commit `873f2fa62c5490fec01a38066b0177a8e00e5f45`, crates `crates/biomcp-types` and `crates/biomcp-adapters`. The local checkout was clean at that commit.
- BioData: `crates/biodata` at commit `859d653`, read with `git show`. The 0006 worktree's checkout sits at a later commit, so this review did not read its working files.
- Rules: BioData's Boundary section in `CLAUDE.md`, the 2026-11-01 ruling that BioData holds pure content, and BioMCP's 2026-10-23 decision that BioData holds neutral entity values, identifiers, coordinates, notation and vocabularies and `biomcp-types` holds BioMCP requests, replies, source identities and their schemas.
- Closing check (ticket 0054, 2026-12-12): BioMCP `origin/main` at commit `d28779886`, and BioData main at `bfb4c3f`. The candidate and wrapper sections below record what holds each row now. The counts and the lists by kind still describe commit `873f2fa`.

## How each type was filed

BioData holds pure content. A type is a candidate when it states an entity, an identifier, a coordinate, a notation, a vocabulary term, or a publisher's record of an entity, and carries none of the consumer concerns below.

A consumer concern is one of these:

- a request, a request echo or a source selector;
- a reply envelope, a fetch status or a reply status;
- a page, a cursor, an offset, a total, a capped list or a search aggregate;
- an index or a position;
- a snapshot, a fetch timestamp, or a database mapping.

"Status" here means fetch or reply status. A publisher's status for an entity, such as a recall status, a trial status or an HGNC gene status, is content. "Source identity" here means BioMCP's source registry, its snapshots and its fetch timestamps. A publisher's release version and a link to a publisher's record are content.

A type that adds one consumer concern to BioData content is a wrapper. It stays in BioMCP and should hold the BioData type and not copy its fields. This review counts wrappers as BioMCP-owned, in their own kind.

Every other BioMCP-owned type has one of these kinds:

- Request: a command, query, selector, filter, input or request echo.
- Reply: an envelope, card, page, section, result, status, health report, help text, error, freshness stamp, BioMCP-computed aggregate, or an adapter's reply to BioMCP. Adapter stream decoders that assemble a reply are filed here.
- Paging: an offset, total, window, position list, continuation or capped list.
- Source identity: a source enum, source or key declaration, component terms, a snapshot, or a source record reference.
- Raw source row: a row that carries a consumer concern in a publisher's wire shape, a deserialization row, an untyped cell map, or a row tied to an aggregator's record.

## Candidates

The review found 80 candidates: 76 in `biomcp-types` and 4 in `biomcp-adapters`. None is left in BioMCP. Each family ticket deleted its rows here as it moved them and named the BioData records under "Moved records". The closing check (ticket 0054, 2026-12-12) read BioMCP's `origin/main` at commit `d28779886` and BioData's main at `bfb4c3f`, which already holds the BioData values of BioMCP's last open closing tickets (1493 and 1497 to 1499). It deleted the last 42 rows. This table says what holds each of them now.

| BioMCP type | BioData type that holds it now |
|---|---|
| `ArticleInput` | Its variants are BioData's `Pmid`, `Pmcid`, `Doi` and `EuropePmcId`; the union stays in BioMCP as a request input (below). Reply rows name an article with `ArticleIdentity`. |
| `DrugFdaProduct`, `DrugFdaIngredient`, `DrugFdaProperty` | The BioData types of the same names. |
| `DrugFdaSubmission`, `DrugFdaDocument` | The BioData types of the same names, which BioMCP's wrappers of the same names flatten (below). |
| `DrugRecallHeader` | `DrugRecallHeader`. |
| `DrugRecallCard` | `DrugRecall`, which BioMCP re-exports as `DrugRecallCard`. |
| `DrugWhoRow` | `DrugWhoRow`. |
| `DrugWhoCard` | Its rows are `DrugWhoRow`; BioMCP's wrapper keeps only the request echo (below). |
| `GwasReportedGene`, `GwasLocus`, `GwasCountry`, `GwasAncestry`, `GwasAssociation`, `GwasEffectAllele`, `GwasTrait` | The BioData types of the same names. |
| `GwasStudy` | `GwasStudy`, which BioMCP's reply body of the same name flattens (below). |
| `GnomadCounts` | `GnomadCounts`, with `GnomadPopulation`. |
| `Withdrawn` (adapter) | `WithdrawnGene`. |
| `NciEligibility` | `TrialStructuredEligibility` and a list of `TrialCriterion`. |
| `NciCriterion` | `TrialCriterion`. |
| `NciEligibilityStructured` | `TrialStructuredEligibility`, which holds `TrialEligibility`. |
| `NciOutcome` | `TrialCodedOutcome`. |
| `NciArm` | `TrialCodedArm`. |
| `NciIntervention` | `TrialInterventionConcept`. |
| `NciDisease` | `TrialDisease`. |
| `NciDiseaseRef` | `TrialDiseaseRef`. |
| `NciTrialBiomarker` | `TrialBiomarker`. |
| `OrganizationCoordinates` | `TrialCoordinates`, inside `TrialOrganization`. |
| `RecurrenceStudy` | `Study`. |
| `AssertionCondition`, `UnmappedAssertion`, `AssertionDetail`, `AssertionConditionRelationship`, `AssertionDocument`, `AssertionAssessment` | The BioData types of the same names. |
| `CivicNativeClaim`, `CivicTherapy` | The BioData types of the same names. |
| `CivicCondition` | `DiseaseConcept`. |
| `OncokbConcept` | `DiseaseConcept` for a tumor type and `DrugConcept` for a drug. |
| `OncokbCitation` | `TextCitation`. |

### Names still declared in BioMCP

Six of those names are still declared in BioMCP. None holds content of its own:

- `ArticleInput` (`biomcp-types` `article/input.rs`) is a request input. It reads a caller's text as one of four BioData article identifiers, and it also reads a `doi.org` link, which is a lookup rule rather than an identifier. Requests hold it, and a reply holds it only to echo the selector the caller sent (such as `ArticleCardItem.input`); BioMCP's wrapper list files it as a request.
- `DrugFdaSubmission` and `DrugFdaDocument` (`drug/fda.rs`) are wrappers. Each flattens the BioData record of the same name and adds what BioMCP read: a submission's documents and the purpose a linked letter states, and a selected document's letter text.
- `DrugWhoCard` (`drug/who.rs`) is a wrapper: the reference the request asked for, which this review already said was a request echo, and BioData `DrugWhoRow` rows.
- `GwasStudy` (`gwas/response.rs`) is BioMCP's reply body. It flattens BioData's `GwasStudy` under BioMCP's own reply schema.
- `Withdrawn` (`biomcp-adapters` `hgnc/withdrawn.rs`) is now private to the HGNC adapter: a row of HGNC's withdrawn-symbols file as read, which the adapter converts to BioData's `WithdrawnGene`.

## Wrap, not move

The review named 10 BioMCP types that hold BioData content plus one consumer concern, to stay in BioMCP and hold the BioData type, as the ruling's adverse event example says. They are counted as BioMCP-owned in the "Wrapper" kind. Each now holds the BioData type, or is gone because BioMCP uses the BioData type directly.

| BioMCP type | BioData type it holds now | Concern BioMCP adds |
|---|---|---|
| `AdverseEventDrug` | `FaersDrug`, flattened | Its position in the report's drug list, and the sizes of the identifier lists BioMCP pages. |
| `AdverseEventReaction` | `FaersReaction`, flattened | Its position in the report's reaction list. |
| `AdverseEventDevice` | `MaudeDevice`, flattened | Its position in the report's device list. |
| `AdverseEventNarrativeItem` | `MaudeNarrative`, flattened | Its position in the report's narrative list. |
| `CellLineHeader` | `CellLineIdentity` | The variations a filtered search matched, capped. |
| `TrialHeader` | `TrialProtocolSummary` | Capped condition and intervention names, and the arms BioMCP matched. |
| `GeneHeader` | `GeneSearchRow`, flattened | The search match. |
| `Indexing` | Gone: BioMCP uses `ArticleIndexing`. | None. |
| `BiomarkerHeader`, `BiomarkerCard` | Gone: BioMCP's pages hold `BiomarkerConcept` and `BiomarkerConceptDetail`. | None. |

### Vocabularies outside the count

Some vocabularies in `biomcp-types` are written with BioData's `canonical_enum!`, `native_enum!` or `wire_enum!` macros, so the `pub enum` count below does not see them. A separate scan found 16 neutral vocabularies among them:

- `CitationIntent` (`response/article.rs`) and `OpenAccessStatus` (`response/article/pdf.rs`).
- `AnnotationKind` (`response/article_sections.rs`), which names gene, variant, disease and chemical mentions. Its declared order is BioMCP's tie order, which a move would not keep.
- `CivicStatus`, `CivicKind` and `CivicSignificance` (`response/civic_vocabulary.rs`).
- `AssertionKind` (`response/variant_assertions.rs`), which names the VCV, RCV, SCV and expert-panel record scopes. `AssertionDomain` (same file), which names the germline, somatic clinical impact and oncogenicity classification domains; ticket 0040 replaced it with BioData's `ClassificationType`.
- `DrugRecallClassification` (`drug/recall.rs`).
- `NciTrialPhase` (`response/nci_phase.rs`) and `NciBiomarkerUse` (`query/trial/biomarker.rs`), which names inclusion and exclusion use of a trial biomarker.

`AlphaGenomeStrand` duplicates BioData's `Strand` in a publisher's spelling. This review checked `AlphaGenomeBiosampleType` and `AlphaGenomeOntologyType` and left them out. They describe the tracks of a prediction model's output, not a biomedical entity, and the ontology names they hold already appear among BioData's identifier namespaces. The scan did not classify the other macro-written types, most of which are section, selector and filter words.

At the closing check, each vocabulary named here is a BioData value under its own name, except three. `AssertionDomain` gave way to BioData's `ClassificationType`. `OpenAccessStatus` gave way to the access category that `AuthorPaperAccess` keeps as Semantic Scholar writes it. `NciBiomarkerUse` stays in BioMCP as a trial search filter: it is the inclusion or exclusion criterion a caller's trial search asks for, and BioData's `TrialBiomarker` keeps NCI's own criterion as published.

## Moved records

- Articles use `ArticleCitation` for bibliographic metadata and `Article` for a publication with checked identifiers. `AbstractPart`, `MeshHeading`, `MeshQualifier`, `PublicationType`, and `PublicationRelation` (with its kind and direction) are BioData values.
- Article sections use `ArticleIndexing`, `ArticleTldr`, `ArticleCitationCounts`, `AnnotatedEntity` with `AnnotationKind`, `FigureCaption`, `SupplementFile` with `SupplementFileKind`, and `PmcRecordVersion`; a PDF link is the paper access record `AuthorPaperAccess`, which keeps the access category and license as Semantic Scholar writes them; literature search uses `CitationIntent`, `LitVarCandidate` and `ArticleSentence`. An article row's key is an `ArticleIdentity` holding its preferred identifier, which may now be a Semantic Scholar paper ID; Semantic Scholar's external IDs are an `ArticleIdentity` and its authors are `AuthorByline`.
- The remaining article values (ticket 0048): a search row's archive access is `ArticleAccess`, its iCite count is `ArticleCitationCounts`, and a citation's intents and influential flag are `CitationClassification` with its passages as `CitationContext`; LitVar record IDs are `LitVarId`; capped affiliations hold `Affiliation`; a PMC full-text body is `ArticleFrontMatter`, `ArticleBodyBlock` with `ArticleParagraph`, `ArticleReference`, `ArticleBodyPart` with `ArticleBodyPartKind`, `ArticleBodyContext` and `ArticleBodyExcerpt`; supplementary spreadsheets are `SupplementSheet` and `SupplementSheetRow`.
- Diseases use `Disease` for publisher content and `DiseaseConcept` for the source identifier and label.
- Protein cards use `ProteinInteraction` and `InteractionEvidence` for STRING partners and `ProteinChemblTarget` for ChEMBL targets.
- Cell lines use `CellLineChemblRecord` for ChEMBL's cell record. A publisher's release version and date is `SourceRelease`, which Cellosaurus and ChEMBL both state. BioMCP's cell line header and card hold `CellLineIdentity`, which resolves the `CellLineHeader` row above: the reply carries complete species and disease lists, and only the Markdown view caps them.
- BioMCP's recurrence reply holds `Study`, which resolves the `RecurrenceStudy` row above.
- cBioPortal rows use `StudySample`, `StudyMutation`, `StudyMutationAllele`, `StudyStructuralVariant` and `StudyCopyNumberCounts`. They keep the snake-case field names BioMCP already publishes, unlike the camel-case study metadata records.
- NIH RePORTER awards use `Grant`, `GrantInstitute`, `GrantOrganization` and `GrantInvestigator`.
- NCI trial sections, biomarkers and organizations (ticket 0037) use `TrialDisease`, `TrialDiseaseRef`, `TrialBiomarker`, `TrialInterventionConcept`, `TrialCriterion`, `TrialStructuredEligibility` (which holds `TrialEligibility`), `TrialCodedOutcome`, `TrialCodedArm`, `TrialSiteSummary`, `TrialOrganization` (with `TrialCoordinates`), `BiomarkerConcept`, `BiomarkerConceptDetail` and the `NciTrialPhase` and `NciTrialStatus` vocabularies. The biomarker and organization counts are the publisher's trial counts, so they are content, not search aggregates.
- ClinicalTrials.gov posted results (ticket 0043) use `TrialResultRecord` and its records: `TrialPostedOutcome` with `TrialResultGroup`, `TrialResultDenominator`, `TrialResultCount`, `TrialResultClass`, `TrialResultCategory`, `TrialResultMeasurement` and `TrialResultAnalysis`; `TrialParticipantFlow`, `TrialFlowPeriod`, `TrialFlowMilestone`, `TrialFlowAchievement`, `TrialFlowDrop` and `TrialFlowReason` for participant flow; `TrialBaseline` and `TrialBaselineMeasure` for baseline characteristics; and `TrialAdverseEvents`, `TrialEventGroup`, `TrialEvent` and `TrialEventStats` for adverse events. They keep the registry's camel-case field names and numeric strings. `TrialProtocol` (schema version 2) gains the acronym, official title, reason the study stopped, primary purpose, `TrialEnrollment`, the has-results flag and the results-first-posted date, and holds the values a search row shows as `TrialProtocolSummary`, flattened so its JSON keeps its field names. BioMCP's search rows hold the summary and its trial cards hold the protocol, instead of copying their fields.
- Adverse events (ticket 0033): FAERS codes for seriousness, sex, age unit, reporter qualification, drug role, action taken and reaction outcome are code and meaning pairs, so BioMCP drops its `_label` words. `FaersReportHead` and `MaudeReportHead` hold a report without its rows, for BioMCP's cards and the four row wrappers above. CDC WONDER VAERS tables are `VaersTable`, `VaersRow`, `VaersScope` and `VaersNotice`, with cells kept as text maps (`VaersCell`). `AdverseEventReportSummary` is the identity line BioMCP's header repeats, and `FaersReactionCount` is one bucket of an openFDA count reply.
- Gene sections use `ClinGenDosage`, `ClinGenGeneDosage`, `ClinGenActionabilityRow`, `ClinGenActionabilityPair`, `ClinGenRegion` and `ClinGenRegionDosage` for ClinGen; `ClinGenValidity` and `GenccSubmission` (in `disease`) for gene-disease curations; `Constraint` for gnomAD constraint; `GeneExpression`, `TissueNtpm`, `CancerPtpm`, `RnaAbundance` and `RnaUnit` for Human Protein Atlas expression; `Oncokb`, `OncokbCard`, `OncokbTranscript` and `OncokbGeneType` for OncoKB's gene statements (shapes only, no OncoKB data); `CivicGene` for CIViC's gene entry; and `WithdrawnGene` for a withdrawn HGNC record. They move with their field names unchanged, so BioMCP's replies keep their JSON. Gene search rows use `GeneSearchRow` (ticket 0051): the HGNC values a row shows, under `Gene`'s field names, so BioMCP's rows hold it instead of copying fields from `Gene` and keep their JSON.
- CIViC and curated knowledge-base statements (ticket 0041) use `CivicProfile`, `CivicProfileName`, `CivicMember`, `CivicStatement`, `CivicCommonStatement` (which flattens `Statement`), `CivicNativeClaim` and `CivicTherapy`, with the `CivicStatus`, `CivicKind`, `CivicSignificance` and `CivicFeatureType` vocabularies, each of which keeps a value CIViC adds later. A publisher's own entry and link is `PublisherRecord`. `CivicCondition` and the tumor half of `OncokbConcept` were duplicates of `DiseaseConcept` and use it. OncoKB's variant annotation is held in neutral names, shapes only with no OncoKB data: `CuratedVariant` for the resolved gene, alteration, release and curation flags, `CuratedImplication` for an implication, `TextCitation` for a non-PubMed citation and `DrugConcept` for a drug with an optional identifier. BioMCP's match class, claim pages, request echo and text windows stay in BioMCP's wrappers.
- Diagnostics use `GtrTestVersion` under the names BioMCP's replies show, split into `GtrTestHeader` (identity, name, `GtrLaboratory`, method categories and specimens) and `GtrTestDetails` (`GtrNativeStatus`, dates, codes, `GtrLabCertification`, `GtrLabAddress`, directors and links). GTR gene and condition rows are `GtrGeneRow` and `GtrConditionRow` with `GtrConditionMention`. FDA records are `DeviceSubmissionHeader` and `DeviceSubmissionMetadata` (parts of `DeviceSubmission`), `DeviceClearance`, `DeviceRecallHeader`, `DeviceRecall` and `DeviceRecallSummary`; WHO search rows are `WhoIvdSummary`; companion diagnostic rows are `CompanionRowText`, `CompanionBiomarkerText` and `CompanionRowLinks`.
- ClinVar and ClinGen variant assertions (ticket 0040) use `VariantAssertion`, which holds a `Statement` or an `UnmappedAssertion` and an `AssertionDetail` (with `AssertionCondition`, `AssertionConditionRelationship`, and `AssertionDocument` with its `AssertionAssessment` rows); `ClinvarIncluded` for a record that appears only inside other variations; the `AssertionKind` vocabulary, which the record's structure decides rather than a publisher spelling; and BioData's existing `ClassificationType` for the domain, now open so a type ClinVar adds later keeps its element name. Whether a row matches the accession a caller asked for, and whether an evidence-repository outcome contradicts its own identifier, are BioMCP's own and stay in its row wrapper. Field names are unchanged, so BioMCP's replies keep their JSON.
- GWAS Catalog content uses `GwasAssociation`, `GwasEffectAllele`, `GwasCatalogAllele`, `GwasCatalogAlleleKind`, `GwasTrait`, `GwasStudy`, `GwasStudySample`, `GwasLocus`, `GwasReportedGene`, `GwasAncestry` and `GwasCountry` (ticket 0035). gnomAD allele counts use `GnomadCounts`, which holds a checked `PopulationFrequency` when the release is known, and `GnomadPopulation` for one allele's exome and genome counts; they replace BioMCP's `GnomadCounts`, the content half of `VariantPopulation`, and the seven gnomAD adapter carriers.
- Disease catalog sites (`DiseaseSite`), cross-references with their outbound targets (`DiseaseXref`), Orphanet epidemiology (`OrphanetEpidemiology`, `OrphanetPrevalence`) and HPO release matches (`HpoDiseaseMatch`, `HpoTermMatch`, `HpoGeneLink`) are BioData values. Monarch phenotype matches (`PhenotypeMatch`, `PhenotypeBestMatch`, `PhenotypeMatchTerm`, `PhenotypeMatchMethod`) and OLS ancestor rows (`PhenotypeAncestor`, `PhenotypeTermStatus`) are BioData values. Pathway search rows use `Pathway`.
- Other variant content (ticket 0042): Cancer Hotspots counts are `HotspotRecord` and `HotspotAlternate`; a COSMIC record as an aggregator carries it is `CosmicRecord` (a shape only, no COSMIC data), whose start and end pair becomes a `GenomicInterval`; predictor context arrays are `PredictorContext`; snpEff-style transcript rows are `VariantTranscript`; AlphaGenome's tracks, genes, biosamples, ontology terms and scores are `AlphaGenomeTrack`, `AlphaGenomeGene`, `AlphaGenomeBiosample`, `AlphaGenomeOntology`, `AlphaGenomeValue` and `AlphaGenomeScalar` with their six vocabularies, and a vocabulary number outside AlphaGenome's list is kept in an `unlisted_*` field. AlphaGenome's requested variant and interval use `vcf::Site`, which now reads and writes JSON, and `GenomicInterval`. BioMCP's match classes (hotspot membership, COSMIC identity), its own transcript match flag and the aggregator record key stay in BioMCP's wrappers.
- Remaining publisher values of the drug and variant families (ticket 0049): a heading as the drug label prints it is `DrugLabelHeading`; the label's own recent major changes lines and section headings are `DrugLabelOutline`; the subsection heading above a passage BioMCP found, which the label may not name, is `DrugLabelPassage`; DDInter's interaction level as published is `DrugInteractionLevel`; ClinVar's own variation title is `ClinvarVariationTitle`. `DrugRecordDetails` (schema version 2) gains `brand_names` and `code_names`, the names the record types as brand or research code; its four name lists partition the record's names, each name in one list only. A database release number a drug row page states uses the existing `SourceRelease`. No existing record fit the five new ones: `DrugLabelSection` and `DrugLabelReference` hold a section's text and a label's identity, not a heading alone or the label's own outline; `DrugInteractionClaim` is a whole pair; and `Variant` sits under BioMCP's `identity` key, so a title there would move BioMCP's `label` key. Field names are unchanged, so BioMCP's replies keep their JSON.
- A drug card as a whole is `DrugRecord` (ticket 0052): the card's `DrugIdentity`, its `DrugRecordDetails` under their own field names, and its four `DrugIdentityRelation` lists, so a source's card conversion returns one record. `DrugRecordDetails::partitioned` lists each name once, by the same rule.
- The last publisher values BioMCP held itself (ticket 0053), each flattened or held under BioMCP's present field names so its replies keep their JSON: a Drugs@FDA search row's shared brand, products and submissions are `DrugFdaApplication`, an unread letter's identifier and address `DrugFdaLetterReference`, FDA's quarterly-report caution `DrugSafetySignalReport`, and a label table's headings and caption `DrugLabelTableContext`; publisher release dates and months are `SourceReleaseDate` and registry versions `SourceReleaseVersion`, both kept as written; checked timestamps are `SourceTimestampValue` and `SourceLocalTimestampValue`, moved with their checks; an openFDA product-code bucket is `DeviceProductCodeCount`, CPIC phenotype wording `PgxPhenotype`, and a trial document's printed cover version `TrialDocumentCover`, beside `TrialDocument` so the manifest record stays unchanged; a paper's author names are `AuthorList`; and a normalization service's answer is `HgvsNormalization` with `HgvsNormalizationField` rows and `HgvsTranscriptFit` transcripts (a statement about a variant, not a name-resolution trace, by the PM's 2026-12-12 ruling). A normalization service's message body is `HgvsNormalizationMessage` (ticket 0055), held under the consumer's `text` key beside the category and code it keeps.
- Publisher text BioMCP kept under plain field names (ticket 0056), each a named value whose JSON is the bare string, so BioMCP's replies keep their JSON: a drug label's wording is `DrugLabelWording` and a Drug Safety Communication page's text `DrugSafetyCommunicationText`; text read from a PDF is `DocumentText`; fragments of a PMA approval order statement, an NCI trial text field and an OncoKB narrative field are `PmaApprovalOrderText`, `NciTrialText` and `OncokbText`; a supplement cell's text is `SupplementCellText`; a supplementary file's archive address is `SupplementUrl`, which `SupplementFile` gains as an optional `url` (absent unless a reader matched the file to the archive's list, so its JSON is otherwise unchanged); a gene search match is `GeneMatch { kind, text }` beside `MatchKind`; and an aggregator's component caveat is `VariantComponentNote`. Values that BioMCP held as `Text` hold `Text`; values it held as unchecked strings keep the text exactly, empty included.

## Counts

The counting command, run from BioMCP's repository root:

```
git grep -E '^\s*pub (struct|enum) ' 873f2fa62c5490fec01a38066b0177a8e00e5f45 -- crates/biomcp-types crates/biomcp-adapters | wc -l
```

It prints 580: 420 in `biomcp-types` and 160 in `biomcp-adapters`. The count includes eight lines inside `macro_rules!` bodies, each written `pub struct $name` or `pub enum $name`. This review files each of those lines once, by what its macro generates. The count excludes `pub(crate)` items and types written through BioData's enum macros.

| Kind | biomcp-types | biomcp-adapters | Total |
|---|---|---|---|
| Candidate | 76 | 4 | 80 |
| Wrapper | 10 | 0 | 10 |
| Request | 81 | 6 | 87 |
| Reply | 183 | 88 | 271 |
| Paging | 19 | 4 | 23 |
| Source identity | 14 | 9 | 23 |
| Raw source row | 37 | 49 | 86 |
| Total | 420 | 160 | 580 |

BioMCP owns 500 of the 580 types, wrappers included.

The eight macro template lines are filed as follows. `adverse_event/response.rs`, `author/response.rs`, `pgx/response.rs`, `phenotype/mod.rs` and `response_page.rs` generate reply pages and sections. `protein/query/relation.rs`, `query/pathway/relation.rs` and `query/disease/source.rs` generate requests and request selectors.

Under the restated rule, this revision moved six types out of source identity. `CellLineRelease` is a publisher's release version, so it is a candidate. `SourceTimestamp`, `SourceTimestampValue`, `SourceLocalTimestampValue`, `SourceDateTime`, `SourceDateTimeValue` and `SourceUpdated` are filed as replies, because they stamp each reply with its source's freshness. `SourceRecord` stays source identity by the PM's ruling. `AnnotatedEntity` is filed as a reply, because the PubTator adapter merges mentions and counts them, so its `count` is an aggregate BioMCP computes.

## Types this review was unsure about

- `ArticleInput` and `ArticleKey` are identifier unions, and BioMCP also uses them as request inputs. This review files them as candidates by analogy with BioData's `AuthorId`. `CellLineInput`, `ProteinInput` and `GeneInput` are filed as requests, because they mix identifiers with lookup keys or free text.
- `ClinGenValidity`, `GenccSubmission`, `Dosage` and the three OncoKB gene types are curated source statements. Their BioData module could be `disease`, `gene::annotations` or `variant::statement`.
- `CivicGene` and `DrugWhoCard` each carry one field to drop on a move: the connection total and the request echo. If the PM reads those fields as making them wrappers, the candidate count falls by two and the wrapper count rises by two.
- The six source timestamp types could also be read as neutral timestamp notation. This review files them as replies because BioMCP uses them only as reply freshness stamps.
- `DrugHeader` duplicates BioData's `DrugIdentity` but carries BioMCP's `DrugSource`, so it is filed as a reply. Ticket 0044 gives `DrugIdentity` the version, effective date, application numbers and routes the header copied, so the header can hold a `DrugIdentity` and name its namespace as its source. `DiseaseHeader` carries BioMCP's `DiseaseOntology` selector, so it is filed as a reply.
- `HotspotRecord` carries a membership match and is filed as a raw source row. `VariantComponent` holds a version and license next to BioMCP's component terms and is filed as source identity.
- The AlphaGenome stream decoders in `biomcp-adapters` (`Envelope`, `ScoreEnvelope` and `TensorStream`) are filed as replies because they assemble an adapter reply. They fit none of the kinds exactly.

## BioMCP-owned types by kind

These lists let a reviewer sample each kind. Paths are under each crate's `src/`.

### Request in biomcp-types (81)

`adverse_event/query.rs`: `AdverseEventSearch`, `AdverseEventGet`; `author/query.rs`: `AuthorSearch`, `AuthorGet`, `AuthorPapersQuery`; `cell_line/query.rs`: `CellLineInput`, `CellLineSearch`, `CellLineGet`, `CellLineAssayCountQuery`; `drug/civic.rs`: `DrugOncokbLookup`; `drug/command.rs`: `DrugGetCommand`; `drug/query.rs`: `DrugSearch`, `DrugGet`; `drug/who.rs`: `DrugWhoGet`; `gwas/command.rs`: `GwasSearchCommand`, `GwasGetCommand`; `gwas/get.rs`: `GwasGet`, `GwasAssociationGet`, `GwasStudyGet`; `gwas/search.rs`: `GwasSearch`; `pgx/command.rs`: `PgxGetCommand`; `pgx/query.rs`: `PgxSearch`, `PgxGet`, `PgxAnnotationGet`; `phenotype/query.rs`: `PhenotypeSearch`, `PhenotypeGet`; `protein/query/relation.rs`: `$name`, `ProteinSequenceQuery`; `protein/query.rs`: `ProteinInput`, `ProteinSearch`, `ProteinGet`; `query/article_edges.rs`: `ArticleEdges`; `query/article_evidence.rs`: `ArticleEvidence`; `query/article_get.rs`: `ArticleGet`; `query/article_pdf.rs`: `ArticlePdf`; `query/article_recommend.rs`: `ArticleRecommend`; `query/article.rs`: `ArticleSort`, `ArticleType`, `ArticleSearch`; `query/article_supplement.rs`: `ArticleSupplement`; `query/article_text.rs`: `ArticleText`; `query/biomarker.rs`: `BiomarkerSearch`, `BiomarkerGet`; `query/commands.rs`: `Request`, `Rewrite`, `CommandSpec`; `query/diagnostic/get.rs`: `DiagnosticGet`; `query/diagnostic/mod.rs`: `DiagnosticSearch`; `query/disease.rs`: `DiseaseSearch`, `DiseaseGet`; `query/disease/source.rs`: `$name`; `query/gene_input.rs`: `GeneInput`; `query/gene.rs`: `GeneGet`, `GeneSearch`; `query/organization.rs`: `OrganizationSearch`; `query/pathway/get.rs`: `PathwayGet`; `query/pathway/relation.rs`: `$name`; `query/pathway/search.rs`: `PathwaySearch`; `query/recurrence.rs`: `VariantRecurrenceQuery`; `query/trial_document.rs`: `TrialDocumentGet`; `query/trial/filters.rs`: `TrialStatusFilter`, `TrialPhaseFilter`; `query/trial_get.rs`: `TrialGet`; `query/trial.rs`: `TrialSearch`; `query/validation.rs`: `QueryInvalid`; `query/variant_assertions.rs`: `VariantAssertionsGet`; `query/variant_input.rs`: `VariantInput`, `VariantNamespace`; `query/variant_normalize.rs`: `VariantNormalize`; `query/variant_population.rs`: `VariantPopulationQuery`; `query/variant.rs`: `VariantGet`; `query/variant_search.rs`: `VariantRegion`, `MyVariantQuery`, `VariantSearch`; `response/envelope.rs`: `EmptyQuery`; `response/gene.rs`: `SyncQuery`; `response/help.rs`: `HelpQuery`; `response/trial.rs`: `TrialParameter`; `response/variant_query.rs`: `VariantGetQuery`; `study/query.rs`: `StudySearch`, `StudyGet`.

### Request in biomcp-adapters (6)

`alphagenome/request.rs`: `DnaseRequest`; `alphagenome/score.rs`: `ScoreRequest`; `oncokb/variant.rs`: `Query`; `seer/mod.rs`: `Statistic`, `Selection`; `seer/selectors.rs`: `Selector`.

### Reply in biomcp-types (183)

`adverse_event/response.rs`: `AdverseEventHeader`, `AdverseEventPage`, `AdverseEventFaersCard`, `AdverseEventMaudeCard`, `$name`, `AdverseEventIdentifiers`; `author/response.rs`: `AuthorPage`, `AuthorCards`, `AuthorCardItem`, `$name`, `OrcidWorks`; `cell_line/response.rs`: `CellLinePage`, `CellLineCard`, `CellLineSections`, `CellLineNames`, `CellLineXrefs`, `CellLineVariants`, `CellLineIdentityPage`, `CellLineChembl`, `CellLineAssayCount`; `drug/civic.rs`: `DrugCivicStreams`, `DrugCivicPage`, `DrugCivicClaim`, `DrugCivicProfile`; `drug/fda.rs`: `DrugFdaCandidate`, `DrugFdaPage`; `drug/recall.rs`: `DrugRecallPage`; `drug/response.rs`: `DrugHeader`, `DrugCard`, `DrugPage`, `DrugLabelText`, `DrugLabel`, `DrugTargets`, `DrugIndications`, `DrugCivic`, `DrugApprovals`, `DrugRegulatory`, `DrugInteractions`, `DrugXrefs`; `drug/who.rs`: `DrugWhoPage`; `gwas/response.rs`: `GwasPage`, `GwasAssociationCard`, `GwasLoci`, `GwasAncestries`; `pgx/response.rs`: `PgxHeader`, `$name`, `PgxRecommendations`, `PgxCard`, `PgxDiplotype`, `PgxAnnotations`, `PgxAnnotation`; `phenotype/mod.rs`: `PhenotypeTermCard`, `$name`; `predictor.rs`: `VariantPredictors`, `VariantConservation`, `VariantCosmic`; `protein/response.rs`: `ProteinDomains`, `ProteinComplexes`, `ProteinCard`, `ProteinCardItem`, `ProteinSections`, `ProteinSequenceResult`, `ProteinFunctionResult`; `research.rs`: `ResearchHit`, `ResearchEnvelope`, `ResearchSearch`, `ResearchFetch`; `response/alphagenome.rs`: `AlphaGenomeScorerPage`, `VariantAlphaGenome`; `response/article_cards.rs`: `ArticleResolution`, `ArticleMatch`, `ArticleCardItem`, `ArticleCards`; `response/article/evidence.rs`: `CitationContexts`, `CitationParagraphs`, `ArticleEvidenceResult`, `ArticleRecommendations`; `response/article/pdf.rs`: `PdfLink`, `PdfSaved`, `ArticlePdfResult`; `response/article.rs`: `ArticleItem`, `ArticlePage`, `ArticleEdgePage`; `response/article_sections.rs`: `ArticleSections`, `AnnotatedEntity`; `response/article/supplement.rs`: `Supplements`, `SupplementContent`, `ArticleSupplementResult`; `response/article_text.rs`: `FullText`, `ArticleTextResult`, `TextContent`, `ArticleSaved`; `response/biomarker.rs`: `BiomarkerPage`, `BiomarkerResult`; `response/catalog.rs`: `SchemaCatalog`, `SchemaEntry`; `response/diagnostic.rs`: `DiagnosticCandidate`, `GtrCard`, `DiagnosticCard`, `DiagnosticPmaCard`; `response/disease.rs`: `DiseaseHeader`, `DiseaseCard`, `DiseaseAssociationItem`; `response/envelope.rs`: `Envelope`; `response/error.rs`: `ErrorEnvelope`; `response/gene/clingen.rs`: `ClinGenGene`; `response/gene_discovery.rs`: `Match`, `GeneResolution`; `response/gene/gencc.rs`: `GenccGene`; `response/gene.rs`: `GeneItem`, `GeneCards`, `GenePage`, `SyncResult`, `GeneSections`; `response/health.rs`: `Health`, `SourceHealth`, `HttpHealth`, `ComponentHealth`, `DisableGroup`, `DisabledComponent`, `ConfigurationHealth`, `ConfigurationNotice`; `response/help.rs`: `Help`, `HelpCommand`, `HelpArgument`, `HelpWord`; `response/nci_detail.rs`: `NciTrialSections`; `response/nci_trial.rs`: `NciTrial`, `NciTrialPage`, `NciTrialCards`, `NciTrialItem`; `response/organization.rs`: `OrganizationPage`; `response/packet.rs`: `ReplyData`; `response_page.rs`: `$name`; `response/pathway.rs`: `PathwayPage`, `PathwayCard`, `PathwayGenes`, `WikiPathwaysSync`; `response/problem.rs`: `Problem`; `response/recurrence.rs`: `VariantRecurrence`, `RecurrenceTerms`; `response/section.rs`: `Section`; `response/source.rs`: `SourceOutcome`, `SourceNotice`; `response/step.rs`: `Step`; `response/store.rs`: `StoreClean`, `StoreSize`; `response/trial_condition.rs`: `TrialConditionResolution`; `response/trial_document.rs`: `TrialDocumentSaved`, `TrialDocumentResult`; `response/trial_get.rs`: `TrialCards`, `TrialCardItem`, `TrialSections`, `TrialArmRecord`, `TrialContactRecord`; `response/trial.rs`: `TrialPage`; `response/usage.rs`: `UsageError`, `UsageArguments`; `response/variant_assertions.rs`: `VariantAssertions`, `VariantAssertion`; `response/variant_civic.rs`: `VariantCivic`, `CivicProfile`, `CivicStatement`; `response/variant_hotspots.rs`: `VariantHotspots`; `response/variant_normalize.rs`: `VariantNormalization`, `NormalizationResult`; `response/variant_oncokb.rs`: `VariantOncokb`; `response/variant_population.rs`: `VariantPopulation`, `VariantGwas`, `VariantPopulationResult`; `response/variant.rs`: `VariantCard`, `VariantHeader`, `VariantSections`, `VariantPage`; `study/response.rs`: `StudyPage`, `StudyCard`, `StudyFiles`; `response/source_timestamp/date_time.rs`: `SourceDateTimeValue`, `SourceDateTime`; `response/source_timestamp/local.rs`: `SourceLocalTimestampValue`; `response/source_timestamp.rs`: `SourceTimestamp`; `response/source_timestamp/updated.rs`: `SourceUpdated`; `response/source_timestamp/value.rs`: `SourceTimestampValue`.

### Reply in biomcp-adapters (88)

`allele_registry/mod.rs`: `Resolution`; `alphagenome/envelope.rs`: `Envelope`; `alphagenome/score_envelope.rs`: `ScoreEnvelope`; `alphagenome/score_reply.rs`: `ScoreGroup`, `ScoreReply`; `alphagenome/tensor.rs`: `TensorStream`; `cbioportal/mod.rs`: `Cohort`, `MutationPage`; `cbioportal/studies/files.rs`: `Directory`; `cbioportal/studies/sections.rs`: `Records`; `cellosaurus/mod.rs`: `Page`, `Card`; `chembl/cell.rs`: `CellPage`; `chembl/pages.rs`: `Molecules`, `Mechanisms`, `Indications`; `civic/mod.rs`: `GeneCivic`; `clinvar/search.rs`: `SearchPage`; `complex_portal/mod.rs`: `Complex`, `Collection`; `cpic/read.rs`: `Page`; `ctgov/detail.rs`: `Detail`; `ctgov/mod.rs`: `SearchPage`; `decl/bundle.rs`: `BundleReply`; `drugsfda/mod.rs`: `Page`; `europepmc/mod.rs`: `Search`; `faers/detail.rs`: `Detail`; `faers/search.rs`: `Page`; `fda_510k/mod.rs`: `Failure`; `fda_cdx/search.rs`: `Search`; `fda_device_recall/mod.rs`: `Page`, `Failure`; `fda_drug_recall/mod.rs`: `Page`, `Failure`; `fda_pma/mod.rs`: `Records`; `gnomad/mod.rs`: `GeneConstraint`; `gtr/get.rs`: `Record`; `gtr/search.rs`: `Search`; `gwas/get.rs`: `Rows`; `gwas/map.rs`: `Association`; `gwas/mod.rs`: `Page`; `hgnc/mod.rs`: `HgncBundle`; `hpo/mod.rs`: `Record`; `icite/mod.rs`: `Publication`; `interpro/mod.rs`: `Page`; `jats/mod.rs`: `Body`; `litvar/mod.rs`: `Selection`, `Search`; `mapped/refusals.rs`: `Refusal`; `mapped.rs`: `Mapped`; `maude/positions.rs`: `Report`; `monarch/mod.rs`: `Page`; `monarch/phenotype/mod.rs`: `Page`, `Record`; `mutalyzer/mod.rs`: `Resolution`; `mychem/mod.rs`: `DrugDocument`; `mydisease/mod.rs`: `Annotation`; `mydisease/native.rs`: `Record`; `mygene/mod.rs`: `GeneExtras`, `GeneBatch`; `myvariant/search.rs`: `SearchPage`; `nci/mod.rs`: `Page`, `Detail`; `ols/get.rs`: `Record`; `ols/search.rs`: `SearchPage`; `oncokb/mod.rs`: `GeneData`; `openfda_label/mod.rs`: `Page`; `openfda_label/search.rs`: `Search`; `pmc_oa/mod.rs`: `Document`; `pmc_oa/supplement.rs`: `Download`; `pubmed/efetch.rs`: `FetchedArticle`; `pubmed/mod.rs`: `SearchIds`; `pubtator/mod.rs`: `ArticleAnnotations`; `pubtator/search.rs`: `Search`; `reactome/discovery.rs`: `Page`; `reactome/relations.rs`: `Members`; `seer/mod.rs`: `Page`; `seer/selectors.rs`: `SelectorError`; `semantic_scholar/author/papers.rs`: `PapersPage`; `semantic_scholar/graph.rs`: `Edges`; `semantic_scholar/pdf.rs`: `PdfRecord`; `semantic_scholar/recommend.rs`: `Recommendations`; `semantic_scholar/search.rs`: `Search`; `uniprot/entry.rs`: `Entry`; `uniprot/search.rs`: `SearchPage`; `variantvalidator/mod.rs`: `Resolution`; `who_ivd/search.rs`: `Search`; `wikipathways/gpml.rs`: `Members`.

### Paging in biomcp-types (19)

`adverse_event/response.rs`: `AdverseEventRecords`, `AdverseEventIdentifierRecords`; `drug/response.rs`: `DrugRecords`, `DrugLabelFragment`; `gwas/get.rs`: `GwasSectionPage`; `gwas/response.rs`: `GwasPageQuery`; `pgx/response.rs`: `PgxPageInfo`; `query/article_supplement.rs`: `SheetRows`; `research.rs`: `ResearchSearchMetadata`; `response/diagnostic.rs`: `DiagnosticRegulatoryFragment`; `response/gene/pathways.rs`: `Capped`; `response/nci_detail.rs`: `NciEligibilityPage`, `NciTextPage`; `response/page.rs`: `PoolInfo`, `PageInfo`; `response/pathway.rs`: `PathwayPageInfo`; `response/trial_get.rs`: `TrialEligibilityPage`, `TrialRecords`; `response/variant_civic.rs`: `CivicClaimPage`.

### Paging in biomcp-adapters (4)

`faers/positions.rs`: `Positions`; `maude/positions.rs`: `Positions`; `native_positions.rs`: `NativePositions`; `native_window.rs`: `NativeWindow`.

### Source identity in biomcp-types (14)

`author/query.rs`: `AuthorSearchSource`; `drug/source.rs`: `DrugSource`; `pgx/response.rs`: `PgxAnnotationIdentity`; `predictor.rs`: `VariantComponent`, `ComponentTerms`, `ComponentUpload`, `ComponentLabel`; `query/article_edges.rs`: `EdgeSource`; `response/key.rs`: `KeyHelp`, `RegisteredKey`, `RegisteredKeys`; `response/pathway.rs`: `WikiPathwaysCatalogReceipt`; `response/section.rs`: `SourceRecord`; `study/response.rs`: `StudySnapshot`.

### Source identity in biomcp-adapters (9)

`decl/bundle.rs`: `BundleDecl`, `Bundle`; `decl/probe.rs`: `Probe`; `decl.rs`: `Guidance`, `KeyDecl`, `SourceDecl`; `registry/component.rs`: `Component`; `registry/records.rs`: `RecordKind`, `RecordDeclaration`.

### Raw source row in biomcp-types (37)

`adverse_event/response/rows.rs`: `AdverseEventIdentityCounts`; `adverse_event/vaers.rs`: `VaersRow`, `VaersNotice`, `VaersScope`, `VaersSummary`; `drug/civic.rs`: `DrugCivicMember`; `predictor.rs`: `CosmicRecord`, `PredictorContext`; `response/alphagenome.rs`: `AlphaGenomeOntology`, `AlphaGenomeBiosample`, `AlphaGenomeTrack`, `AlphaGenomeGene`, `AlphaGenomeValue`; `response/alphagenome_scalar.rs`: `AlphaGenomeScalar`; `response/article/evidence.rs`: `EvidenceContext`, `EvidenceParagraph`; `response/article.rs`: `LitVarCandidate`, `ArticleSentence`; `response/article_sections.rs`: `Citations`; `response/article/supplement.rs`: `SupplementFile`, `SheetRow`, `FirstSheetRow`, `CellFragment`, `SheetInfo`; `response/article_text.rs`: `TextPart`, `FigureCaption`, `TextHit`; `response/nci_detail.rs`: `NciArmRecord`; `response/nci_trial.rs`: `NciMatchedSite`; `response/organization.rs`: `Organization`; `response/variant_civic.rs`: `CivicMember`; `response/variant_hotspots.rs`: `HotspotRecord`, `HotspotAlternate`; `response/variant_normalize.rs`: `NormalizationField`, `NormalizationMessage`; `response/variant_oncokb.rs`: `OncokbVariantRecord`; `response/variant.rs`: `VariantTranscript`.

### Raw source row in biomcp-adapters (49)

`alphagenome/tensor.rs`: `DataType`, `Tensor`; `cbioportal/map.rs`: `Mutation`; `chembl/map.rs`: `Molecule`, `Mechanism`, `Indication`; `drugsfda/map.rs`: `Application`; `gnomad/variant.rs`: `Variant`, `Va`, `CohortFrequency`, `Derivation`, `Cohort`, `Subset`, `Group`; `jats/body.rs`: `BodyRow`; `jats/parts.rs`: `Part`, `Row`; `jats/references.rs`: `Reference`, `Paragraph`; `jats/supplements.rs`: `Supplement`; `litvar/mod.rs`: `Variant`; `mydisease/native.rs`: `Component`, `Value`, `Reference`; `native_text.rs`: `NativeText`; `nci/mod.rs`: `Trial`; `oncokb/variant.rs`: `Annotation`, `MutationEffect`, `Citations`, `Drug`, `TumorType`, `Treatment`, `Implication`, `Abstract`, `ValidationError`; `openfda_label/map.rs`: `Record`; `opentargets/map.rs`: `Search`, `Drug`, `Mechanisms`, `Indications`; `pmc_oa/supplement.rs`: `Supplement`; `semantic_scholar/author/map.rs`: `Page`; `semantic_scholar/author/papers/row.rs`: `Paper`; `semantic_scholar/graph.rs`: `PaperSummary`, `Edge`; `semantic_scholar/pdf.rs`: `PdfLink`; `semantic_scholar/search.rs`: `Paper`; `sheet/mod.rs`: `Row`, `Sheet`.

### Wrapper in biomcp-types (10)

`response/biomarker.rs`: `BiomarkerHeader`, `BiomarkerCard`; `adverse_event/response/rows.rs`: `AdverseEventDrug`, `AdverseEventReaction`, `AdverseEventDevice`, `AdverseEventNarrativeItem`; `cell_line/response.rs`: `CellLineHeader`; `response/trial_header.rs`: `TrialHeader`; `article/indexing.rs`: `Indexing`; `response/gene_discovery.rs`: `GeneHeader`.
