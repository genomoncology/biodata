# Reconciliation of the two BioData crates

This record gives every public item of BioMCP's `biodata` crate and the second consumer's `biodata` crate one merge rule. The import ticket merges the crates by these rows. The record states the commits it read, and it is refreshed when BioMCP's PM names the extraction commit.

BioMCP commit: `bc6ca40de65c02c3e9aecce65b4a7294aa334727`
Second consumer commit: `e7da7041a6e83b557f9a9e6b3065ae0a66bc44b0`

Both commits were read at `crates/biodata`. File paths in the rows are relative to that folder.

## Check

`scripts/check-reconciliation.py BIOMCP_REPO SECOND_REPO` takes a local clone of each consumer. It builds each crate at its recorded commit with rustdoc, lists every public item, and fails when an item lacks exactly one row with one rule. Its docstring says what counts as an item and every way it fails. Run it after every refresh.

## Rules

| Rule | Meaning |
|---|---|
| MOVE | Only one crate has the item. It moves unchanged with its tests. A BioMCP item keeps its serde and schema impls, behind the features the serialization decision sets. A second consumer item that a schema addition reaches gains a schema impl behind the `schema` feature. |
| ONE | Both crates have one meaning for the item. The second consumer's item is the base and keeps its layout, parse behavior and serde. The merge adds BioMCP's schema impl behind the `schema` feature and any trait impl BioMCP needs. BioMCP's wire bytes do not change. |
| ONE-W | Both crates have one meaning for the item, and the second consumer's item is wider than BioMCP's wire. BioData holds one type that writes BioMCP's wire and keeps BioMCP's Rust API. The second consumer's wider fields, enum cases and coding systems join as optional additions, omitted when absent, and the second consumer adapts its code. The schema additions table lists each addition. |
| NAME | The items share a name but differ in meaning, or stay apart until their meaning is ruled. Both stay, and the note gives the new name. |

These rules apply to every row:

- Where both crates name one meaning differently, the second consumer's name wins and BioMCP's code renames. A BioMCP type that renames keeps its schema name.
- A ONE item returns the second consumer's error type. Each second consumer error type gains a `code()` method. The merged `Error` keeps BioMCP's code strings. No conversion joins the two. `IdError.code()` is `id.value.invalid`, because the compact shared error carries no namespace-specific variant. Its existing display text stays unchanged.
- The second consumer's private test cases and evidence (`tests/cases/private`, `tests/evidence/private` and `tests/private`) do not enter this public repository. The second consumer keeps them and runs them against the merged crate.
- The merged crate keeps one source file per value. A ONE item lives in the second consumer's file.

## Hot-path changes

The second consumer's hot-path values are the base. The target is no change. The table lists every change the rows make to them. The second consumer measures each change in its own repository with its output and index byte comparison, its lookup timing and the `catalog_speed` measurement in its private tests.

| Item | Change | Effect on layout, parse and cost |
|---|---|---|
| `Accession` in `src/value.rs` | Adds BioMCP's `schemars::JsonSchema` impl. | None. The impl builds only with `schema`, so the second consumer's build, which turns `schema` off, compiles none of it. |
| `Base` in `src/value.rs` | Adds BioMCP's schema impl. | None. As for `Accession`. |
| `Chromosome` in `src/reference.rs` | Adds BioMCP's schema impl. | None. As for `Accession`. |
| `parse_chromosome` in `src/reference.rs` | None. `ReferenceError` already has `code()`. | None. |
| `Position` in `src/hgvs/nucleotide.rs` | None. | None. |
| `AlleleKey` in `src/coordinate.rs` | None. `CoordinateError` already has `code()`. | None. |
| `Span` in `src/outcome.rs` | None. | None. |
| The HGVS parser in `src/hgvs/` | None. Two of its functions exceed BioMCP's line limit and get named lint exceptions instead of a split (see Lints below). | None. |
| `NaEdit` in `src/hgvs/nucleotide.rs` | Ticket 0073 gives `Same` an `Option<Nucleotide>` so a caller can inspect the stated reference base. | `c.123A=` and `c.123=` keep their distinct spellings. Their edits serialize as `{"same":"A"}` and `{"same":null}`, respectively. RNA retains lowercase HGVS text and uses uppercase nucleotide letters in JSON. |
| `ProteinChange` in `src/hgvs/protein.rs` | Ticket 0024: `Same` holds `Option<ProteinRange>` instead of `Option<ProteinSite>`, so a protein identity can cover a range. | None measured. Sizes and alignments of `ProteinSite`, `ProteinRange`, `ProteinChange`, `hgvs::Change`, `Hgvs`, `alteration::Change` and `Alteration` stay 8/4, 16/4, 48/8, 96/8, 144/8, 144/8 and 168/8 bytes on 64-bit targets, pinned by `tests/hgvs_layout.rs`. Every input that parsed before parses the same way and serializes to the same bytes in every serde format; the parser drops one early refusal check. Code that builds or matches `Same(Some(site))` adapts to `Same(Some(site.into()))` and reads `range.start`. |

## Known conflicts

| Conflict | Finding at the recorded commits | Rule |
|---|---|---|
| Variant ID spelling | Both crates write published text such as `rs123`. | ONE. |
| Ensembl gene ID | BioMCP's `GeneRef` uses `EnsemblGeneId`, which keeps an optional version. The second consumer's `GeneRef` uses an unversioned `AccessionBase`. | NAME. Two gene reference types stay; the `GeneRef` row says how. |
| Population frequency fields | BioMCP now has every field the second consumer has. BioMCP's fractions are `Fraction` and its fields are private; the second consumer's fractions are `f64` and its fields are public. | ONE-W, with no schema additions. |
| Coding systems | Both write `{system, code}` with the same spellings for BioMCP's systems. The second consumer adds five more. The two shared ClinVar systems now exist in BioMCP too. | ONE-W. `Coding` takes the union of systems, listed in the schema additions table. |
| Tags on the HGVS change enums | The second consumer's HGVS enums serialize externally tagged in snake case, with no deserializer and no schema. BioMCP's wire enums are internally tagged with `deny_unknown_fields` and a schema. BioMCP has no HGVS values today. | MOVE, with the tags unchanged. |

## Rulings and open points

The import ticket settles the required subject and protein-site schema questions:

1. `Statement.subject` becomes `Subject`. `From<VariantRef> for Subject` preserves every existing variant subject's JSON bytes. BioMCP adapts its Rust field construction.
2. The second consumer's `GeneRef` gains schema name `SymbolGeneRef`. `SourceGeneRef` retains schema name `GeneRef`. Categorical site validation converts `site.gene` into `SourceGeneRef` before comparing it with the case's gene.

## Extraction drift

The frozen extraction commit is the new baseline for every existing BioMCP case, field and schema. Differences between it and the earlier reconciliation source do not authorize another change on import. Existing cases remain byte-identical. The refreshed inventory adds the source haplotype, source reference, profile expression, coding notation, identifier, upload time and publisher coding values and removes the error types now folded into `Error`.

The PM settled both new conflicts in the import ticket:

- `Curie` adopts BioMCP's frozen grammar. It refuses a local part containing `:` or beginning `/`. This narrows the second consumer's parser and keeps the published schema exact.
- `ClinvarReviewStatusCode` merges into `ReviewStatus`; `ClinvarAlleleOriginCode` merges into `AlleleOrigin`. Both keep the second consumer's publisher-label `FromStr` and keep BioMCP's schema names. Their serialization keeps every BioMCP case byte-identical. BioMCP's switch adapts its construction.

## Schema additions

Each ONE-W row adds these to BioMCP's `biodata.*` schemas, in every schema that holds the named `$defs` key or root. Every addition is optional and omitted when absent, except where the last column says otherwise. A new `$defs` key comes from the second consumer's item of that name, which moves under its MOVE row, together with the second consumer's types that item holds. A gene in an addition uses `SourceGeneRef` (schema name `GeneRef`), which holds every value of the second consumer's `GeneRef`.

| Type | Addition | Kind | New `$defs` | Required |
|---|---|---|---|---|
| `Attribution` | `approved` | field, `PartialDate` | none | no |
| `Attribution` | `published` | field, `PartialDate` | none | no |
| `Proposition` | `gene_disease_validity`, `haploinsufficiency`, `triplosensitivity`, `gene_role` | enum cases | none | no |
| `Statement` | `method` | field | `Method` | no |
| `Statement` | `mode_of_inheritance` | field, `Term` | none | no |
| `Statement` | `criteria_not_met` | field, list of `Text`, omitted when empty | none | no |
| `Statement` | `status` | field, `Term` | none | no |
| `Statement` | `subject` with level `gene` or `region` | cases of a required field | the gene and region subject shapes | yes, within added subject cases only |
| `VariantRef` | level `categorical` | case | `Category` (`amplification`, `deletion`, `fusion`, `exon_mutation`, `oncogenic_mutation`, `residue`) | no, as a case |
| `VariantRef` | `categorical.gene`, `categorical.category`, `categorical.label` | fields inside the new case | none | yes, inside the new case only |
| `VariantRef` | `categorical.partner`, `categorical.region`, `categorical.edit`, `categorical.site` | fields inside the new case | `Region`, `ProteinSite` | no; `ProteinSite.gene` uses `SymbolGeneRef` |
| `PredictorScore` | `gene` | field, `SourceGeneRef` | none | no |
| `PredictorScore` | `transcript` | field | `TranscriptId` | no |
| `PopulationFrequency` | none | | | |
| `Coding` | systems `clinvar_classification_type`, `so`, `hpo`, `clingen_gene_validity_2017`, `clingen_dosage_score` | `oneOf` cases | `ClinvarClassificationCode`, `SoCode`, `HpoInheritanceCode`, `ClingenGeneValidity2017Code`, `ClingenDosageScoreCode` | no |
| `SequenceLocation` | none | | | |
| `GeneSymbol` | none | | | |

### Shared schema change map

The source baseline is the raw `JsonSchema` output at the frozen commit, before a consumer changes it for replies. All shared types that implement that trait retain their root schema name. `RefSeqPrefix`, `EnsemblFeature`, `LrgPart` and `Error` have no standalone schema in that baseline.

| Raw schema | Changes |
|---|---|
| `Attribution` | Optional `approved` and `published` properties. |
| `Proposition` | Cases `gene_disease_validity`, `haploinsufficiency`, `triplosensitivity`, `gene_role`. |
| `Coding` | Five systems and their code definitions, as the additions table lists. Existing cases stay intact. |
| `VariantRef` | A categorical case and its reachable definitions, as the additions table lists. |
| `PredictorScore` | Optional `gene` and `transcript`, plus reachable additions. |
| `Statement` | Optional `method`, `mode_of_inheritance`, `criteria_not_met`, `status`; `subject.$ref` changes from `VariantRef` to `Subject`. `Subject` adds gene and region cases while preserving the existing variant branch. |
| `PopulationFrequency`, `Term`, `UniProtFeature` | No direct field change. Reachable definitions acquire the additions above. |
| `Variant` | No direct field change. Its `VariantId` definition acquires the exact bound narrowing below. |
| `OmimId` | Six arbitrary digits narrow to `[1-6]` followed by five digits, matching the checked constructor range. |
| `ClinVarVariationId`, `ClinVarAlleleId` | Positive decimal bound changes from `u64` to `u32`; their frozen prefixes are unchanged. |
| `VcvId`, `RcvId`, `ScvId` | Optional positive decimal version bound changes from arbitrary length to `u32`. |
| `CosmicId` | Positive decimal suffix bound changes from arbitrary length to `u64`. |
| `VariantId` | Its embedded variation and Cosmic alternatives acquire those bounds; all seven alternatives remain in their frozen order. |
| `OmimId` | The parser and constructor narrow to 100000 through 699999; the schema becomes `[1-6][0-9]{5}`. |

The added subject definitions are `Subject`, `GeneSubjectWire`, `GeneLevel`, `RegionSubjectWire` and `RegionLevel`. Added category details reach `Category`, `ProteinSite`, `SymbolGeneRef`, `Region`, `RegionKind`, `TranscriptReference`, and their existing scalar dependencies. `PredictorScore.transcript` adds `TranscriptId`. `Method` and the five added coding payloads have their own definitions. A new `SymbolGeneRef` states an unversioned `ENSG` gene ID and the checked `GeneSymbol` label, so it does not claim arbitrary accession families.

No existing enum case, required property or definition is removed. The required subject reference change above is explicit. Every other observed difference is an optional addition, a newly reachable definition, or one of the eight named pattern changes. The remaining shared schemas retain their frozen shape.

### Affected published schema IDs

The table names every frozen `biodata.*` schema that directly describes or holds a changed raw schema. The changes in each cell follow the raw schema table above, including changes in a reachable definition.

| Published schema ID | Changed raw schemas it holds |
|---|---|
| `biodata.authorization-event/4` | `Attribution` |
| `biodata.clinvar-allele-id/2` | `ClinVarAlleleId` |
| `biodata.clinvar-variation-id/2` | `ClinVarVariationId` |
| `biodata.cosmic-id/1` | `CosmicId` |
| `biodata.disease-association/7` | `Attribution` |
| `biodata.disease-relation/4` | `Attribution` |
| `biodata.disease-statistic/4` | `Attribution` |
| `biodata.disease-synonym/3` | `Attribution` |
| `biodata.drug-identity-relation/5` | `Attribution` |
| `biodata.drug-indication-claim/7` | `Attribution` |
| `biodata.drug-interaction-claim/7` | `Attribution` |
| `biodata.drug-label-reference/4` | `Attribution` |
| `biodata.drug-label-section/4` | `Attribution` |
| `biodata.drug-product/5` | `Attribution` |
| `biodata.drug-target-relation/7` | `Attribution` |
| `biodata.gene/7` | `OmimId` |
| `biodata.omim-id/1` | `OmimId` |
| `biodata.population-frequency/8` | `Attribution`, `ClinVarAlleleId`, `ClinVarVariationId`, `PopulationFrequency`, `VariantId`, `VariantRef`, `VcvId` |
| `biodata.rcv-id/2` | `RcvId` |
| `biodata.scv-id/2` | `ScvId` |
| `biodata.statement/7` | `Attribution`, `ClinVarAlleleId`, `ClinVarVariationId`, `Coding`, `Proposition`, `Statement`, `Term`, `VariantId`, `VariantRef`, `VcvId` |
| `biodata.variant-id/3` | `VariantId` |
| `biodata.variant/7` | `Variant`, `VariantId` |
| `biodata.vcv-id/2` | `VcvId` |

## Changes to the second consumer's parsing

BioData's own types hold BioMCP's limits. These narrow what the second consumer's parsers accept. None is a hot-path value. The second consumer's PM confirms each.

| Type | Change |
|---|---|
| `GeneSymbol` in `src/value.rs` | Refuses symbols over 255 bytes. |
| `OmimId` in `src/identifier.rs` | Constructor and parser accept 100000 through 699999. |
| `Curie` in `src/variant/statement/reference.rs` | Refuses local parts containing `:` or beginning `/`. |
| `Text` in `src/source_text.rs` | Refuses unsafe control characters and text beyond the frozen bound; `from_source` visibly escapes controls. |
| `HgvsText` in `src/source_text.rs` | Refuses spaces, nonnumeric bodies outside the explicit positionless forms, and nonprotein bodies on protein references. |
| `Expression` in `src/variant/notation.rs` | Applies the same body check to chromosome expressions. |
| `VcvId`, `RcvId` and `ScvId` in `src/identifier.rs` | Refuse ten-digit numbers. |

One later change widens the second consumer's parsing instead. Ticket 0024 makes a protein identity over a range, such as `p.Ala2_Gly3=`, parse through `hgvs::parse` and `alteration::parse` as a `ProteinChange::Same` value, where both parsers refused it with `hgvs.protein_range_equality.unsupported`. That code is removed because nothing raises it. A range identity that starts at a stop is refused with `hgvs.protein_edit.invalid`, as a deletion's range is.

## Other compatibility effects at extraction

- `PartialDate` keeps the frozen schema. Its parser additionally rejects calendar-impossible days, including `2023-02-29` and `2024-02-30`; this is an explicit schema/parser subset exception.

- `PopulationFrequency` keeps BioMCP's validator. Mitochondrial-field placement checks only the explicitly stated build, rather than searching both builds as the second consumer did.
- Existing shared record schemas keep BioMCP's openness to extra fields. The second consumer's `deny_unknown_fields` does not narrow those schemas or their matching parsers.
- `AccessionBase` retains compact parsed storage. An LRG spelling with redundant zeros, such as `LRG_0001t01`, serializes canonically as `LRG_1t1`. Fixed-width RefSeq and Ensembl digits retain their zeros. This is the PM's explicit wire exception.
- `VcvId`, `RcvId`, `ScvId` retain optional `NonZeroU32` versions and version-sensitive equality and hashing. `same_accession` compares only the accession number for consumers that need that identity. Each version pattern narrows from arbitrary positive decimal to the exact `u32` bound.
- `CosmicId` retains `NonZeroU64`; its suffix pattern narrows from arbitrary positive decimal to the exact `u64` bound.
- `ClinVarVariationId` and `ClinVarAlleleId` retain `NonZeroU32`; their patterns narrow from the frozen `u64` bound to `u32`. `VariantId` incorporates the narrower variation and Cosmic patterns. These are disclosed acceptance deltas, not optional additions.
- `OmimId` additionally narrows to the constructor range 100000 through 699999; the schema is `[1-6]` followed by five digits. This is the eighth pattern narrowing. No remaining pattern changes are intended. Each narrowed numeric pattern uses the same width bound as its parser.

## Frozen schema exceptions

The PM's 1.0 ruling preserves the frozen schema shapes. Exact scalar and field-shape properties remain in `tests/schema_contract.rs`. Existing relational, resource and canonical-construction rules remain parser-only by class. The table records the known boundaries, including the scalar gaps explicitly retained for 1.0. `tests/schema_exceptions.rs` exercises each independent rule through the public deserializer and proves that the frozen schema accepts its rejected witness. The existing calendar witness stays in `tests/schema_contract.rs`. No exception permits changing a parser or weakening the scalar properties.

| Value | Parser-only rules | Boundary witnesses |
|---|---|---|
| `Span0` | Start does not follow end. | `span_order` |
| `Bound` | Stated limits are ordered; at least one limit is nonnull; limits fit their integer storage. The last two are retained scalar gaps in the frozen shape. | `bound_order`, `bound_needs_a_nonnull_limit`, `bound_integer_storage_limit` |
| `UncertainSpan0` | The start and end ranges are compatible; at least one end is nonnull; an approximate flag requires an exact single-point bound on that end. | `uncertain_span_order`, `uncertain_span_needs_a_nonnull_end`, `uncertain_span_approximate_requires_point` |
| `Allele` | The reference length matches the location; at least one allele side is nonempty. | `allele_reference_length`, `allele_needs_a_nonempty_side` |
| `Expression` | The value follows a supported form and agrees with its declared syntax. | `expression_requires_a_supported_form`, `expression_syntax_matches_value` |
| `PartialDate` | The day exists in the stated calendar month and year. | `partial_date_schema_differs_only_for_impossible_calendar_days` |
| `Mane` | Inline accession patterns omit the version storage bound and canonical RefSeq width check. These are retained scalar gaps. | `mane_version_storage_limit`, `mane_refseq_canonical_width` |
| `Accession`, `AccessionBase`, `HgvsText` | Parsing retains the input resource budget even though the frozen LRG pattern admits unbounded redundant zeros. | `accession_resource_budget` |
| `VariantRef` leaf | An allele or protein leaf has at least one source identity or label. | `variant_leaf_needs_an_identity` |
| `VariantRef` haplotype | The accession is unversioned, the member list is nonempty, and the separately stated version forms a valid accession. | `haplotype_accession_is_unversioned`, `haplotype_has_members`, `haplotype_has_a_parseable_separate_version` |
| `ProfileExpression` | Source text follows its grammar, its parsed tree agrees with the supplied tree, and parsing retains depth and node budgets. The grammar also constrains Boolean operands and negation. | `profile_source_grammar`, `profile_source_tree_agreement`, `profile_expression_depth_budget`, `profile_expression_node_budget` |
| `VariantRef` profile with an expression | Members carry source records, those records are unique, and they cover every expression reference. Source-form and profile-member level restrictions remain expressed in the schemas. | `profile_members_have_source_records`, `profile_member_records_are_unique`, `profile_members_cover_expression_references` |
| `PopulationFrequency` | Allele count does not exceed its number; ancestry and group-maximum labels are exclusive; mitochondrial fields agree with the stated accession and build. | `population_count_does_not_exceed_number`, `population_group_labels_are_exclusive`, `population_fields_match_the_stated_accession_build` |
| `VariantRef` categorical | A partner requires fusion; region or edit requires exon mutation; edit uses the SO edit vocabulary; a site appears exactly for residue and names the same gene. | `categorical_partner_requires_fusion`, `categorical_region_or_edit_requires_exon_mutation`, `categorical_edit_uses_the_edit_vocabulary`, `categorical_site_is_present_exactly_for_residue`, `categorical_site_names_the_same_gene` |
| `ProteinSite` | The last position does not precede the first. | `protein_site_order` |
| `Subject` region | The interval states a build. | `region_subject_needs_build` |

These rules propagate into every containing record. Plain records and closed vocabularies add no independent parser-only rule. A post-1.0 follow-up reviews the retained scalar gaps and how future schema versions state parser-only constraints; it does not change the 1.0 shapes during this import.

## Architecture proposals

The import ticket holds the PM's rulings on these proposals.

### Crate layout

Options: one crate with features; a small workspace that splits parsers from entity values. One crate keeps one version, one pin for BioMCP and one lint set, and both consumers already use one crate. A workspace isolates compile time but adds versions to keep in step. Recommendation: one crate named `biodata`, with modules from both consumers and the features below.

### Serialization

Options: serde always on, as BioMCP has it; serde behind a feature, as the second consumer has it. Recommendation: a `serde` feature, off by default, and a `schema` feature that turns on `serde` and adds `schemars`. BioMCP turns on `schema`. BioMCP's derives move to `cfg_attr(feature = "serde", ...)`, which changes no bytes when the feature is on. No `schemars` derive or impl builds without `schema`. The hot-path values compile as they do today when the features are off.

### Lints

Recommendation: the union of both lint sets, at the stricter level of each. Rust: `unsafe_code`, `unreachable_pub` and `missing_debug_implementations` forbidden, as the second consumer has them, and `missing_docs` denied. Clippy: both deny lists, which adds `too_many_lines`, `disallowed_methods` and `disallowed_types` to the second consumer's set. `clippy.toml` takes the union of both disallowed lists and BioMCP's line threshold of 80. At the recorded commits, BioMCP's crate passes the union with no change. The second consumer's crate fails it only on `too_many_lines`, in these functions, which get `#[expect(clippy::too_many_lines, reason = ...)]`:

| Function | File |
|---|---|
| `unsupported` | `src/alteration/deferred.rs` |
| `body` | `src/hgvs/nucleotide.rs` |
| `edit` | `src/hgvs/protein.rs` |
| `difference` | `src/peptide.rs` |
| `transcript_checks_coding_bounds_and_gene_namespace` | `tests/transcript_model.rs` |

Splitting the two HGVS functions instead would touch the hot path, so the exceptions stay until a measured ticket splits them.

### Schema ownership

BioMCP moves the schema IDs it owns to `biomcp.*` before extraction, so BioData owns every `biodata.*` ID it inherits.

### Distribution

Options: a Git dependency pinned to a commit; a vendored copy in BioMCP's offline build; a crates.io release, which needs Ian's approval. Recommendation: BioMCP pins `biodata` by Git tag and exact commit. Its offline release build vendors the dependency with `cargo vendor`, so the pin resolves on clean hosted runners and offline. A crates.io release waits for Ian.

### Rules carried from the old repository

Recommendation: carry forward three rules that both crates already follow. Values are parsed without being interpreted. Parsers return typed refusals with stable codes and keep no rejected input. Fields stay private behind validating constructors, except plain records whose fields carry no invariant.

### Python distribution name

This waits for the SDK milestone, as the plan says. No proposal yet.

## Items
### Items in both crates

| BioMCP | Second consumer | Rule | Note | Merged public item |
|---|---|---|---|---|
| `Accession` in `src/variant/accession.rs` | `Accession` in `src/value.rs` | ONE | Hot path. BioMCP matches on public variants today; it moves to `refseq_parts`, `ensembl_parts`, `version` and the checked constructors. Parse error becomes `Refusal`; the code strings already match. | `Accession` in `src/value.rs` |
| `AccessionBase` in `src/variant/accession.rs` | `AccessionBase` in `src/value.rs` | ONE | Storage changes from text to a `Copy` accession; the text pattern is the same. | `AccessionBase` in `src/value.rs` |
| `RefSeqPrefix` in `src/variant/accession.rs` | `RefSeqPrefix` in `src/value.rs` | ONE | Never serialized alone in BioMCP; it reaches the wire only inside `Accession` text. | `RefSeqPrefix` in `src/value.rs` |
| `EnsemblFeature` in `src/variant/accession.rs` | `EnsemblFeature` in `src/value.rs` | ONE | As `RefSeqPrefix`. | `EnsemblFeature` in `src/value.rs` |
| `LrgPart` in `src/variant/accession.rs` | `LrgPart` in `src/value.rs` | ONE | Same declaration. | `LrgPart` in `src/value.rs` |
| `Base` in `src/variant/sequence.rs` | `Base` in `src/value.rs` | ONE | Hot path. Same `repr(u8)` layout. The merge adds only the schema impl. | `Base` in `src/value.rs` |
| `Sequence` in `src/variant/sequence.rs` | `Sequence` in `src/sequence.rs` | ONE | Same storage and text. | `Sequence` in `src/sequence.rs` |
| `Allele` in `src/variant/allele.rs` | `Allele` in `src/sequence.rs` | ONE | Same fields and checks. | `Allele` in `src/sequence.rs` |
| `SequenceLocation` in `src/variant/allele.rs` | `SequenceLocation` in `src/sequence.rs` | ONE-W | BioData's type keeps BioMCP's public fields and the check its serializer runs on `sequence`. Both write the same text. No schema additions. | `SequenceLocation` in `src/sequence.rs` |
| `GeneSymbol` in `src/id/gene.rs` | `GeneSymbol` in `src/value.rs` | ONE-W | Both accept the same alphabet and compare without case. BioData's type keeps BioMCP's 255-byte limit (`MAX_LEN`) and case-blind `Hash`, which narrows the second consumer's parse. No schema additions. | `GeneSymbol` in `src/gene_symbol.rs` |
| `Chromosome` in `src/coord/chromosome.rs` | `Chromosome` in `src/reference.rs` | ONE | Hot path. BioMCP copied this value; only the error type differs. | `Chromosome` in `src/reference.rs` |
| `Build` in `src/coord/genomic.rs` | `Build` in `src/reference.rs` | ONE | Same spellings `GRCh37` and `GRCh38`. | `Build` in `src/reference.rs` |
| `Strand` in `src/coord/genomic.rs` | `Strand` in `src/reference.rs` | ONE | Same `+` and `-` text; the second consumer adds `repr(i8)`. | `Strand` in `src/reference.rs` |
| `Contig` in `src/coord/genomic.rs` | `Contig` in `src/reference.rs` | ONE | The existing 255-byte bound also exposes the frozen `MAX_LEN` associated constant; only the error type differs. | `Contig` in `src/reference.rs` |
| `GenomicInterval` in `src/coord/genomic.rs` | `GenomicInterval` in `src/coordinate.rs` | ONE | Same fields; the second consumer derives `Copy`. | `GenomicInterval` in `src/coordinate.rs` |
| `Position1` in `src/coord.rs` | `Position1` in `src/coordinate.rs` | ONE | BioMCP stores `NonZeroU32`, the second consumer `u32` with a zero check. Wire and checks match; `Option<Position1>` grows from 4 to 8 bytes in BioMCP. | `Position1` in `src/coordinate.rs` |
| `Span0` in `src/coord.rs` | `Span0` in `src/coordinate.rs` | ONE | Same `start` and `end` object and order check. | `Span0` in `src/coordinate.rs` |
| `Bound` in `src/protein/coord.rs` | `Bound` in `src/uncertain.rs` | ONE | Same rule: at least one side, ordered. The second consumer splits the error into two cases. | `Bound` in `src/uncertain.rs` |
| `UncertainSpan0` in `src/protein/coord.rs` | `UncertainSpan0` in `src/uncertain.rs` | ONE | Same meaning and checks. Retain `from_inclusive`: refuse any supplied zero and reversed source limits before subtracting the start; use existing coordinate refusals. | `UncertainSpan0` in `src/uncertain.rs` |
| `Text` in `src/text.rs` | `Text` in `src/source_text.rs` | ONE-W | Keep BioMCP bounded control-safe parser, Hash and source escaping API with compact text storage. This narrows the second consumer parser. No schema addition. | `Text` in `src/source_text.rs` |
| `HgvsText` in `src/variant/notation.rs` | `HgvsText` in `src/source_text.rs` | ONE | Keep the frozen BioMCP body checks and protein-reference compatibility. The second parser narrows; HGVS parser layout and tags stay unchanged. | `HgvsText` in `src/source_text.rs` |
| `PartialDate` in `src/date.rs` | `PartialDate` in `src/source_text.rs` | ONE | Both check the calendar and write the same text. The merged value stores BioMCP's parts and preserves its `Copy`, `Hash`, `Display`, `new(u16, Option<u8>, Option<u8>) -> Result<Self, Error>`, `year(self) -> u16`, `month(self) -> Option<u8>` and `day(self) -> Option<u8>`. The second consumer's switch has no callers of the former borrowed-text accessor; callers use `Display`. Parsing retains the second consumer's `SourceTextError`. | `PartialDate` in `src/source_text.rs` |
| `FiniteNumber` in `src/number.rs` | `FiniteNumber` in `src/source_shapes.rs` | ONE | Same `f64` storage and wire. | `FiniteNumber` in `src/source_shapes.rs` |
| `Error` in `src/error.rs` | `Error` in `src/source_shapes.rs` | NAME | Distinct meanings. BioMCP's code enum keeps `Error`; the second consumer's two-case concept and article error becomes `SourceShapeError`. | `Error` in `src/error.rs`<br>`SourceShapeError` in `src/source_shapes.rs` |
| `Attribution` in `src/variant/statement/mod.rs` | `Attribution` in `src/attribution.rs` | ONE-W | The second consumer adds `approved` and `published` dates. See the schema additions table. | `Attribution` in `src/variant/statement/mod.rs` |
| `Concept` in `src/variant/statement/mod.rs` | `Concept` in `src/source_shapes.rs` | ONE | Same fields. Ticket 0072 renames the merged type to `SourceConcept`. | `SourceConcept` in `src/variant/statement/mod.rs` |
| `Term` in `src/variant/statement/mod.rs` | `Term` in `src/source_shapes.rs` | ONE-W | Keep BioMCP label and codings list, omitted when empty. The second consumer maps its optional single coding to zero or one entries. No schema addition. | `Term` in `src/variant/statement/mod.rs` |
| `Curie` in `src/variant/statement/reference.rs` | `Curie` in `src/variant/statement/reference.rs` | ONE | PM ruling: adopt the frozen BioMCP grammar and schema. The second consumer refuses local parts containing `:` or beginning `/`. | `Curie` in `src/variant/statement/reference.rs` |
| `Direction` in `src/variant/statement/mod.rs` | `Direction` in `src/source_shapes.rs` | ONE | Same spellings. BioMCP marks it `non_exhaustive`; the merge keeps that. | `Direction` in `src/variant/statement/mod.rs` |
| `Predicate` in `src/variant/statement/mod.rs` | `Predicate` in `src/variant/statement/mod.rs` | ONE | Same declaration. | `Predicate` in `src/variant/statement/mod.rs` |
| `Proposition` in `src/variant/statement/mod.rs` | `Proposition` in `src/source_shapes.rs` | ONE-W | The second consumer adds four cases. See the schema additions table. | `Proposition` in `src/variant/statement/mod.rs` |
| `Statement` in `src/variant/statement/mod.rs` | `Statement` in `src/source_shapes.rs` | ONE-W | The second consumer adds four fields and gene and region subjects. See the schema additions table and settled subject ruling. | `Statement` in `src/variant/statement/mod.rs` |
| `VariantRef` in `src/variant/statement/reference.rs` | `VariantRef` in `src/variant_reference.rs` | ONE-W | The second consumer adds a `categorical` case. Its `protein.gene` stays `SourceGeneRef`, which holds every value of the second consumer's `GeneRef`. See the schema additions table. | `VariantRef` in `src/variant/statement/reference.rs` |
| `PredictorScore` in `src/variant/predictor.rs` | `PredictorScore` in `src/source_shapes.rs` | ONE-W | The second consumer adds `gene` and `transcript`. See the schema additions table. | `PredictorScore` in `src/variant/predictor.rs` |
| `Coding` in `src/variant/statement/coding.rs` | `Coding` in `src/coding/mod.rs` | ONE-W | Known conflict. Both write `{system, code}` with the same spellings for BioMCP's systems. BioData's type takes the union of systems; see the schema additions table. Ticket 0072 renames the merged type to `FrameworkCode`. | `FrameworkCode` in `src/variant/statement/coding.rs` |
| `AcmgAmp2015Code` in `src/variant/statement/coding.rs` | `AcmgAmp2015Code` in `src/coding/vocab.rs` | ONE | Same code spellings. | `AcmgAmp2015Code` in `src/coding/vocab.rs` |
| `AmpAscoCap2017LevelCode` in `src/variant/statement/coding.rs` | `AmpAscoCap2017LevelCode` in `src/coding/vocab.rs` | ONE | Same code spellings. | `AmpAscoCap2017LevelCode` in `src/coding/vocab.rs` |
| `AmpAscoCap2017TierCode` in `src/variant/statement/coding.rs` | `AmpAscoCap2017TierCode` in `src/coding/vocab.rs` | ONE | Same code spellings. | `AmpAscoCap2017TierCode` in `src/coding/vocab.rs` |
| `CivicEvidenceLevelCode` in `src/variant/statement/coding.rs` | `CivicEvidenceLevelCode` in `src/coding/vocab.rs` | ONE | Same code spellings. | `CivicEvidenceLevelCode` in `src/coding/vocab.rs` |
| `ClingenCgcVicc2022Code` in `src/variant/statement/coding.rs` | `ClingenCgcVicc2022Code` in `src/coding/vocab.rs` | ONE | Same code spellings. | `ClingenCgcVicc2022Code` in `src/coding/vocab.rs` |
| `ClingenLowPenetrance2024Code` in `src/variant/statement/coding.rs` | `ClingenLowPenetrance2024Code` in `src/coding/vocab.rs` | ONE | Same code spellings. | `ClingenLowPenetrance2024Code` in `src/coding/vocab.rs` |
| `OncokbLevelCode` in `src/variant/statement/coding.rs` | `OncokbLevelCode` in `src/coding/vocab.rs` | ONE | Same code spellings. | `OncokbLevelCode` in `src/coding/vocab.rs` |
| `OncokbOncogenicityCode` in `src/variant/statement/coding.rs` | `OncokbOncogenicityCode` in `src/coding/vocab.rs` | ONE | Same code spellings. | `OncokbOncogenicityCode` in `src/coding/vocab.rs` |
| `PopulationFrequency` in `src/variant/population.rs` | `PopulationFrequency` in `src/population_frequency.rs` | ONE-W | Known conflict. Both have the same fields and refusals with the same codes. BioData's type keeps BioMCP's private fields and `Fraction` fractions; the second consumer's public fields and `f64` fractions adapt. No schema additions. | `PopulationFrequency` in `src/variant/population.rs` |
| `PopulationDataType` in `src/variant/population.rs` | `PopulationDataType` in `src/population_frequency.rs` | ONE | Same spellings. | `PopulationDataType` in `src/variant/population.rs` |
| `PopulationSex` in `src/variant/population.rs` | `PopulationSex` in `src/population_frequency.rs` | ONE | Same spellings. | `PopulationSex` in `src/variant/population.rs` |
| `GenotypeFilter` in `src/variant/population.rs` | `GenotypeFilter` in `src/population_frequency.rs` | ONE | Same single value `raw`. | `GenotypeFilter` in `src/variant/population.rs` |
| `Variant` in `src/variant/model.rs` | `Variant` in `src/variant/model.rs` | ONE-W | Both write published-text IDs. Preserve BioMCP genes as SourceGeneRef with source labels and optional versioned Ensembl IDs. The second consumer adapts its narrower gene references. No schema addition. | `Variant` in `src/variant/model.rs` |
| `Representation` in `src/variant/model.rs` | `Representation` in `src/variant/model.rs` | ONE | Same fields; ticket 0062 makes `build` and `assembly` private behind `new`, which refuses a build that disagrees with a known stated assembly. | `Representation` in `src/variant/model.rs` |
| `Expression` in `src/variant/notation.rs` | `Expression` in `src/variant/notation.rs` | ONE | Same fields. Adopt frozen BioMCP body validation also for chromosome expressions. | `Expression` in `src/variant/notation.rs` |
| `ExpressionSyntax` in `src/variant/notation.rs` | `ExpressionSyntax` in `src/variant/notation.rs` | ONE | Same spellings; ticket 0062 removes `iscn`, whose text stays unchecked notation. | `ExpressionSyntax` in `src/variant/notation.rs` |
| `RsId` in `src/variant/id.rs` | `RsId` in `src/identifier.rs` | ONE | Same grammar and text. Errors move to `IdError`, which gains `code()`. | `RsId` in `src/identifier.rs` |
| `PaId` in `src/variant/id.rs` | `PaId` in `src/identifier.rs` | ONE | Same grammar and text. Errors move to `IdError`, which gains `code()`. | `PaId` in `src/identifier.rs` |
| `ClinVarVariationId` in `src/variant/id.rs` | `ClinVarVariationId` in `src/identifier.rs` | ONE | Same grammar and text. BioMCP stores `NonZeroU64` and the second consumer `NonZeroU32`, so BioMCP's `new` and `get` change to `u32`. A property test against a current ClinVar release checks that range. Errors move to `IdError`, which gains `code()`. | `ClinVarVariationId` in `src/identifier.rs` |
| `ClinVarAlleleId` in `src/variant/id.rs` | `ClinVarAlleleId` in `src/identifier.rs` | ONE | Same grammar and text. BioMCP stores `NonZeroU64` and the second consumer `NonZeroU32`, so BioMCP's `new` and `get` change to `u32`. A property test against a current ClinVar release checks that range. Errors move to `IdError`, which gains `code()`. | `ClinVarAlleleId` in `src/identifier.rs` |
| `CaId` in `src/variant/id.rs` | `CaId` in `src/identifier.rs` | ONE | Both write at least six digits. | `CaId` in `src/identifier.rs` |
| `VcvId` in `src/variant/id.rs` | `VcvId` in `src/identifier.rs` | ONE | The second consumer stores number and optional version and writes the same text for nine-digit numbers. BioData's type refuses ten-digit numbers, as BioMCP does, which narrows the second consumer's parse. | `VcvId` in `src/identifier.rs` |
| `RcvId` in `src/variant/id.rs` | `RcvId` in `src/identifier.rs` | ONE | The second consumer stores number and optional version and writes the same text for nine-digit numbers. BioData's type refuses ten-digit numbers, as BioMCP does, which narrows the second consumer's parse. | `RcvId` in `src/identifier.rs` |
| `ScvId` in `src/variant/id.rs` | `ScvId` in `src/identifier.rs` | ONE | The second consumer stores number and optional version and writes the same text for nine-digit numbers. BioData's type refuses ten-digit numbers, as BioMCP does, which narrows the second consumer's parse. | `ScvId` in `src/identifier.rs` |
| `CosmicId` in `src/variant/id.rs` | `CosmicId` in `src/identifier.rs` | ONE | BioMCP keeps the text; the second consumer stores kind and number. The second consumer's `CosmicKind` becomes public to BioMCP. | `CosmicId` in `src/identifier.rs` |
| `VrsId` in `src/variant/id.rs` | `VrsId` in `src/identifier.rs` | ONE | Same storage. | `VrsId` in `src/identifier.rs` |
| `VariantId` in `src/variant/id.rs` | `VariantId` in `src/identifier.rs` | ONE | Same variants and text; the second consumer adds `Ord`. | `VariantId` in `src/identifier.rs` |
| `HgncId` in `src/id/mod.rs` | `HgncId` in `src/identifier.rs` | ONE | Same `HGNC:` text. | `HgncId` in `src/identifier.rs` |
| `NcbiGeneId` in `src/id/gene.rs` | `NcbiGeneId` in `src/identifier.rs` | ONE | Same text. | `NcbiGeneId` in `src/identifier.rs` |
| `OmimId` in `src/id/gene.rs` | `OmimId` in `src/identifier.rs` | ONE | BioData takes the second consumer's type. BioMCP's schema pattern stays as it is. | `OmimId` in `src/identifier.rs` |
| `Pmid` in `src/id/article.rs` | `Pmid` in `src/id/article.rs` | ONE | Same meaning; only the error type differs. | `Pmid` in `src/id/article.rs` |
| `GeneRef` in `src/gene/reference.rs` | `GeneRef` in `src/transcript.rs` | NAME | Known conflict. Two types stay. BioMCP's becomes `SourceGeneRef` and keeps schema name `GeneRef`; its label is any `Text` and its Ensembl gene ID keeps an optional version. The second consumer's keeps `GeneRef`, its `GeneSymbol` label and its unversioned Ensembl ID. | `GeneRef` in `src/transcript.rs`<br>`SourceGeneRef` in `src/gene/reference.rs` |
| `Mane` in `src/gene/annotations.rs` | `Mane` in `src/transcript.rs` | ONE | Same three parts. BioMCP has a public `status` field and serde. The merge makes `status` public and adds BioMCP's serde and schema impls behind their features. | `Mane` in `src/transcript.rs` |
| `ManeStatus` in `src/gene/annotations.rs` | `ManeStatus` in `src/transcript.rs` | ONE | Same values. | `ManeStatus` in `src/transcript.rs` |
| `UniProtFeature` in `src/protein/identity.rs` | `UniProtFeature` in `src/uniprot_feature.rs` | ONE | Same fields; lists change from `Box<[T]>` to `Vec<T>` in BioMCP code. | `UniProtFeature` in `src/uniprot_feature.rs` |
| `UniProtIsoform` in `src/protein/id.rs` | `UniProtIsoform` in `src/uniprot_feature.rs` | ONE | Same grammar and source-preserving `Display`. The merged constructor retains the second consumer's `new(impl Into<Box<str>>) -> Option<Self>` and borrowed `as_str`; BioMCP's frozen constructor returned `Result<Self, Error>`. | `UniProtIsoform` in `src/uniprot_feature.rs` |
| `AminoAcids` in `src/protein/id.rs` | `AminoAcids` in `src/uniprot_feature.rs` | ONE | Same grammar. | `AminoAcids` in `src/uniprot_feature.rs` |

| none | `NumberError` in `src/source_shapes.rs` | MOVE | BioMCP now returns its merged `Error::NumberNonFinite`; the second consumer keeps its typed refusal. | `NumberError` in `src/source_shapes.rs` |

### Items only in BioMCP's crate

| BioMCP | Second consumer | Rule | Note | Merged public item |
|---|---|---|---|---|
| `FaersDrug` in `src/adverse_event/faers.rs` | none | MOVE |  | `FaersDrug` in `src/adverse_event/faers.rs` |
| `FaersIdentifiers` in `src/adverse_event/faers.rs` | none | MOVE |  | `FaersIdentifiers` in `src/adverse_event/faers.rs` |
| `FaersPatient` in `src/adverse_event/faers.rs` | none | MOVE |  | `FaersPatient` in `src/adverse_event/faers.rs` |
| `FaersReaction` in `src/adverse_event/faers.rs` | none | MOVE |  | `FaersReaction` in `src/adverse_event/faers.rs` |
| `FaersReport` in `src/adverse_event/faers.rs` | none | MOVE |  | `FaersReport` in `src/adverse_event/faers.rs` |
| `FaersReporter` in `src/adverse_event/faers.rs` | none | MOVE |  | `FaersReporter` in `src/adverse_event/faers.rs` |
| `FaersSeriousness` in `src/adverse_event/faers.rs` | none | MOVE |  | `FaersSeriousness` in `src/adverse_event/faers.rs` |
| `MaudeDevice` in `src/adverse_event/maude.rs` | none | MOVE |  | `MaudeDevice` in `src/adverse_event/maude.rs` |
| `MaudeNarrative` in `src/adverse_event/maude.rs` | none | MOVE |  | `MaudeNarrative` in `src/adverse_event/maude.rs` |
| `MaudeReport` in `src/adverse_event/maude.rs` | none | MOVE |  | `MaudeReport` in `src/adverse_event/maude.rs` |
| `ReportId` in `src/adverse_event/mod.rs` | none | MOVE |  | `ReportId` in `src/adverse_event/mod.rs` |
| `AuthorId` in `src/author/id.rs` | none | MOVE |  | `AuthorId` in `src/author/id.rs` |
| `OrcidClientId` in `src/author/id.rs` | none | MOVE |  | `OrcidClientId` in `src/author/id.rs` |
| `OrcidId` in `src/author/id.rs` | none | MOVE |  | `OrcidId` in `src/author/id.rs` |
| `SemanticScholarAuthorId` in `src/author/id.rs` | none | MOVE |  | `SemanticScholarAuthorId` in `src/author/id.rs` |
| `OrcidAssertionSource` in `src/author/orcid.rs` | none | MOVE |  | `OrcidAssertionSource` in `src/author/orcid.rs` |
| `OrcidExternalId` in `src/author/orcid.rs` | none | MOVE |  | `OrcidExternalId` in `src/author/orcid.rs` |
| `OrcidPublicVisibility` in `src/author/orcid.rs` | none | MOVE |  | `OrcidPublicVisibility` in `src/author/orcid.rs` |
| `OrcidWorkAssertion` in `src/author/orcid.rs` | none | MOVE |  | `OrcidWorkAssertion` in `src/author/orcid.rs` |
| `OrcidWorkGroup` in `src/author/orcid.rs` | none | MOVE |  | `OrcidWorkGroup` in `src/author/orcid.rs` |
| `AuthorByline` in `src/author/records.rs` | none | MOVE |  | `AuthorByline` in `src/author/records.rs` |
| `AuthorCard` in `src/author/records.rs` | none | MOVE |  | `AuthorCard` in `src/author/records.rs` |
| `AuthorCountScope` in `src/author/records.rs` | none | MOVE |  | `AuthorCountScope` in `src/author/records.rs` |
| `AuthorCounts` in `src/author/records.rs` | none | MOVE |  | `AuthorCounts` in `src/author/records.rs` |
| `AuthorHeader` in `src/author/records.rs` | none | MOVE |  | `AuthorHeader` in `src/author/records.rs` |
| `AuthorPaperAccess` in `src/author/records.rs` | none | MOVE |  | `AuthorPaperAccess` in `src/author/records.rs` |
| `AuthorPaperDetail` in `src/author/records.rs` | none | MOVE |  | `AuthorPaperDetail` in `src/author/records.rs` |
| `AuthorPaperExternalId` in `src/author/records.rs` | none | MOVE |  | `AuthorPaperExternalId` in `src/author/records.rs` |
| `AuthorPaperHeader` in `src/author/records.rs` | none | MOVE |  | `AuthorPaperHeader` in `src/author/records.rs` |
| `CellLineSourceId` in `src/cell_line/id.rs` | none | MOVE |  | `CellLineSourceId` in `src/cell_line/id.rs` |
| `CellosaurusAccession` in `src/cell_line/id.rs` | none | MOVE |  | `CellosaurusAccession` in `src/cell_line/id.rs` |
| `ChemblCellId` in `src/cell_line/id.rs` | none | MOVE |  | `ChemblCellId` in `src/cell_line/id.rs` |
| `CellLineEntryDates` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineEntryDates` in `src/cell_line/records.rs` |
| `CellLineGene` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineGene` in `src/cell_line/records.rs` |
| `CellLineIdentity` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineIdentity` in `src/cell_line/records.rs` |
| `CellLineName` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineName` in `src/cell_line/records.rs` |
| `CellLineProvenance` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineProvenance` in `src/cell_line/records.rs` |
| `CellLineReference` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineReference` in `src/cell_line/records.rs` |
| `CellLineVariation` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineVariation` in `src/cell_line/records.rs` |
| `CellLineWarning` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineWarning` in `src/cell_line/records.rs` |
| `CellLineXref` in `src/cell_line/records.rs` | none | MOVE |  | `CellLineXref` in `src/cell_line/records.rs` |
| `CellLineSex` in `src/cell_line/sex.rs` | none | MOVE |  | `CellLineSex` in `src/cell_line/sex.rs` |
| `GtrConditionRelation` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrConditionRelation` in `src/diagnostic/gtr.rs` |
| `GtrGeneRelation` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrGeneRelation` in `src/diagnostic/gtr.rs` |
| `GtrMethod` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrMethod` in `src/diagnostic/gtr.rs` |
| `GtrMethodList` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrMethodList` in `src/diagnostic/gtr.rs` |
| `GtrTestRelation` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrTestRelation` in `src/diagnostic/gtr.rs` |
| `GtrTestType` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrTestType` in `src/diagnostic/gtr.rs` |
| `GtrTestVersion` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrTestVersion` in `src/diagnostic/gtr.rs` |
| `DiagnosticDeviceId` in `src/diagnostic/id.rs` | none | MOVE |  | `DiagnosticDeviceId` in `src/diagnostic/id.rs` |
| `FdaDrugApplication` in `src/diagnostic/id.rs` | none | MOVE |  | `FdaDrugApplication` in `src/diagnostic/id.rs` |
| `GtrTestId` in `src/diagnostic/id.rs` | none | MOVE |  | `GtrTestId` in `src/diagnostic/id.rs` |
| `PmaNumber` in `src/diagnostic/id.rs` | none | MOVE |  | `PmaNumber` in `src/diagnostic/id.rs` |
| `PmaSupplement` in `src/diagnostic/id.rs` | none | MOVE |  | `PmaSupplement` in `src/diagnostic/id.rs` |
| `PmaSupplementCell` in `src/diagnostic/id.rs` | none | MOVE |  | `PmaSupplementCell` in `src/diagnostic/id.rs` |
| `WhoProductId` in `src/diagnostic/id.rs` | none | MOVE |  | `WhoProductId` in `src/diagnostic/id.rs` |
| `DeviceRecallNumber` in `src/diagnostic/id.rs` | none | MOVE | | `DeviceRecallNumber` in `src/diagnostic/id.rs` |
| `DiagnosticRecord` in `src/diagnostic/mod.rs` | none | MOVE |  | `DiagnosticRecord` in `src/diagnostic/mod.rs` |
| `CompanionDiagnosticRelation` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `CompanionDiagnosticRelation` in `src/diagnostic/regulatory.rs` |
| `CompanionGroupCells` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `CompanionGroupCells` in `src/diagnostic/regulatory.rs` |
| `CompanionIndividualCells` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `CompanionIndividualCells` in `src/diagnostic/regulatory.rs` |
| `DeviceSubmission` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `DeviceSubmission` in `src/diagnostic/regulatory.rs` |
| `DiagnosticCell` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `DiagnosticCell` in `src/diagnostic/regulatory.rs` |
| `DiagnosticCellLink` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `DiagnosticCellLink` in `src/diagnostic/regulatory.rs` |
| `DiagnosticDrugApplication` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `DiagnosticDrugApplication` in `src/diagnostic/regulatory.rs` |
| `PmaIdentity` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `PmaIdentity` in `src/diagnostic/regulatory.rs` |
| `WhoIvdProduct` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `WhoIvdProduct` in `src/diagnostic/regulatory.rs` |
| `WhoIvdRow` in `src/diagnostic/regulatory.rs` | none | MOVE |  | `WhoIvdRow` in `src/diagnostic/regulatory.rs` |
| `DiseaseAssociation` in `src/disease.rs` | none | MOVE |  | `DiseaseAssociation` in `src/disease.rs` |
| `DiseaseAssociationQualifier` in `src/disease.rs` | none | MOVE |  | `DiseaseAssociationQualifier` in `src/disease.rs` |
| `DiseaseAssociationReference` in `src/disease.rs` | none | MOVE |  | `DiseaseAssociationReference` in `src/disease.rs` |
| `DiseaseEndpoint` in `src/disease.rs` | none | MOVE |  | `DiseaseEndpoint` in `src/disease.rs` |
| `DiseaseRelation` in `src/disease.rs` | none | MOVE |  | `DiseaseRelation` in `src/disease.rs` |
| `DiseaseStatistic` in `src/disease.rs` | none | MOVE |  | `DiseaseStatistic` in `src/disease.rs` |
| `DiseaseSynonym` in `src/disease.rs` | none | MOVE |  | `DiseaseSynonym` in `src/disease.rs` |
| `StatisticEstimate` in `src/disease.rs` | none | MOVE |  | `StatisticEstimate` in `src/disease.rs` |
| `StatisticSelector` in `src/disease.rs` | none | MOVE |  | `StatisticSelector` in `src/disease.rs` |
| `DrugIndicationClaim` in `src/drug/claims.rs` | none | MOVE |  | `DrugIndicationClaim` in `src/drug/claims.rs` |
| `DrugLabelReference` in `src/drug/claims.rs` | none | MOVE |  | `DrugLabelReference` in `src/drug/claims.rs` |
| `DrugLabelSection` in `src/drug/claims.rs` | none | MOVE |  | `DrugLabelSection` in `src/drug/claims.rs` |
| `DrugId` in `src/drug/id.rs` | none | MOVE |  | `DrugId` in `src/drug/id.rs` |
| `DrugIdentity` in `src/drug/identity.rs` | none | MOVE |  | `DrugIdentity` in `src/drug/identity.rs` |
| `DrugIdentityLevel` in `src/drug/identity.rs` | none | MOVE |  | `DrugIdentityLevel` in `src/drug/identity.rs` |
| `DrugIdentityRelation` in `src/drug/identity.rs` | none | MOVE |  | `DrugIdentityRelation` in `src/drug/identity.rs` |
| `DrugProduct` in `src/drug/identity.rs` | none | MOVE |  | `DrugProduct` in `src/drug/identity.rs` |
| `DrugInteractionClaim` in `src/drug/interaction.rs` | none | MOVE |  | `DrugInteractionClaim` in `src/drug/interaction.rs` |
| `DrugDiseaseReference` in `src/drug/native.rs` | none | MOVE |  | `DrugDiseaseReference` in `src/drug/native.rs` |
| `DrugNativeReference` in `src/drug/native.rs` | none | MOVE |  | `DrugNativeReference` in `src/drug/native.rs` |
| `DrugNativeTarget` in `src/drug/native.rs` | none | MOVE |  | `DrugNativeTarget` in `src/drug/native.rs` |
| `DrugStage` in `src/drug/native.rs` | none | MOVE |  | `DrugStage` in `src/drug/native.rs` |
| `AuthorizationDate` in `src/drug/regulatory.rs` | none | MOVE |  | `AuthorizationDate` in `src/drug/regulatory.rs` |
| `AuthorizationEvent` in `src/drug/regulatory.rs` | none | MOVE |  | `AuthorizationEvent` in `src/drug/regulatory.rs` |
| `DrugTargetRelation` in `src/drug/target.rs` | none | MOVE |  | `DrugTargetRelation` in `src/drug/target.rs` |
| `Summary` in `src/gene/annotations.rs` | none | MOVE |  | `Summary` in `src/gene/annotations.rs` |
| `GeneLocation` in `src/gene/location.rs` | none | MOVE | | `GeneLocation` in `src/gene/location.rs` |
| `GeneLocationKind` in `src/gene/location.rs` | none | MOVE | | `GeneLocationKind` in `src/gene/location.rs` |
| `Gene` in `src/gene/model.rs` | none | MOVE |  | `Gene` in `src/gene/model.rs` |
| `GeneStatus` in `src/gene/values.rs` | none | MOVE |  | `GeneStatus` in `src/gene/values.rs` |
| `HgncStatus` in `src/gene/values.rs` | none | MOVE |  | `HgncStatus` in `src/gene/values.rs` |
| `LocusGroup` in `src/gene/values.rs` | none | MOVE |  | `LocusGroup` in `src/gene/values.rs` |
| `LocusType` in `src/gene/values.rs` | none | MOVE |  | `LocusType` in `src/gene/values.rs` |
| `MatchKind` in `src/gene/values.rs` | none | MOVE |  | `MatchKind` in `src/gene/values.rs` |
| `SummarySource` in `src/gene/values.rs` | none | MOVE |  | `SummarySource` in `src/gene/values.rs` |
| `GwasAssociationId` in `src/gwas.rs` | none | MOVE |  | `GwasAssociationId` in `src/gwas.rs` |
| `GwasStudyId` in `src/gwas.rs` | none | MOVE |  | `GwasStudyId` in `src/gwas.rs` |
| `GwasTraitId` in `src/gwas.rs` | none | MOVE |  | `GwasTraitId` in `src/gwas.rs` |
| `ScientificPValue` in `src/gwas/probability.rs` | none | MOVE |  | `ScientificPValue` in `src/gwas/probability.rs` |
| `Doi` in `src/id/article.rs` | none | MOVE |  | `Doi` in `src/id/article.rs` |
| `EuropePmcId` in `src/id/article.rs` | none | MOVE |  | `EuropePmcId` in `src/id/article.rs` |
| `Pmcid` in `src/id/article.rs` | none | MOVE |  | `Pmcid` in `src/id/article.rs` |
| `SemanticScholarId` in `src/id/article.rs` | none | MOVE |  | `SemanticScholarId` in `src/id/article.rs` |
| `Cytoband` in `src/id/gene.rs` | none | MOVE | Distinct from ISCN `Band`: one band identifier, not a karyotype part. | `Cytoband` in `src/id/gene.rs` |
| `UniProtAcc` in `src/id/gene.rs` | none | MOVE |  | `UniProtAcc` in `src/id/gene.rs` |
| `EnsemblGeneId` in `src/id/transcript.rs` | none | MOVE | Stays, as the Ensembl gene ID of `SourceGeneRef`. | `EnsemblGeneId` in `src/id/transcript.rs` |
| `absent_or_empty` in `src/lib.rs` | none | MOVE |  | `absent_or_empty` in `src/lib.rs` |
| `License` in `src/license.rs` | none | MOVE |  | `License` in `src/license.rs` |
| `canonical_enum` in `src/macros.rs` | none | MOVE | Exported macro that BioMCP's other crates call. | `canonical_enum` in `src/macros.rs` |
| `native_enum` in `src/macros.rs` | none | MOVE | Exported macro that BioMCP's other crates call. | `native_enum` in `src/macros.rs` |
| `text_value` in `src/macros.rs` | none | MOVE | Exported macro that BioMCP's other crates call. | `text_value` in `src/macros.rs` |
| `wire_enum` in `src/macros.rs` | none | MOVE | Exported macro that BioMCP's other crates call. | `wire_enum` in `src/macros.rs` |
| `Markdown` in `src/markdown.rs` | none | MOVE |  | `Markdown` in `src/markdown.rs` |
| `MondoId` in `src/ontology_id.rs` | none | MOVE |  | `MondoId` in `src/ontology_id.rs` |
| `NcitId` in `src/ontology_id.rs` | none | MOVE |  | `NcitId` in `src/ontology_id.rs` |
| `PathwayId` in `src/pathway/ids.rs` | none | MOVE |  | `PathwayId` in `src/pathway/ids.rs` |
| `PathwayRef` in `src/pathway/ids.rs` | none | MOVE |  | `PathwayRef` in `src/pathway/ids.rs` |
| `ReactomeId` in `src/pathway/ids.rs` | none | MOVE |  | `ReactomeId` in `src/pathway/ids.rs` |
| `WikiPathwaysId` in `src/pathway/ids.rs` | none | MOVE |  | `WikiPathwaysId` in `src/pathway/ids.rs` |
| `Pathway` in `src/pathway/mod.rs` | none | MOVE |  | `Pathway` in `src/pathway/mod.rs` |
| `PathwayEventRef` in `src/pathway/mod.rs` | none | MOVE |  | `PathwayEventRef` in `src/pathway/mod.rs` |
| `PathwayLiteratureRef` in `src/pathway/mod.rs` | none | MOVE |  | `PathwayLiteratureRef` in `src/pathway/mod.rs` |
| `PathwayMember` in `src/pathway/mod.rs` | none | MOVE |  | `PathwayMember` in `src/pathway/mod.rs` |
| `PathwayParticipant` in `src/pathway/mod.rs` | none | MOVE |  | `PathwayParticipant` in `src/pathway/mod.rs` |
| `PathwaySourceRef` in `src/pathway/mod.rs` | none | MOVE |  | `PathwaySourceRef` in `src/pathway/mod.rs` |
| `PathwaySpecies` in `src/pathway/mod.rs` | none | MOVE |  | `PathwaySpecies` in `src/pathway/mod.rs` |
| `PathwaySummation` in `src/pathway/mod.rs` | none | MOVE |  | `PathwaySummation` in `src/pathway/mod.rs` |
| `ClinPgxAccession` in `src/pgx/accession.rs` | none | MOVE |  | `ClinPgxAccession` in `src/pgx/accession.rs` |
| `PgxDiplotypeExpression` in `src/pgx/accession.rs` | none | MOVE |  | `PgxDiplotypeExpression` in `src/pgx/accession.rs` |
| `PgxGeneKey` in `src/pgx/accession.rs` | none | MOVE |  | `PgxGeneKey` in `src/pgx/accession.rs` |
| `PgxAnnotationHeader` in `src/pgx/annotation.rs` | none | MOVE |  | `PgxAnnotationHeader` in `src/pgx/annotation.rs` |
| `PgxAnnotationReference` in `src/pgx/annotation.rs` | none | MOVE |  | `PgxAnnotationReference` in `src/pgx/annotation.rs` |
| `PgxCrossReference` in `src/pgx/annotation.rs` | none | MOVE |  | `PgxCrossReference` in `src/pgx/annotation.rs` |
| `PgxDiplotypeReference` in `src/pgx/annotation.rs` | none | MOVE |  | `PgxDiplotypeReference` in `src/pgx/annotation.rs` |
| `PgxEvidenceTerm` in `src/pgx/annotation.rs` | none | MOVE |  | `PgxEvidenceTerm` in `src/pgx/annotation.rs` |
| `PgxLocation` in `src/pgx/annotation.rs` | none | MOVE |  | `PgxLocation` in `src/pgx/annotation.rs` |
| `PgxObjectReference` in `src/pgx/annotation.rs` | none | MOVE |  | `PgxObjectReference` in `src/pgx/annotation.rs` |
| `PgxUnobserved` in `src/pgx/annotation.rs` | none | MOVE |  | `PgxUnobserved` in `src/pgx/annotation.rs` |
| `PgxDiplotypeResult` in `src/pgx/cpic.rs` | none | MOVE |  | `PgxDiplotypeResult` in `src/pgx/cpic.rs` |
| `PgxDrugRecommendation` in `src/pgx/cpic.rs` | none | MOVE |  | `PgxDrugRecommendation` in `src/pgx/cpic.rs` |
| `PgxGeneIdentity` in `src/pgx/cpic.rs` | none | MOVE |  | `PgxGeneIdentity` in `src/pgx/cpic.rs` |
| `PgxGuidelineGene` in `src/pgx/cpic.rs` | none | MOVE |  | `PgxGuidelineGene` in `src/pgx/cpic.rs` |
| `PgxGuidelineReference` in `src/pgx/cpic.rs` | none | MOVE |  | `PgxGuidelineReference` in `src/pgx/cpic.rs` |
| `PgxPair` in `src/pgx/cpic.rs` | none | MOVE |  | `PgxPair` in `src/pgx/cpic.rs` |
| `PgxRecommendation` in `src/pgx/cpic.rs` | none | MOVE |  | `PgxRecommendation` in `src/pgx/cpic.rs` |
| `PgxAllelePhenotype` in `src/pgx/detail.rs` | none | MOVE |  | `PgxAllelePhenotype` in `src/pgx/detail.rs` |
| `PgxAnnotationDetail` in `src/pgx/detail.rs` | none | MOVE |  | `PgxAnnotationDetail` in `src/pgx/detail.rs` |
| `PgxAnnotationHistory` in `src/pgx/detail.rs` | none | MOVE |  | `PgxAnnotationHistory` in `src/pgx/detail.rs` |
| `HpId` in `src/phenotype.rs` | none | MOVE |  | `HpId` in `src/phenotype.rs` |
| `PhenotypeAssociationCount` in `src/phenotype.rs` | none | MOVE |  | `PhenotypeAssociationCount` in `src/phenotype.rs` |
| `PhenotypeCard` in `src/phenotype.rs` | none | MOVE |  | `PhenotypeCard` in `src/phenotype.rs` |
| `PhenotypeHeader` in `src/phenotype.rs` | none | MOVE |  | `PhenotypeHeader` in `src/phenotype.rs` |
| `PhenotypeHierarchyLink` in `src/phenotype.rs` | none | MOVE |  | `PhenotypeHierarchyLink` in `src/phenotype.rs` |
| `PhenotypeHierarchyRelation` in `src/phenotype.rs` | none | MOVE |  | `PhenotypeHierarchyRelation` in `src/phenotype.rs` |
| `PhenotypeSynonym` in `src/phenotype.rs` | none | MOVE |  | `PhenotypeSynonym` in `src/phenotype.rs` |
| `PhenotypeSynonymClass` in `src/phenotype.rs` | none | MOVE |  | `PhenotypeSynonymClass` in `src/phenotype.rs` |
| `PhenotypeXref` in `src/phenotype.rs` | none | MOVE |  | `PhenotypeXref` in `src/phenotype.rs` |
| `ProteinComplexHeader` in `src/protein/complex.rs` | none | MOVE |  | `ProteinComplexHeader` in `src/protein/complex.rs` |
| `ProteinComplexMember` in `src/protein/complex.rs` | none | MOVE |  | `ProteinComplexMember` in `src/protein/complex.rs` |
| `ProteinDomainFragment` in `src/protein/domain.rs` | none | MOVE |  | `ProteinDomainFragment` in `src/protein/domain.rs` |
| `ProteinDomainLocation` in `src/protein/domain.rs` | none | MOVE |  | `ProteinDomainLocation` in `src/protein/domain.rs` |
| `ProteinDomainMatch` in `src/protein/domain.rs` | none | MOVE |  | `ProteinDomainMatch` in `src/protein/domain.rs` |
| `ProteinMemberSignature` in `src/protein/domain.rs` | none | MOVE |  | `ProteinMemberSignature` in `src/protein/domain.rs` |
| `ComplexPortalId` in `src/protein/id.rs` | none | MOVE |  | `ComplexPortalId` in `src/protein/id.rs` |
| `InterProId` in `src/protein/id.rs` | none | MOVE |  | `InterProId` in `src/protein/id.rs` |
| `Protein` in `src/protein/identity.rs` | none | MOVE |  | `Protein` in `src/protein/identity.rs` |
| `ProteinFeature` in `src/protein/identity.rs` | none | MOVE |  | `ProteinFeature` in `src/protein/identity.rs` |
| `ProteinHeader` in `src/protein/identity.rs` | none | MOVE |  | `ProteinHeader` in `src/protein/identity.rs` |
| `ProteinIsoform` in `src/protein/identity.rs` | none | MOVE |  | `ProteinIsoform` in `src/protein/identity.rs` |
| `ProteinCoordinateConvention` in `src/protein/mod.rs` | none | MOVE |  | `ProteinCoordinateConvention` in `src/protein/mod.rs` |
| `ProteinIsoformStatus` in `src/protein/mod.rs` | none | MOVE |  | `ProteinIsoformStatus` in `src/protein/mod.rs` |
| `ProteinSequenceAvailability` in `src/protein/mod.rs` | none | MOVE |  | `ProteinSequenceAvailability` in `src/protein/mod.rs` |
| `ProteinAudit` in `src/protein/sequence.rs` | none | MOVE |  | `ProteinAudit` in `src/protein/sequence.rs` |
| `ProteinFunction` in `src/protein/sequence.rs` | none | MOVE |  | `ProteinFunction` in `src/protein/sequence.rs` |
| `ProteinSequence` in `src/protein/sequence.rs` | none | MOVE |  | `ProteinSequence` in `src/protein/sequence.rs` |
| `ProteinStructureProperty` in `src/protein/sequence.rs` | none | MOVE |  | `ProteinStructureProperty` in `src/protein/sequence.rs` |
| `ProteinStructureRef` in `src/protein/sequence.rs` | none | MOVE |  | `ProteinStructureRef` in `src/protein/sequence.rs` |
| `SourceText` in `src/source_text.rs` | none | MOVE | Distinct from `Text`: keeps whitespace and empty values. | `SourceText` in `src/source_text_value.rs` |
| `CbioportalCancerTypeId` in `src/study/id.rs` | none | MOVE |  | `CbioportalCancerTypeId` in `src/study/id.rs` |
| `StudyBlobSha` in `src/study/id.rs` | none | MOVE |  | `StudyBlobSha` in `src/study/id.rs` |
| `StudyId` in `src/study/id.rs` | none | MOVE |  | `StudyId` in `src/study/id.rs` |
| `StudyImportTime` in `src/study/id.rs` | none | MOVE |  | `StudyImportTime` in `src/study/id.rs` |
| `StudyProfileId` in `src/study/id.rs` | none | MOVE |  | `StudyProfileId` in `src/study/id.rs` |
| `StudyResourceId` in `src/study/id.rs` | none | MOVE |  | `StudyResourceId` in `src/study/id.rs` |
| `StudySampleListId` in `src/study/id.rs` | none | MOVE |  | `StudySampleListId` in `src/study/id.rs` |
| `Study` in `src/study/mod.rs` | none | MOVE |  | `Study` in `src/study/mod.rs` |
| `StudyHeader` in `src/study/mod.rs` | none | MOVE |  | `StudyHeader` in `src/study/mod.rs` |
| `StudyResourceCount` in `src/study/mod.rs` | none | MOVE |  | `StudyResourceCount` in `src/study/mod.rs` |
| `StudyFile` in `src/study/sections.rs` | none | MOVE |  | `StudyFile` in `src/study/sections.rs` |
| `StudyFileKind` in `src/study/sections.rs` | none | MOVE |  | `StudyFileKind` in `src/study/sections.rs` |
| `StudyProfile` in `src/study/sections.rs` | none | MOVE |  | `StudyProfile` in `src/study/sections.rs` |
| `StudySampleList` in `src/study/sections.rs` | none | MOVE |  | `StudySampleList` in `src/study/sections.rs` |
| `NctId` in `src/trial.rs` | none | MOVE |  | `NctId` in `src/trial.rs` |
| `StudyType` in `src/trial.rs` | none | MOVE |  | `CtgovStudyType` in `src/trial.rs` |
| `TrialPhase` in `src/trial.rs` | none | MOVE |  | `CtgovTrialPhase` in `src/trial.rs` |
| `TrialSex` in `src/trial.rs` | none | MOVE |  | `TrialSex` in `src/trial.rs` |
| `TrialStatus` in `src/trial.rs` | none | MOVE |  | `CtgovTrialStatus` in `src/trial.rs` |
| `TrialAgeBound` in `src/trial_detail.rs` | none | MOVE |  | `TrialAgeBound` in `src/trial_detail.rs` |
| `TrialArm` in `src/trial_detail.rs` | none | MOVE |  | `TrialArm` in `src/trial_detail.rs` |
| `TrialArmKind` in `src/trial_detail.rs` | none | MOVE |  | `TrialArmKind` in `src/trial_detail.rs` |
| `TrialCard` in `src/trial_detail.rs` | none | MOVE | Namespaced trial protocol with native registry values. | `TrialProtocol` in `src/trial_detail.rs` |
| `TrialDate` in `src/trial_detail.rs` | none | MOVE |  | `TrialDate` in `src/trial_detail.rs` |
| `TrialDateKind` in `src/trial_detail.rs` | none | MOVE |  | `TrialDateKind` in `src/trial_detail.rs` |
| `TrialEligibility` in `src/trial_detail.rs` | none | MOVE |  | `TrialEligibility` in `src/trial_detail.rs` |
| `TrialIntervention` in `src/trial_detail.rs` | none | MOVE |  | `TrialIntervention` in `src/trial_detail.rs` |
| `TrialInterventionKind` in `src/trial_detail.rs` | none | MOVE |  | `TrialInterventionKind` in `src/trial_detail.rs` |
| `TrialOutcome` in `src/trial_detail.rs` | none | MOVE |  | `TrialOutcome` in `src/trial_detail.rs` |
| `TrialOutcomeKind` in `src/trial_detail.rs` | none | MOVE |  | `TrialOutcomeKind` in `src/trial_detail.rs` |
| `TrialDocument` in `src/trial_publications.rs` | none | MOVE |  | `TrialDocument` in `src/trial_publications.rs` |
| `TrialReference` in `src/trial_publications.rs` | none | MOVE |  | `TrialReference` in `src/trial_publications.rs` |
| `TrialContact` in `src/trial_sites.rs` | none | MOVE |  | `TrialContact` in `src/trial_sites.rs` |
| `TrialContactRole` in `src/trial_sites.rs` | none | MOVE |  | `TrialContactRole` in `src/trial_sites.rs` |
| `TrialCoordinates` in `src/trial_sites.rs` | none | MOVE |  | `TrialCoordinates` in `src/trial_sites.rs` |
| `TrialLocation` in `src/trial_sites.rs` | none | MOVE |  | `TrialLocation` in `src/trial_sites.rs` |
| `TrialOfficial` in `src/trial_sites.rs` | none | MOVE |  | `TrialOfficial` in `src/trial_sites.rs` |
| `TrialOfficialRole` in `src/trial_sites.rs` | none | MOVE |  | `TrialOfficialRole` in `src/trial_sites.rs` |
| `TrialSiteStatus` in `src/trial_sites.rs` | none | MOVE |  | `TrialSiteStatus` in `src/trial_sites.rs` |
| `Fraction` in `src/number.rs` | none | MOVE | A finite number from zero to one. BioData's `PopulationFrequency` fractions use it. | `Fraction` in `src/number.rs` |

| `ClinvarAlleleOriginCode` in `src/variant/statement/clinvar.rs` | `AlleleOrigin` in `src/clinvar_value.rs` | ONE | Keep publisher-label FromStr, named from_code constructor, and schema name `ClinvarAlleleOriginCode`; BioMCP adapts construction. Existing case bytes remain identical. | `AlleleOrigin` in `src/clinvar_value.rs` |
| `ClinvarReviewStatusCode` in `src/variant/statement/clinvar.rs` | `ReviewStatus` in `src/clinvar_value.rs` | ONE | Keep publisher-label FromStr, named from_code constructor, and schema name `ClinvarReviewStatusCode`; BioMCP adapts construction. Existing case bytes remain identical. | `ReviewStatus` in `src/clinvar_value.rs` |
| `ClinvarHaplotype` in `src/variant/statement/haplotype.rs` | none | MOVE |  | `ClinvarHaplotype` in `src/variant/statement/haplotype.rs` |
| `ClinvarHaplotypeMember` in `src/variant/statement/haplotype.rs` | none | MOVE |  | `ClinvarHaplotypeMember` in `src/variant/statement/haplotype.rs` |
| `ProfileExpression` in `src/variant/statement/profile.rs` | none | MOVE |  | `ProfileExpression` in `src/variant/statement/profile.rs` |
| `ProfileNode` in `src/variant/statement/profile.rs` | none | MOVE |  | `ProfileNode` in `src/variant/statement/profile.rs` |
| `CodingChange` in `src/variant/coding_change.rs` | none | MOVE |  | `CodingChange` in `src/variant/coding_change.rs` |
| `DrugRecallNumber` in `src/diagnostic/id.rs` | none | MOVE |  | `DrugRecallNumber` in `src/diagnostic/id.rs` |
| `FaersAgeUnit` in `src/adverse_event/age.rs` | none | MOVE | Ticket 0033: the unit code and its published meaning, as seriousness flags are. | `FaersAgeUnit` in `src/adverse_event/codes.rs` |
| `GtrConditionReference` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrConditionReference` in `src/diagnostic/gtr.rs` |
| `GtrGeneReference` in `src/diagnostic/gtr.rs` | none | MOVE |  | `GtrGeneReference` in `src/diagnostic/gtr.rs` |
| `Identifier` in `src/identifier.rs` | none | MOVE | Ticket 0072 renames the merged type to `SourceIdentifier`. | `SourceIdentifier` in `src/source_identifier.rs` |
| `IdentifierNamespace` in `src/identifier.rs` | none | MOVE | Ticket 0072 renames the merged type to `SourceIdentifierNamespace`. | `SourceIdentifierNamespace` in `src/source_identifier.rs` |
| `TrialReferenceKind` in `src/trial_publications.rs` | none | MOVE |  | `TrialReferenceKind` in `src/trial_publications.rs` |
| `TrialUploadTime` in `src/trial_upload_time.rs` | none | MOVE |  | `TrialUploadTime` in `src/trial_upload_time.rs` |
| `WHITESPACE` in `src/schema_pattern.rs` | none | MOVE |  | `WHITESPACE` in `src/schema_pattern.rs` |
| `decimal` in `src/schema_pattern.rs` | none | MOVE |  | `decimal` in `src/schema_pattern.rs` |
| `padded_decimal` in `src/schema_pattern.rs` | none | MOVE |  | `padded_decimal` in `src/schema_pattern.rs` |
| `source_decimal` in `src/schema_pattern.rs` | none | MOVE |  | `source_decimal` in `src/schema_pattern.rs` |
| `schema_pattern` in `src/schema_pattern.rs` | none | MOVE |  | `schema_pattern` in `src/schema_pattern.rs` |
| `schema` in `src/schema.rs` | none | MOVE |  | `schema` in `src/schema.rs` |
| `published` in `src/schema.rs` | none | MOVE |  | `published` in `src/schema.rs` |
| `WithUnit` in `src/number.rs` | none | MOVE |  | `WithUnit` in `src/number.rs` |
| `checked_id` in `src/macros.rs` | none | MOVE |  | `checked_id` in `src/macros.rs` |

### Items only in the second consumer's crate

| BioMCP | Second consumer | Rule | Note | Merged public item |
|---|---|---|---|---|
| none | `CopyChange` in `src/alteration/cytogenetic.rs` | MOVE |  | `CopyChange` in `src/alteration/cytogenetic.rs` |
| none | `CountKind` in `src/alteration/cytogenetic.rs` | MOVE |  | `CountKind` in `src/alteration/cytogenetic.rs` |
| none | `Cytogenetic` in `src/alteration/cytogenetic.rs` | MOVE |  | `Cytogenetic` in `src/alteration/cytogenetic.rs` |
| none | `KaryotypeClass` in `src/alteration/cytogenetic.rs` | MOVE |  | `KaryotypeClass` in `src/alteration/cytogenetic.rs` |
| none | `Ploidy` in `src/alteration/cytogenetic.rs` | MOVE |  | `Ploidy` in `src/alteration/cytogenetic.rs` |
| none | `Somy` in `src/alteration/cytogenetic.rs` | MOVE |  | `Somy` in `src/alteration/cytogenetic.rs` |
| none | `Category` in `src/alteration/event.rs` | MOVE |  | `Category` in `src/alteration/event.rs` |
| none | `Effect` in `src/alteration/event.rs` | MOVE |  | `Effect` in `src/alteration/event.rs` |
| none | `GeneEvent` in `src/alteration/event.rs` | MOVE |  | `GeneEvent` in `src/alteration/event.rs` |
| none | `Scope` in `src/alteration/event.rs` | MOVE |  | `Scope` in `src/alteration/event.rs` |
| none | `Comparison` in `src/alteration/marker.rs` | MOVE |  | `Comparison` in `src/alteration/marker.rs` |
| none | `Decimal` in `src/alteration/marker.rs` | MOVE |  | `Decimal` in `src/alteration/marker.rs` |
| none | `ExpressionState` in `src/alteration/marker.rs` | MOVE |  | `ExpressionState` in `src/alteration/marker.rs` |
| none | `Finding` in `src/alteration/marker.rs` | MOVE |  | `Finding` in `src/alteration/marker.rs` |
| none | `Level` in `src/alteration/marker.rs` | MOVE |  | `Level` in `src/alteration/marker.rs` |
| none | `Mmr` in `src/alteration/marker.rs` | MOVE |  | `Mmr` in `src/alteration/marker.rs` |
| none | `Msi` in `src/alteration/marker.rs` | MOVE |  | `Msi` in `src/alteration/marker.rs` |
| none | `Score` in `src/alteration/marker.rs` | MOVE |  | `Score` in `src/alteration/marker.rs` |
| none | `ScoreBound` in `src/alteration/marker.rs` | MOVE |  | `ScoreBound` in `src/alteration/marker.rs` |
| none | `ScoringSystem` in `src/alteration/marker.rs` | MOVE |  | `ScoringSystem` in `src/alteration/marker.rs` |
| none | `Signature` in `src/alteration/marker.rs` | MOVE |  | `Signature` in `src/alteration/marker.rs` |
| none | `Alteration` in `src/alteration/mod.rs` | MOVE |  | `Alteration` in `src/alteration/mod.rs` |
| none | `AlterationCode` in `src/alteration/mod.rs` | MOVE |  | `AlterationCode` in `src/alteration/mod.rs` |
| none | `Change` in `src/alteration/mod.rs` | MOVE | Distinct from `hgvs::Change`. | `Change` in `src/alteration/mod.rs` |
| none | `Kind` in `src/alteration/mod.rs` | MOVE |  | `Kind` in `src/alteration/mod.rs` |
| none | `Origin` in `src/alteration/mod.rs` | MOVE |  | `Origin` in `src/alteration/mod.rs` |
| none | `alteration` in `src/alteration/mod.rs` | MOVE |  | `alteration` in `src/alteration/mod.rs` |
| none | `parse` in `src/alteration/mod.rs` | MOVE |  | `parse` in `src/alteration/mod.rs` |
| none | `HlaSuffix` in `src/alteration/pharmacogenomic.rs` | MOVE |  | `HlaSuffix` in `src/alteration/pharmacogenomic.rs` |
| none | `Star` in `src/alteration/pharmacogenomic.rs` | MOVE |  | `Star` in `src/alteration/pharmacogenomic.rs` |
| none | `StarSuffix` in `src/alteration/pharmacogenomic.rs` | MOVE |  | `StarSuffix` in `src/alteration/pharmacogenomic.rs` |
| none | `AlterationReferenceError` in `src/alteration_reference.rs` | MOVE |  | `AlterationReferenceError` in `src/alteration_reference.rs` |
| none | `Consequence` in `src/annotation.rs` | MOVE |  | `Consequence` in `src/annotation.rs` |
| none | `ConsequenceError` in `src/annotation.rs` | MOVE |  | `ConsequenceError` in `src/annotation.rs` |
| none | `GeneExtent` in `src/annotation.rs` | MOVE |  | `GeneExtent` in `src/annotation.rs` |
| none | `NmdEscape` in `src/annotation.rs` | MOVE |  | `NmdEscape` in `src/annotation.rs` |
| none | `NmdEscapeReason` in `src/annotation.rs` | MOVE |  | `NmdEscapeReason` in `src/annotation.rs` |
| none | `NmdRuleId` in `src/annotation.rs` | MOVE |  | `NmdRuleId` in `src/annotation.rs` |
| none | `SoTerm` in `src/annotation.rs` | MOVE |  | `SoTerm` in `src/annotation.rs` |
| none | `TranscriptAccession` in `src/annotation.rs` | MOVE |  | `TranscriptAccession` in `src/annotation.rs` |
| none | `TranscriptConsequence` in `src/annotation.rs` | MOVE |  | `TranscriptConsequence` in `src/annotation.rs` |
| none | `ClassificationType` in `src/clinvar_value.rs` | MOVE |  | `ClassificationType` in `src/clinvar_value.rs` |
| none | `ClinVarValueError` in `src/clinvar_value.rs` | MOVE |  | `ClinVarValueError` in `src/clinvar_value.rs` |
| none | `CodingError` in `src/coding/mod.rs` | MOVE |  | `CodingError` in `src/coding/mod.rs` |
| none | `SoCode` in `src/coding/mod.rs` | MOVE |  | `SoCode` in `src/coding/mod.rs` |
| none | `ClingenDosageScoreCode` in `src/coding/vocab.rs` | MOVE |  | `ClingenDosageScoreCode` in `src/coding/vocab.rs` |
| none | `ClingenGeneValidity2017Code` in `src/coding/vocab.rs` | MOVE |  | `ClingenGeneValidity2017Code` in `src/coding/vocab.rs` |
| none | `ClinvarClassificationCode` in `src/coding/vocab.rs` | MOVE |  | `ClinvarClassificationCode` in `src/coding/vocab.rs` |
| none | `HpoInheritanceCode` in `src/coding/vocab.rs` | MOVE |  | `HpoInheritanceCode` in `src/coding/vocab.rs` |
| none | `AlleleKey` in `src/coordinate.rs` | MOVE | Hot path. | `AlleleKey` in `src/coordinate.rs` |
| none | `CoordinateError` in `src/coordinate.rs` | MOVE |  | `CoordinateError` in `src/coordinate.rs` |
| none | `CopyChange` in `src/copy_number.rs` | MOVE |  | `CopyChange` in `src/copy_number.rs` |
| none | `CopyNumberChange` in `src/copy_number.rs` | MOVE |  | `CopyNumberChange` in `src/copy_number.rs` |
| none | `CopyNumberCount` in `src/copy_number.rs` | MOVE |  | `CopyNumberCount` in `src/copy_number.rs` |
| none | `EditKind` in `src/edit.rs` | MOVE |  | `EditKind` in `src/edit.rs` |
| none | `GeneticCode` in `src/genetic_code.rs` | MOVE |  | `GeneticCode` in `src/genetic_code.rs` |
| none | `Change` in `src/hgvs/mod.rs` | MOVE | Hot path. Known conflict on enum tags stay unchanged. | `Change` in `src/hgvs/mod.rs` |
| none | `Hgvs` in `src/hgvs/mod.rs` | MOVE | Hot path (HGVS parser). | `Hgvs` in `src/hgvs/mod.rs` |
| none | `HgvsCode` in `src/hgvs/mod.rs` | MOVE | Hot path (HGVS parser). | `HgvsCode` in `src/hgvs/mod.rs` |
| none | `Inner` in `src/hgvs/mod.rs` | MOVE | Hot path (HGVS parser). | `Inner` in `src/hgvs/mod.rs` |
| none | `Reference` in `src/hgvs/mod.rs` | MOVE | Hot path (HGVS parser). | `Reference` in `src/hgvs/mod.rs` |
| none | `hgvs` in `src/hgvs/mod.rs` | MOVE | Hot path (HGVS parser). | `hgvs` in `src/hgvs/mod.rs` |
| none | `parse` in `src/hgvs/mod.rs` | MOVE | Hot path (HGVS parser). | `parse` in `src/hgvs/mod.rs` |
| none | `Anchor` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser). | `Anchor` in `src/hgvs/nucleotide.rs` |
| none | `Bound` in `src/hgvs/nucleotide.rs` | MOVE | Distinct from the root `Bound`; it stays at `hgvs::Bound`. | `Bound` in `src/hgvs/nucleotide.rs` |
| none | `Location` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser). | `Location` in `src/hgvs/nucleotide.rs` |
| none | `Molecule` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser). | `Molecule` in `src/hgvs/nucleotide.rs` |
| none | `NaBody` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser); enum tags stay unchanged. | `NaBody` in `src/hgvs/nucleotide.rs` |
| none | `NaChange` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser). | `NaChange` in `src/hgvs/nucleotide.rs` |
| none | `NaCode` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser). | `NaCode` in `src/hgvs/nucleotide.rs` |
| none | `NaEdit` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser); enum tags stay unchanged. | `NaEdit` in `src/hgvs/nucleotide.rs` |
| none | `Position` in `src/hgvs/nucleotide.rs` | MOVE | Hot path. | `Position` in `src/hgvs/nucleotide.rs` |
| none | `PositionAnchor` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser). | `PositionAnchor` in `src/hgvs/nucleotide.rs` |
| none | `Whole` in `src/hgvs/nucleotide.rs` | MOVE | Hot path (HGVS parser). | `Whole` in `src/hgvs/nucleotide.rs` |
| none | `Nucleotide` in `src/hgvs/nucleotide_value.rs` | MOVE | Hot path (HGVS parser). | `Nucleotide` in `src/hgvs/nucleotide_value.rs` |
| none | `Nucleotides` in `src/hgvs/nucleotide_value.rs` | MOVE | Hot path (HGVS parser). | `Nucleotides` in `src/hgvs/nucleotide_value.rs` |
| none | `RnaBase` in `src/hgvs/nucleotide_value.rs` | MOVE | Hot path (HGVS parser). | `RnaBase` in `src/hgvs/nucleotide_value.rs` |
| none | `Distance` in `src/hgvs/protein.rs` | MOVE | Hot path (HGVS parser). | `Distance` in `src/hgvs/protein.rs` |
| none | `Extension` in `src/hgvs/protein.rs` | MOVE | Hot path (HGVS parser); enum tags stay unchanged. | `Extension` in `src/hgvs/protein.rs` |
| none | `ProteinChange` in `src/hgvs/protein.rs` | MOVE | Hot path (HGVS parser); enum tags stay unchanged. | `ProteinChange` in `src/hgvs/protein.rs` |
| none | `ProteinCode` in `src/hgvs/protein.rs` | MOVE | Hot path (HGVS parser). | `ProteinCode` in `src/hgvs/protein.rs` |
| none | `ProteinRange` in `src/hgvs/protein.rs` | MOVE | Hot path (HGVS parser). | `ProteinRange` in `src/hgvs/protein.rs` |
| none | `ProteinSite` in `src/hgvs/protein.rs` | MOVE | Distinct from the root `ProteinSite`; it stays at `hgvs::ProteinSite`. | `ProteinSite` in `src/hgvs/protein.rs` |
| none | `CosmicKind` in `src/identifier.rs` | MOVE |  | `CosmicKind` in `src/identifier.rs` |
| none | `IdError` in `src/identifier.rs` | MOVE |  | `IdError` in `src/identifier.rs` |
| none | `ModeOfInheritance` in `src/inheritance.rs` | MOVE |  | `ModeOfInheritance` in `src/inheritance.rs` |
| none | `IscnCode` in `src/iscn/mod.rs` | MOVE |  | `IscnCode` in `src/iscn/mod.rs` |
| none | `iscn` in `src/iscn/mod.rs` | MOVE |  | `iscn` in `src/iscn/mod.rs` |
| none | `parse` in `src/iscn/mod.rs` | MOVE |  | `parse` in `src/iscn/mod.rs` |
| none | `Alternative` in `src/iscn/types.rs` | MOVE |  | `Alternative` in `src/iscn/types.rs` |
| none | `Arm` in `src/iscn/types.rs` | MOVE |  | `Arm` in `src/iscn/types.rs` |
| none | `Band` in `src/iscn/types.rs` | MOVE |  | `Band` in `src/iscn/types.rs` |
| none | `Breakpoint` in `src/iscn/types.rs` | MOVE |  | `Breakpoint` in `src/iscn/types.rs` |
| none | `Cells` in `src/iscn/types.rs` | MOVE |  | `Cells` in `src/iscn/types.rs` |
| none | `Chromosome` in `src/iscn/types.rs` | MOVE | Distinct from the root `Chromosome`; it stays at `iscn::Chromosome`. | `Chromosome` in `src/iscn/types.rs` |
| none | `Clone` in `src/iscn/types.rs` | MOVE |  | `Clone` in `src/iscn/types.rs` |
| none | `CloneBase` in `src/iscn/types.rs` | MOVE |  | `CloneBase` in `src/iscn/types.rs` |
| none | `Count` in `src/iscn/types.rs` | MOVE |  | `Count` in `src/iscn/types.rs` |
| none | `Derivative` in `src/iscn/types.rs` | MOVE |  | `Derivative` in `src/iscn/types.rs` |
| none | `Event` in `src/iscn/types.rs` | MOVE |  | `Event` in `src/iscn/types.rs` |
| none | `Item` in `src/iscn/types.rs` | MOVE |  | `Item` in `src/iscn/types.rs` |
| none | `Karyotype` in `src/iscn/types.rs` | MOVE |  | `Karyotype` in `src/iscn/types.rs` |
| none | `Mixture` in `src/iscn/types.rs` | MOVE |  | `Mixture` in `src/iscn/types.rs` |
| none | `Neo` in `src/iscn/types.rs` | MOVE |  | `Neo` in `src/iscn/types.rs` |
| none | `Part` in `src/iscn/types.rs` | MOVE |  | `Part` in `src/iscn/types.rs` |
| none | `Rearrangement` in `src/iscn/types.rs` | MOVE |  | `Rearrangement` in `src/iscn/types.rs` |
| none | `RearrangementKind` in `src/iscn/types.rs` | MOVE |  | `RearrangementKind` in `src/iscn/types.rs` |
| none | `SexChromosome` in `src/iscn/types.rs` | MOVE |  | `SexChromosome` in `src/iscn/types.rs` |
| none | `Sign` in `src/iscn/types.rs` | MOVE |  | `Sign` in `src/iscn/types.rs` |
| none | `Site` in `src/iscn/types.rs` | MOVE |  | `Site` in `src/iscn/types.rs` |
| none | `SiteKind` in `src/iscn/types.rs` | MOVE |  | `SiteKind` in `src/iscn/types.rs` |
| none | `LiftFailure` in `src/lift.rs` | MOVE |  | `LiftFailure` in `src/lift.rs` |
| none | `LiftOutcome` in `src/lift.rs` | MOVE |  | `LiftOutcome` in `src/lift.rs` |
| none | `Lifted` in `src/lift.rs` | MOVE |  | `Lifted` in `src/lift.rs` |
| none | `Code` in `src/outcome.rs` | MOVE | Ticket 0072 renames the merged type to `RefusalCode`. | `RefusalCode` in `src/outcome.rs` |
| none | `InputCode` in `src/outcome.rs` | MOVE | Ticket 0072 renames the merged type to `InputRefusalCode`. | `InputRefusalCode` in `src/outcome.rs` |
| none | `Outcome` in `src/outcome.rs` | MOVE |  | `Outcome` in `src/outcome.rs` |
| none | `Parsed` in `src/outcome.rs` | MOVE |  | `Parsed` in `src/outcome.rs` |
| none | `Refusal` in `src/outcome.rs` | MOVE |  | `Refusal` in `src/outcome.rs` |
| none | `Span` in `src/outcome.rs` | MOVE | Hot path. Distinct from `Span0`: byte offsets into source text. | `Span` in `src/outcome.rs` |
| none | `MAX_LEN` in `src/parse.rs` | MOVE |  | `MAX_LEN` in `src/parse.rs` |
| none | `parse_bytes` in `src/parse.rs` | MOVE |  | `parse_bytes` in `src/parse.rs` |
| none | `Frame` in `src/peptide.rs` | MOVE |  | `Frame` in `src/peptide.rs` |
| none | `PeptideError` in `src/peptide.rs` | MOVE |  | `PeptideError` in `src/peptide.rs` |
| none | `difference` in `src/peptide.rs` | MOVE |  | `difference` in `src/peptide.rs` |
| none | `peptide` in `src/peptide.rs` | MOVE |  | `peptide` in `src/peptide.rs` |
| none | `replacement` in `src/peptide.rs` | MOVE |  | `replacement` in `src/peptide.rs` |
| none | `site` in `src/peptide.rs` | MOVE |  | `site` in `src/peptide.rs` |
| none | `FrequencyError` in `src/population_frequency.rs` | MOVE |  | `FrequencyError` in `src/population_frequency.rs` |
| none | `ProteinSite` in `src/protein_site.rs` | MOVE |  | `ProteinSite` in `src/protein_site.rs` |
| none | `ProteinSiteError` in `src/protein_site.rs` | MOVE |  | `ProteinSiteError` in `src/protein_site.rs` |
| none | `TranscriptReference` in `src/protein_site.rs` | MOVE |  | `TranscriptReference` in `src/protein_site.rs` |
| none | `ReferenceError` in `src/reference.rs` | MOVE |  | `ReferenceError` in `src/reference.rs` |
| none | `parse_chromosome` in `src/reference.rs` | MOVE | Hot path. | `parse_chromosome` in `src/reference.rs` |
| none | `without_chr_prefix` in `src/reference.rs` | MOVE |  | `without_chr_prefix` in `src/reference.rs` |
| none | `Residue` in `src/residue.rs` | MOVE |  | `Residue` in `src/residue.rs` |
| none | `reverse_complement` in `src/sequence.rs` | MOVE |  | `reverse_complement` in `src/sequence.rs` |
| none | `trim_flanks` in `src/sequence.rs` | MOVE |  | `trim_flanks` in `src/sequence.rs` |
| none | `CohortObservation` in `src/source_shapes.rs` | MOVE |  | `CohortObservation` in `src/source_shapes.rs` |
| none | `CohortUnit` in `src/source_shapes.rs` | MOVE |  | `CohortUnit` in `src/source_shapes.rs` |
| none | `ConditionCount` in `src/source_shapes.rs` | MOVE |  | `ConditionCount` in `src/source_shapes.rs` |
| none | `Method` in `src/source_shapes.rs` | MOVE |  | `Method` in `src/source_shapes.rs` |
| none | `Subject` in `src/source_shapes.rs` | MOVE |  | `Subject` in `src/source_shapes.rs` |
| none | `SubjectError` in `src/source_shapes.rs` | MOVE |  | `SubjectError` in `src/source_shapes.rs` |
| none | `TranscriptId` in `src/source_shapes.rs` | MOVE |  | `TranscriptId` in `src/source_shapes.rs` |
| none | `SourceTextError` in `src/source_text.rs` | MOVE |  | `SourceTextError` in `src/source_text.rs` |
| none | `TextError` in `src/source_text.rs` | MOVE |  | `TextError` in `src/source_text.rs` |
| none | `AlignedExon` in `src/transcript.rs` | MOVE |  | `AlignedExon` in `src/transcript.rs` |
| none | `AlignmentError` in `src/transcript.rs` | MOVE |  | `AlignmentError` in `src/transcript.rs` |
| none | `Cigar` in `src/transcript.rs` | MOVE |  | `Cigar` in `src/transcript.rs` |
| none | `CigarCode` in `src/transcript.rs` | MOVE |  | `CigarCode` in `src/transcript.rs` |
| none | `CigarOp` in `src/transcript.rs` | MOVE |  | `CigarOp` in `src/transcript.rs` |
| none | `Transcript` in `src/transcript.rs` | MOVE |  | `Transcript` in `src/transcript.rs` |
| none | `TranscriptAlignment` in `src/transcript.rs` | MOVE |  | `TranscriptAlignment` in `src/transcript.rs` |
| none | `TranscriptError` in `src/transcript.rs` | MOVE |  | `TranscriptError` in `src/transcript.rs` |
| none | `TranscriptPosition` in `src/transcript_position.rs` | MOVE |  | `TranscriptPosition` in `src/transcript_position.rs` |
| none | `Region` in `src/transcript_region.rs` | MOVE |  | `Region` in `src/transcript_region.rs` |
| none | `RegionKind` in `src/transcript_region.rs` | MOVE |  | `RegionKind` in `src/transcript_region.rs` |
| none | `UncertainLocation` in `src/uncertain.rs` | MOVE |  | `UncertainLocation` in `src/uncertain.rs` |
| none | `AminoAcidsError` in `src/uniprot_feature.rs` | MOVE |  | `AminoAcidsError` in `src/uniprot_feature.rs` |
| none | `UniProtIsoformError` in `src/uniprot_feature.rs` | MOVE |  | `UniProtIsoformError` in `src/uniprot_feature.rs` |
| none | `AccessionCode` in `src/value.rs` | MOVE |  | `AccessionCode` in `src/value.rs` |
| none | `ExpressionError` in `src/variant/notation.rs` | MOVE |  | `ExpressionError` in `src/variant/notation.rs` |
| none | `Category` in `src/variant_reference.rs` | MOVE |  | `Category` in `src/variant/statement/category.rs` |
| none | `VariantRefError` in `src/variant_reference.rs` | MOVE |  | `VariantRefError` in `src/variant/statement/category.rs` |
| none | `Alternate` in `src/vcf.rs` | MOVE |  | `Alternate` in `src/vcf.rs` |
| none | `Site` in `src/vcf.rs` | MOVE |  | `Site` in `src/vcf.rs` |
| none | `SiteError` in `src/vcf.rs` | MOVE |  | `SiteError` in `src/vcf.rs` |
| none | `vcf` in `src/vcf.rs` | MOVE |  | `vcf` in `src/vcf.rs` |

## Approved API additions

The PM's 2026-11-01 ruling adds caller-safe macro implementations and compile-time checked Text literals. Hidden dependency re-exports let expansions use BioData's enabled dependencies when the caller renames BioData. Serde and schema gates are selected in BioData, not the invoking crate. Canonical enum schema names, identities and descriptions stay unchanged.

| Public item | Contract |
|---|---|
| `__biodata_text_serde` in `src/macros.rs` | Hidden serde expansion selected by BioData's feature. |
| `__biodata_text_schema` in `src/macros.rs` | Hidden schema expansion selected by BioData's feature. |
| `__biodata_enum_serde` in `src/macros.rs` | Hidden canonical enum serde expansion selected by BioData's feature. |
| `__biodata_enum_schema` in `src/macros.rs` | Hidden canonical enum schema expansion selected by BioData's feature. |
| `__biodata_wire_serde` in `src/macros.rs` | Hidden helper selected by BioData features for exported macro callers. |
| `__biodata_wire_schema` in `src/macros.rs` | Hidden helper selected by BioData features for exported macro callers. |
| `__biodata_native_serde` in `src/macros.rs` | Hidden helper selected by BioData features for exported macro callers. |
| `__biodata_native_schema` in `src/macros.rs` | Hidden helper selected by BioData features for exported macro callers. |
| `TextLiteral` in `src/text_literal.rs` | A checked static input token; its const constructor returns the same errors as Text's runtime constructor. Conversion to Text trims and allocates without a runtime refusal. |
| `text` in `src/text_literal.rs` | `text!(literal)` forces validation during const evaluation; invalid literals cannot compile. |
| `parse_loose` in `src/hgvs/loose.rs` | Ticket 0078 adds opt-in reading of one loose spelling after strict refusal. |
| `LooseHgvs` in `src/hgvs/loose.rs` | The value, spelling and optional departure from strict HGVS. |
| `Departure` in `src/hgvs/loose.rs` | How the source departs from strict HGVS, including positions before a noncoding transcript. |
| `LengthCheck` in `src/hgvs/loose.rs` | Whether the location confirms the stated length. |
| `ProteinRangeError` in `src/hgvs/protein.rs` | Ticket 0024: `ProteinRange::new(first, last)` refuses a last position that does not lie after the first, with code `hgvs.protein_range.order`. One site is written through `ProteinRange::from(site)`. The HGVS parser checks range order through this constructor and still reports a disordered range as `hgvs.protein_edit.invalid`, so this code never reaches a parse result. The error type has no schema and is never serialized. |
| `TrialIdentifier` in `src/trial_detail.rs` | A trial cross-reference with the publisher's original identifier type. |
| `FaersSeriousnessFlag` in `src/adverse_event/values.rs` | Ticket 0029: pair a flag’s meaning with the source code, including unknown and empty codes. |
| `FaersSeriousnessStatus` in `src/adverse_event/values.rs` | Ticket 0029: distinguish recorded, not recorded and unrecognized flags. |
| `ReportDate` in `src/adverse_event/values.rs` | Ticket 0029: hold a checked date at the source precision or the unchanged source text. |
| `FaersSerious` in `src/adverse_event/codes.rs` | Ticket 0033: pair the report-level `serious` code with its published meaning, keeping unknown and empty codes. |
| `FaersSex` in `src/adverse_event/codes.rs` | Ticket 0033: pair the `patientsex` code with its published meaning, keeping unknown and empty codes. |
| `FaersQualification` in `src/adverse_event/codes.rs` | Ticket 0033: pair the `primarysource.qualification` code with its published meaning, keeping unknown and empty codes. |
| `FaersDrugRole` in `src/adverse_event/codes.rs` | Ticket 0033: pair the `drugcharacterization` code with its published meaning, keeping unknown and empty codes. |
| `FaersActionTaken` in `src/adverse_event/codes.rs` | Ticket 0033: pair the `actiondrug` code with its published meaning, keeping unknown and empty codes. |
| `FaersReactionOutcome` in `src/adverse_event/codes.rs` | Ticket 0033: pair the `reactionoutcome` code with its published meaning, keeping unknown and empty codes. |
| `FaersSeriousMeaning` in `src/adverse_event/codes.rs` | Ticket 0033: the meanings openFDA publishes for report-level `serious`, plus unrecognized. |
| `FaersSexMeaning` in `src/adverse_event/codes.rs` | Ticket 0033: the meanings openFDA publishes for `patientsex`, plus unrecognized. |
| `FaersAgeUnitMeaning` in `src/adverse_event/codes.rs` | Ticket 0033: the meanings openFDA publishes for `patientonsetageunit`, plus unrecognized. |
| `FaersQualificationMeaning` in `src/adverse_event/codes.rs` | Ticket 0033: the meanings openFDA publishes for `primarysource.qualification`, plus unrecognized. |
| `FaersDrugRoleMeaning` in `src/adverse_event/codes.rs` | Ticket 0033: the meanings openFDA publishes for `drugcharacterization`, plus unrecognized. |
| `FaersActionTakenMeaning` in `src/adverse_event/codes.rs` | Ticket 0033: the meanings openFDA publishes for `actiondrug`, plus unrecognized. |
| `FaersReactionOutcomeMeaning` in `src/adverse_event/codes.rs` | Ticket 0033: the meanings openFDA publishes for `reactionoutcome`, plus unrecognized. |
| `FaersReportHead` in `src/adverse_event/faers.rs` | Ticket 0033: a FAERS report without its drug and reaction rows; `FaersReport` flattens it. |
| `MaudeReportHead` in `src/adverse_event/maude.rs` | Ticket 0033: a MAUDE report without its device and narrative rows; `MaudeReport` flattens it. |
| `VaersCell` in `src/adverse_event/vaers.rs` | Ticket 0033: one CDC WONDER cell as its attribute names and unchanged text. |
| `VaersRow` in `src/adverse_event/vaers.rs` | Ticket 0033: one CDC WONDER table row of label, count and percent cells. |
| `VaersNotice` in `src/adverse_event/vaers.rs` | Ticket 0033: one publisher message, footnote or caveat. |
| `VaersScope` in `src/adverse_event/vaers.rs` | Ticket 0033: the fixed geographic selection of a table. |
| `VaersTable` in `src/adverse_event/vaers.rs` | Ticket 0033: one CDC WONDER VAERS summary table with its notices. |
| `AdverseEventReportSummary` in `src/adverse_event/summary.rs` | Ticket 0033: a FAERS or MAUDE report's identity line (id, version, seriousness, event type, first receipt text) that search rows and section pages repeat. |
| `FaersReactionCount` in `src/adverse_event/summary.rs` | Ticket 0033: one reaction term and its report count from an openFDA count reply. |
| `Article` in `src/article.rs` | Publication content with at least one checked identifier. |
| `ArticleCitation` in `src/article.rs` | Bibliographic metadata. |
| `ArticleIdentity` in `src/article/identity.rs` | Checked identifiers for a publication. |
| `PublicationType` in `src/article.rs` | Publication category. |
| `AbstractPart` in `src/article/publication.rs` | Source-labelled abstract paragraph. |
| `MeshHeading` in `src/article/publication.rs` | MeSH descriptor with its major-topic flag and qualifiers. |
| `MeshQualifier` in `src/article/publication.rs` | MeSH qualifier with its own major-topic flag. |
| `PublicationRelation` in `src/article/publication.rs` | Publisher-stated relationship between publications. |
| `PublicationRelationDirection` in `src/article/publication.rs` | Direction of a publication relationship. |
| `PublicationRelationKind` in `src/article/publication.rs` | Category of a publication relationship. |
| `Disease` in `src/disease/record.rs` | Publisher disease record and its attribution. |
| `DiseaseConcept` in `src/disease/record.rs` | Optional source identifier and label for a disease. |
| `ProteinInteraction` in `src/protein/interaction.rs` | One STRING functional association with its combined confidence and evidence channels. |
| `InteractionEvidence` in `src/protein/interaction.rs` | STRING evidence channel scores above zero. |
| `ProteinChemblTarget` in `src/protein/interaction.rs` | One ChEMBL single-protein target with ChEMBL's own assay and activity totals. |
| `SourceRelease` in `src/source_release.rs` | A publisher's database release number and date, apart from record data and retrieval time. |
| `CellLineChemblRecord` in `src/cell_line/chembl.rs` | ChEMBL cell record joined to a Cellosaurus accession. |
| `StudySample` in `src/study/rows.rs` | Sample identity and type, without patient or clinical attributes. |
| `StudyMutation` in `src/study/rows.rs` | Mutation observed in one sample with its unnormalized protein change. |
| `StudyMutationAllele` in `src/study/rows.rs` | Mutation's genomic allele in one sample with one-based inclusive positions. |
| `StudyStructuralVariant` in `src/study/rows.rs` | Fusion or rearrangement observed in one sample. |
| `StudyCopyNumberCounts` in `src/study/rows.rs` | cBioPortal's sample counts for one gene's amplification and deep-deletion calls. |
| `Grant` in `src/grant.rs` | One NIH RePORTER award row for one fiscal year. |
| `GrantInstitute` in `src/grant.rs` | Administering NIH institute or center. |
| `GrantOrganization` in `src/grant.rs` | Funded organization as RePORTER spells it. |
| `GrantInvestigator` in `src/grant.rs` | Principal investigator on an award row. |
| `TrialDisease` in `src/trial_nci.rs` | Ticket 0037: a disease concept NCI attaches to a trial, with its NCIt code, lead marker and coding marker. |
| `TrialDiseaseRef` in `src/trial_nci.rs` | Ticket 0037: a trial disease named by its NCIt code and name only. |
| `TrialBiomarker` in `src/trial_nci.rs` | Ticket 0037: a biomarker NCI lists in a trial's eligibility, with its published use. |
| `TrialInterventionConcept` in `src/trial_nci.rs` | Ticket 0037: an NCIt-coded intervention attached to a trial arm. |
| `TrialCriterion` in `src/trial_nci.rs` | Ticket 0037: one whole eligibility criterion with its inclusion marker and display order. |
| `TrialStructuredEligibility` in `src/trial_nci.rs` | Ticket 0037: `TrialEligibility` plus NCI's numeric age limits; ticket 0062 keeps a sex value outside `TrialSex` only in the shared eligibility's `unlisted_sex`. |
| `TrialCodedOutcome` in `src/trial_nci.rs` | Ticket 0037: a registered outcome whose collection may be missing or new, with the registry's own collection code and plain-text description. |
| `TrialCodedArm` in `src/trial_nci.rs` | Ticket 0037: a registry arm with its plain-text description and any arm type outside `TrialArmKind`, kept as published. |
| `TrialSiteSummary` in `src/trial_nci.rs` | Ticket 0037: a trial site's published name, place and recruitment status. |
| `NciTrialPhase` in `src/trial_nci.rs` | Ticket 0037: NCI's closed phase vocabulary. |
| `NciTrialStatus` in `src/trial_nci.rs` | Ticket 0037: NCI's closed current trial status vocabulary. |
| `TrialOrganization` in `src/trial_organization.rs` | Ticket 0037: an organization a trial registry lists, with `TrialCoordinates`. |
| `BiomarkerConcept` in `src/biomarker.rs` | Ticket 0037: an NCIt biomarker concept's codes, name, categories and trial count. |
| `BiomarkerConceptDetail` in `src/biomarker.rs` | Ticket 0037: a biomarker concept with its synonyms, hierarchy and eligibility uses. |
| `TrialProtocolSummary` in `src/trial_detail.rs` | Ticket 0043: the protocol values a registry search row shows beside the trial's identity (titles, status, stop reason, phases, purpose, sponsor, key dates, results flag, URL); `TrialProtocol` holds it flattened, so the protocol's JSON keeps its field names. |
| `TrialEnrollment` in `src/trial_results.rs` | Ticket 0043: Registered enrollment count with the registry's actual or estimated qualifier, and any other qualifier kept as published. |
| `TrialResultRecord` in `src/trial_results.rs` | Ticket 0043: One whole record of a trial's posted results, tagged by kind: outcome, flow, baseline or adverse event. |
| `TrialPostedOutcome` in `src/trial_results.rs` | Ticket 0043: A posted outcome measure with its groups, denominators, values and analyses. |
| `TrialResultGroup` in `src/trial_results.rs` | Ticket 0043: An arm or comparison group of the posted results, named by its registry group ID. |
| `TrialResultDenominator` in `src/trial_results.rs` | Ticket 0043: The number analyzed in each group for one unit. |
| `TrialResultCount` in `src/trial_results.rs` | Ticket 0043: One group's reported count, kept as the registry's string. |
| `TrialResultClass` in `src/trial_results.rs` | Ticket 0043: One row of reported values with its categories. |
| `TrialResultCategory` in `src/trial_results.rs` | Ticket 0043: One category of a row with its values by group. |
| `TrialResultMeasurement` in `src/trial_results.rs` | Ticket 0043: One group's reported value with its spread or limits, as strings. |
| `TrialResultAnalysis` in `src/trial_results.rs` | Ticket 0043: One posted statistical analysis and the groups it compares. |
| `TrialAdverseEvents` in `src/trial_results.rs` | Ticket 0043: How the trial collected adverse events. |
| `TrialEventGroup` in `src/trial_results.rs` | Ticket 0043: An adverse-event group with its reported death, serious and other counts. |
| `TrialEvent` in `src/trial_results.rs` | Ticket 0043: One adverse-event term with its statistics by group. |
| `TrialEventStats` in `src/trial_results.rs` | Ticket 0043: One group's counts for an adverse-event term. |
| `TrialParticipantFlow` in `src/trial_results.rs` | Ticket 0043: Participant-flow recruitment and pre-assignment notes. |
| `TrialFlowPeriod` in `src/trial_results.rs` | Ticket 0043: One participant-flow period with its milestones and dropout reasons. |
| `TrialFlowMilestone` in `src/trial_results.rs` | Ticket 0043: One milestone of a flow period with its counts by group. |
| `TrialFlowAchievement` in `src/trial_results.rs` | Ticket 0043: Participants reaching a milestone in one flow group. |
| `TrialFlowDrop` in `src/trial_results.rs` | Ticket 0043: One reason participants did not complete a flow period. |
| `TrialFlowReason` in `src/trial_results.rs` | Ticket 0043: Participants leaving for one reason in one flow group. |
| `TrialBaseline` in `src/trial_results.rs` | Ticket 0043: The baseline analysis population and its denominators. |
| `TrialBaselineMeasure` in `src/trial_results.rs` | Ticket 0043: One baseline characteristic with its values by group. |
| `CancerPtpm` in `src/gene/expression.rs` | Ticket 0036: one cancer's Human Protein Atlas RNA abundance in pTPM. |
| `CivicGene` in `src/gene/annotations.rs` | Ticket 0036: CIViC's gene-level entry without evidence or variant lists. |
| `ClinGenActionabilityPair` in `src/gene/clingen.rs` | Ticket 0036: a ClinGen actionability outcome-intervention pair and its scores. |
| `ClinGenActionabilityRow` in `src/gene/clingen.rs` | Ticket 0036: one gene-condition row of a ClinGen actionability summary. |
| `ClinGenDosage` in `src/gene/clingen.rs` | Ticket 0036, reshaped in ticket 0110: one ClinGen dosage curation record for a gene or region (both directions and evaluation date). |
| `ClinGenDosageAssessment` in `src/gene/clingen.rs` | Ticket 0110: one ClinGen dosage sensitivity assessment for copy loss or gain (score term, optional disease CURIE, supporting PMIDs). |
| `ClinGenRegion` in `src/gene/clingen.rs` | Ticket 0036, updated in ticket 0110: one ClinGen ISCA region dosage curation embedding `ClinGenDosage`. |
| `ClinGenValidity` in `src/disease/curation.rs` | Ticket 0036: one ClinGen gene-disease validity record. |
| `Constraint` in `src/gene/annotations.rs` | Ticket 0036: gnomAD gene constraint metrics for one transcript. |
| `ExpectedCount` in `src/number.rs` | Ticket 0074 adds a finite, nonnegative decimal for gnomAD's expected loss-of-function count. |
| `GenccSubmission` in `src/disease/curation.rs` | Ticket 0036: one GenCC submitter's gene-disease submission. |
| `GeneExpression` in `src/gene/expression.rs` | Ticket 0036: a gene's Human Protein Atlas expression and subcellular locations. |
| `Oncokb` in `src/gene/oncokb.rs` | Ticket 0036: OncoKB's gene summary, background and transcripts. |
| `OncokbCard` in `src/gene/oncokb.rs` | Ticket 0036: OncoKB's gene type and highest levels. |
| `OncokbGeneType` in `src/gene/oncokb.rs` | Ticket 0036: OncoKB's five published gene classifications. |
| `OncokbTranscript` in `src/gene/oncokb.rs` | Ticket 0036: the transcript OncoKB uses on one genome build. |
| `RnaAbundance` in `src/gene/expression.rs` | Ticket 0036: a finite nonnegative RNA abundance. |
| `RnaUnit` in `src/gene/expression.rs` | Ticket 0036: the Human Protein Atlas RNA abundance units. |
| `TissueNtpm` in `src/gene/expression.rs` | Ticket 0036: one tissue's Human Protein Atlas RNA abundance in nTPM. |
| `WithdrawnGene` in `src/gene/model.rs` | Ticket 0036: a withdrawn HGNC record and its merge destinations. |
| `GeneSearchRow` in `src/gene/model.rs` | Ticket 0051: the HGNC values a gene search row shows (identity, locus group, location, status, unlisted status, name), with `Gene`'s field names; `From<Gene>` and `From<&Gene>` keep those values. |
| `CompanionBiomarkerText` in `src/diagnostic/companion.rs` | Ticket 0034: the two biomarker cells of FDA's individual companion diagnostic table, as text. |
| `CompanionRowLinks` in `src/diagnostic/companion.rs` | Ticket 0034: the links in each cell of a companion diagnostic row, under the cell's name. |
| `CompanionRowText` in `src/diagnostic/companion.rs` | Ticket 0034: the row date and the cells both FDA companion diagnostic tables carry, each stated once. |
| `DeviceClearance` in `src/diagnostic/device.rs` | Ticket 0034: an FDA 510(k) or De Novo record as openFDA states it. |
| `DeviceRecall` in `src/diagnostic/device.rs` | Ticket 0034: an FDA device product recall record with its matching enforcement fields. |
| `DeviceRecallHeader` in `src/diagnostic/device.rs` | Ticket 0034: the identity of one FDA device product recall record. |
| `DeviceRecallSummary` in `src/diagnostic/device.rs` | Ticket 0034: a recall's header with its classification, product description and reason. |
| `DeviceSubmissionHeader` in `src/diagnostic/device.rs` | Ticket 0034: the identity and decision part of a `DeviceSubmission`. |
| `DeviceSubmissionMetadata` in `src/diagnostic/device.rs` | Ticket 0034: the dates, review panel, product code and supplement part of a `DeviceSubmission`. |
| `GtrConditionMention` in `src/diagnostic/gtr.rs` | Ticket 0034: a condition named for a GTR test version, by MedGen identifier when given and label. |
| `GtrConditionRow` in `src/diagnostic/gtr.rs` | Ticket 0034: one condition listed for a GTR test version, without the version's identifier. |
| `GtrGeneRow` in `src/diagnostic/gtr.rs` | Ticket 0034: one gene listed for a GTR test version, without the version's identifier. |
| `GtrLabAddress` in `src/diagnostic/gtr.rs` | Ticket 0034: a laboratory's mailing address from GTR's XML release. |
| `GtrLabCertification` in `src/diagnostic/gtr.rs` | Ticket 0034: one laboratory certification from GTR's XML release. |
| `GtrLaboratory` in `src/diagnostic/gtr.rs` | Ticket 0034: the laboratory a GTR test-version row names. |
| `GtrNativeStatus` in `src/diagnostic/gtr.rs` | Ticket 0034: GTR's five status flags with their exact source codes. |
| `GtrTestDetails` in `src/diagnostic/gtr.rs` | Ticket 0034: a GTR test version's status flags, dates, codes and laboratory registry details. |
| `GtrTestHeader` in `src/diagnostic/gtr.rs` | Ticket 0034: a GTR test version's identity, name, laboratory, method categories and specimens. |
| `WhoIvdSummary` in `src/diagnostic/regulatory.rs` | Ticket 0034: a WHO product with cells from its first matching row. |
| `GwasAssociation` in `src/gwas/records.rs` | Ticket 0035: a GWAS Catalog association with its traits, effect alleles, p-value and effect sizes, moved from BioMCP. |
| `GwasEffectAllele` in `src/gwas/records.rs` | Ticket 0035: a Catalog effect allele paired with its rsID. |
| `GwasCatalogAllele` in `src/gwas/records.rs` | Ticket 0035: a Catalog effect allele identified by position or HLA name. |
| `GwasCatalogAlleleKind` in `src/gwas/records.rs` | Ticket 0035: the syntax of a Catalog allele identifier outside dbSNP. |
| `GwasTrait` in `src/gwas/records.rs` | Ticket 0035: an ontology term the Catalog mapped a trait to, with its label. |
| `GwasReportedGene` in `src/gwas/records.rs` | Ticket 0035: an author-reported gene with Ensembl and Entrez identifiers. |
| `GwasLocus` in `src/gwas/records.rs` | Ticket 0035: an association locus with risk alleles and reported genes. |
| `GwasStudy` in `src/gwas/records.rs` | Ticket 0035: a GWAS Catalog study record. |
| `GwasStudySample` in `src/gwas/records.rs` | Ticket 0035: an ancestry category and its sample size. |
| `GwasCountry` in `src/gwas/records.rs` | Ticket 0035: a country, area and region triple. |
| `GwasAncestry` in `src/gwas/records.rs` | Ticket 0035: one study stage's sample size, ancestry groups and countries. |
| `GnomadCounts` in `src/variant/population/counts.rs` | Ticket 0035: gnomAD allele counts for a dataset or group, holding a checked `PopulationFrequency` when the release is known. |
| `GnomadPopulation` in `src/variant/population/counts.rs` | Ticket 0035: one gnomAD allele's exome and genome counts in one dataset. |
| `DiseaseSite` in `src/disease/site.rs` | Ticket 0038: a publisher catalog site code, label and active flag. |
| `DiseaseXref` in `src/disease/xref.rs` | Ticket 0038: a publisher cross-reference relation with the outbound link the publisher gives. |
| `OrphanetPrevalence` in `src/disease/epidemiology.rs` | Ticket 0038: one Orphanet prevalence or incidence estimate as published. |
| `OrphanetEpidemiology` in `src/disease/epidemiology.rs` | Ticket 0038: one Orphanet disorder's estimates, ages of onset and types of inheritance. |
| `HpoTermMatch` in `src/disease/hpo.rs` | Ticket 0038: a requested HPO term and the release annotations that satisfy it. |
| `HpoGeneLink` in `src/disease/hpo.rs` | Ticket 0038: a gene link an HPO release supplies for a disease. |
| `HpoDiseaseMatch` in `src/disease/hpo.rs` | Ticket 0038: a disease in an HPO release with annotations for every requested term. |
| `PhenotypeMatch` in `src/phenotype/matches.rs` | Ticket 0038: one entity Monarch ranks for a set of phenotype terms, with its scores. |
| `PhenotypeBestMatch` in `src/phenotype/matches.rs` | Ticket 0038: a queried term's best-matching phenotype within a ranked entity. |
| `PhenotypeMatchTerm` in `src/phenotype/matches.rs` | Ticket 0038: a queried HP term with the label Monarch matched. |
| `PhenotypeMatchMethod` in `src/phenotype/matches.rs` | Ticket 0038: Monarch's stated similarity settings. |
| `PhenotypeAncestor` in `src/phenotype/ancestors.rs` | Ticket 0038: an HP term and its OLS label. |
| `PhenotypeTermStatus` in `src/phenotype/ancestors.rs` | Ticket 0038: whether OLS marks a term obsolete, and its named replacements. |
| `AuthorizationDateRole` in `src/drug/authorization.rs` | Ticket 0044: one regulator date role with the regulator's own caption and procedure reference. |
| `DrugIndication` in `src/drug/claims.rs` | Ticket 0044: an indication's wording, references, population and combination, without its drug or provenance; `DrugIndicationClaim` flattens it. |
| `DrugLabelVersion` in `src/drug/authorization.rs` | Ticket 0044: one archived label version, its supplement, approval date, label and letter. |
| `DrugMarketAuthorization` in `src/drug/authorization.rs` | Ticket 0044: one market's own authorization record for a drug name. |
| `DrugRecordDetails` in `src/drug/identity.rs` | Ticket 0044: a drug record's other names, official names, revision and update date. |
| `DrugRecord` in `src/drug/identity.rs` | Ticket 0052: one drug card as one record: its `DrugIdentity`, its flattened `DrugRecordDetails` and its cross-reference, parent, product and formulation `DrugIdentityRelation` lists. |
| `PgxDrugIdentity` in `src/pgx/cpic.rs` | Ticket 0044: one drug in CPIC's drug list and its ClinPGx accession. |
| `DrugEssentialMedicineDecision` in `src/drug/regulatory/who.rs` | Ticket 0045: One WHO Expert Committee decision on a listing. |
| `DrugEssentialMedicineListing` in `src/drug/regulatory/who.rs` | Ticket 0045: One WHO Model List of Essential Medicines listing for one indication. |
| `DrugFdaDocument` in `src/drug/regulatory/fda.rs` | Ticket 0045: One application document Drugs@FDA links. |
| `DrugFdaIngredient` in `src/drug/regulatory/fda.rs` | Ticket 0045: One active ingredient and strength as Drugs@FDA lists them. |
| `DrugFdaLatestSubmission` in `src/drug/regulatory/fda.rs` | Ticket 0045: An application's most recent dated submission. |
| `DrugFdaLetterPurpose` in `src/drug/regulatory/fda.rs` | Ticket 0045: The purpose an FDA approval letter states for an efficacy supplement, with the letter it came from. |
| `DrugFdaOriginalApproval` in `src/drug/regulatory/fda.rs` | Ticket 0045: An application's original approval date and submission number. |
| `DrugFdaProduct` in `src/drug/regulatory/fda.rs` | Ticket 0045: One product within a Drugs@FDA application, with its ingredients, form, route, marketing status and reference designations. |
| `DrugFdaProperty` in `src/drug/regulatory/fda.rs` | Ticket 0045: One Drugs@FDA submission property code. |
| `DrugFdaSubmission` in `src/drug/regulatory/fda.rs` | Ticket 0045: One Drugs@FDA submission: an `AuthorizationEvent` plus the submission's number, review priority, class code and property codes. |
| `DrugRecall` in `src/drug/regulatory/recall.rs` | Ticket 0045: One FDA drug recall record in full. |
| `DrugRecallClassification` in `src/drug/regulatory/recall.rs` | Ticket 0045: FDA's drug recall classification. |
| `DrugRecallHeader` in `src/drug/regulatory/recall.rs` | Ticket 0045: One FDA drug recall record's header. |
| `DrugSafetyCommunication` in `src/drug/regulatory/notices.rs` | Ticket 0045: One FDA Drug Safety Communication as its index lists it and its page states. |
| `DrugSafetySignal` in `src/drug/regulatory/notices.rs` | Ticket 0045: One row of FDA's quarterly potential safety signals. |
| `DrugWhoRow` in `src/drug/regulatory/who.rs` | Ticket 0045: Every cell of one WHO prequalified product record. |
| `DrugWithdrawal` in `src/drug/regulatory/notices.rs` | Ticket 0045: One indication FDA lists as withdrawn from accelerated approval. |
| `PurpleBookDesignationCount` in `src/drug/regulatory/purple_book.rs` | Ticket 0045: How many of an application's presentations carry one Purple Book designation. |
| `PurpleBookLicense` in `src/drug/regulatory/purple_book.rs` | Ticket 0045: FDA's Purple Book license type. |
| `PurpleBookLicensedProduct` in `src/drug/regulatory/purple_book.rs` | Ticket 0045: One product the Purple Book lists under a licence: its BLA number and names. |
| `PurpleBookPresentation` in `src/drug/regulatory/purple_book.rs` | Ticket 0045: One presentation in a Purple Book release, with its reference product. |
| `PurpleBookProduct` in `src/drug/regulatory/purple_book.rs` | Ticket 0045: One licensed application in a Purple Book release, summarizing its presentations. |
| `PurpleBookReference` in `src/drug/regulatory/purple_book.rs` | Ticket 0045: One reference product the Purple Book names, with the applications its names match. |
| `WhoDateStatus` in `src/drug/regulatory/who.rs` | Ticket 0045: Why a WHO prequalification row carries no date. |
| `DrugLabelHeading` in `src/drug/label.rs` | Ticket 0049: one heading as the drug label prints it, numbering included. |
| `DrugLabelOutline` in `src/drug/label.rs` | Ticket 0049: the label's own recent major changes lines and section headings. |
| `DrugLabelPassage` in `src/drug/label.rs` | Ticket 0049: the subsection heading above a passage in a drug label. |
| `DrugInteractionLevel` in `src/drug/interaction.rs` | Ticket 0049: a drug interaction level as the source publishes it. |
| `ArticleIndexing` in `src/article/sections.rs` | Ticket 0046: an article's MeSH headings, keywords, affiliations and ORCID identifiers from its citation record. |
| `ArticleTldr` in `src/article/sections.rs` | Ticket 0046: a machine-written one-sentence summary of a paper, its model and the provider's citation counts. |
| `ArticleCitationCounts` in `src/article/sections.rs` | Ticket 0046: citing, clinical-citing and reference counts and the final relative citation ratio for one PubMed paper. |
| `AnnotationKind` in `src/article/sections.rs` | Ticket 0046: category of a text-mined concept. |
| `AnnotatedEntity` in `src/article/sections.rs` | Ticket 0046: one normalized text-mined concept with its mention count and identifiers. |
| `FigureCaption` in `src/article/files.rs` | Ticket 0046: a figure's label and caption. |
| `SupplementFileKind` in `src/article/files.rs` | Ticket 0046: format of a supplementary file. |
| `SupplementFile` in `src/article/files.rs` | Ticket 0046: a supplementary file an article declares and its archive holds. |
| `PmcRecordVersion` in `src/article/files.rs` | Ticket 0046: the processing version and manuscript flag of a PMC Open Access record. |
| `CitationIntent` in `src/article/search.rs` | Ticket 0046: a provider's reason for one paper citing another. |
| `LitVarCandidate` in `src/article/search.rs` | Ticket 0046: a variant a literature service offers for a search term. |
| `ArticleSentence` in `src/article/search.rs` | Ticket 0046: a sentence a search service found resembling a query. |
| `LitVarId` in `src/article/search.rs` | Ticket 0048: LitVar's identifier for one variant record. |
| `Affiliation` in `src/article/sections.rs` | Ticket 0048: an institution an author lists, as the citation record writes it. |
| `CitationClassification` in `src/article/citing.rs` | Ticket 0048: the intents (listed, and unlisted as spelled) and influential flag a citation index states for one citation. |
| `CitationContext` in `src/article/citing.rs` | Ticket 0048: a passage of a citing paper that carries a citation, unchanged. |
| `ArticleAccess` in `src/article/citing.rs` | Ticket 0048: an archive's open-access flag and stated license for a paper. |
| `ArticleFrontMatter` in `src/article/body.rs` | Ticket 0048: the title and typed identifiers a full-text record states. |
| `ArticleReference` in `src/article/body.rs` | Ticket 0048: one reference list entry with its own label, PMID and DOI. |
| `ArticleParagraph` in `src/article/body.rs` | Ticket 0048: one body paragraph and the reference entries it cites. |
| `ArticleBodyBlock` in `src/article/body.rs` | Ticket 0048: one body block's plain text, Markdown, citations and paragraphs. |
| `ArticleBodyPartKind` in `src/article/body.rs` | Ticket 0048: whether a body part is a section or a table. |
| `ArticleBodyPart` in `src/article/body.rs` | Ticket 0048: a body section's title or table's label, and its kind. |
| `ArticleBodyContext` in `src/article/body.rs` | Ticket 0048: the headings above body text and a table's caption and column headings. |
| `ArticleBodyExcerpt` in `src/article/body.rs` | Ticket 0048: a run of body text with the titles of the sections that hold it. |
| `SupplementSheet` in `src/article/files.rs` | Ticket 0048: one supplementary spreadsheet sheet's name and last row number. |
| `SupplementSheetRow` in `src/article/files.rs` | Ticket 0048: one supplementary spreadsheet row's number and cells. |
| `PublisherRecord` in `src/variant/statement/record.rs` | Ticket 0041: a publisher's own entry: its identifier, issuing authority and link, as CIViC profiles, variants and claims carry it. |
| `CivicProfile` in `src/variant/statement/civic.rs` | Ticket 0041: a CIViC molecular profile with its name, raw expression, subject, complex flag and every member variant, without its claims. |
| `CivicProfileName` in `src/variant/statement/civic.rs` | Ticket 0041: a CIViC profile named by its identifier, name and complex flag only. |
| `CivicMember` in `src/variant/statement/civic.rs` | Ticket 0041: one CIViC variant in a profile, with its feature, feature type, HGVS descriptions, subject and stated reference build. |
| `CivicStatement` in `src/variant/statement/civic.rs` | Ticket 0041: one CIViC evidence item or assertion: its common statement or CIViC facts, identifier, type, status, direction, significance, AMP level and therapy relationship. Ticket 0061 adds `references`, every source CIViC cites with its system and original ID. Ticket 0112 stores `Statement` directly in `statement` and types `direction` and `therapy_interaction_type`. Ticket 0119 adds optional `rating`, `flagged` and `description`. |
| `CivicNativeClaim` in `src/variant/statement/civic.rs` | Ticket 0041: a CIViC claim's facts when no common statement holds them; its disease is a `DiseaseConcept`. |
| `CivicTherapy` in `src/variant/statement/civic.rs` | Ticket 0041: one therapy a CIViC claim names, with an optional numeric CIViC identifier. |
| `CivicStatus` in `src/variant/statement/civic.rs` | Ticket 0041: CIViC's curation status; a status added later is kept as published. |
| `CivicKind` in `src/variant/statement/civic.rs` | Ticket 0041: CIViC's evidence or assertion type; a type added later is kept as published. |
| `CivicDirection` in `src/variant/statement/civic.rs` | Ticket 0112: CIViC's evidence or assertion direction; a direction added later is kept as published. |
| `CivicSignificance` in `src/variant/statement/civic.rs` | Ticket 0041: CIViC's significance; a value added later is kept as published. |
| `CivicTherapyInteractionType` in `src/variant/statement/civic.rs` | Ticket 0112: CIViC's relationship between therapies; a type added later is kept as published. |
| `CivicFeatureType` in `src/variant/statement/civic.rs` | Ticket 0041: the kind of feature a CIViC variant is on; a kind added later is kept as published. |
| `CuratedVariant` in `src/variant/statement/curated.rs` | Ticket 0041: a curated knowledge base's entry for one variant: resolved gene and alteration, data release and curation flags (shape only, no publisher data). |
| `CuratedImplication` in `src/variant/statement/curated.rs` | Ticket 0041: a therapeutic, diagnostic or prognostic implication a knowledge base states for an alteration group in a tumor type (shape only). |
| `TextCitation` in `src/variant/statement/curated.rs` | Ticket 0041: a citation given as text and a link rather than a PubMed identifier. |
| `DrugConcept` in `src/variant/statement/curated.rs` | Ticket 0041: a drug whose label and identifier are supplied independently. |
| `AlphaGenomeOntology` in `src/variant/alphagenome.rs` | Ticket 0042: an ontology term as AlphaGenome identifies it, with any vocabulary number outside the list kept as sent. |
| `AlphaGenomeBiosample` in `src/variant/alphagenome.rs` | Ticket 0042: the biosample AlphaGenome names for a track. |
| `AlphaGenomeTrack` in `src/variant/alphagenome.rs` | Ticket 0042: AlphaGenome's description of one output track; a strand or endedness number outside the list is kept, never dropping the track. |
| `AlphaGenomeGene` in `src/variant/alphagenome.rs` | Ticket 0042: AlphaGenome's description of the gene for one score tensor row. |
| `AlphaGenomeValue` in `src/variant/alphagenome.rs` | Ticket 0042: one AlphaGenome score with its tensor place, track and gene. |
| `AlphaGenomeScalar` in `src/variant/alphagenome.rs` | Ticket 0042: one AlphaGenome scalar: a finite number, or the named kind of a nonfinite value. |
| `AlphaGenomeStrand` in `src/variant/alphagenome/vocabulary.rs` | Ticket 0042: AlphaGenome's strand vocabulary. |
| `AlphaGenomeOntologyType` in `src/variant/alphagenome/vocabulary.rs` | Ticket 0042: AlphaGenome's ontology vocabulary. |
| `AlphaGenomeBiosampleType` in `src/variant/alphagenome/vocabulary.rs` | Ticket 0042: AlphaGenome's biosample category vocabulary. |
| `AlphaGenomeEndedness` in `src/variant/alphagenome/vocabulary.rs` | Ticket 0042: AlphaGenome's sequencing endedness vocabulary. |
| `AlphaGenomeDataType` in `src/variant/alphagenome/vocabulary.rs` | Ticket 0042: how AlphaGenome stores a score tensor's scalars. |
| `AlphaGenomeNonfiniteKind` in `src/variant/alphagenome/vocabulary.rs` | Ticket 0042: the kind of a nonfinite scalar. |
| `CosmicRecord` in `src/variant/cosmic.rs` | Ticket 0042: the shape of a COSMIC record as an aggregator carries it, with its GRCh37 interval; no COSMIC data. |
| `HotspotRecord` in `src/variant/hotspot.rs` | Ticket 0042: tumor counts Cancer Hotspots reports for one gene, transcript and residue. |
| `HotspotAlternate` in `src/variant/hotspot.rs` | Ticket 0042: one alternate amino acid at a hotspot residue and its count. |
| `PredictorContext` in `src/variant/predictor.rs` | Ticket 0042: the values a source gives under one context field path, unaligned. |
| `VariantTranscript` in `src/variant/transcript_annotation.rs` | Ticket 0042: one transcript with the coding and protein notation an annotation component pairs with it. |
| `VariantAssertion` in `src/variant/statement/assertion.rs` | Ticket 0040: One ClinVar or ClinGen assertion row at its native record and domain boundary, with its statement, unmapped conclusion or detail. |
| `UnmappedAssertion` in `src/variant/statement/assertion.rs` | Ticket 0040: A publisher conclusion and provenance kept when the statement form cannot carry its category. |
| `ClinvarIncluded` in `src/variant/statement/assertion.rs` | Ticket 0040: A ClinVar record with no direct submissions and the VCV records that include it. |
| `ClinvarVariationTitle` in `src/variant/statement/assertion.rs` | Ticket 0049: ClinVar's own title for a variation record. |
| `ClinvarSummaryClassification` in `src/variant/statement/assertion.rs` | Ticket 0075 adds optional classifications alongside the ClinVar title, each with its own review and evaluation date. |
| `ProteinIsoformTranscript` in `src/protein/transcript.rs` | Ticket 0075 adds optional transcript references to each isoform, with the database and any paired protein ID. |
| `ProteinDiseaseComment` in `src/protein/disease.rs` | Ticket 0075 keeps a UniProt disease comment and its molecule, including comments consisting only of notes. |
| `ProteinDisease` in `src/protein/disease.rs` | Ticket 0075 preserves the named condition and its UniProt and external identifiers. |
| `ProteinDiseaseNote` in `src/protein/disease.rs` | Ticket 0075 keeps each note with the evidence for its wording. |
| `ProteinEvidence` in `src/protein/disease.rs` | Ticket 0075 preserves an evidence code and its source reference. |
| `AssertionKind` in `src/variant/statement/assertion.rs` | Ticket 0040: The record scope of an assertion row: VCV, RCV, SCV or evidence-repository document. |
| `AssertionDetail` in `src/variant/statement/assertion_detail.rs` | Ticket 0040: Publisher detail of an assertion that the statement cannot hold. Ticket 0061 replaces `origins` with `observations` (repeats kept) and `citations` with `references` (role, system, original ID); `supporting_pmids` projects the statement's PubMed list. |
| `AssertionCondition` in `src/variant/statement/assertion_detail.rs` | Ticket 0040: A named condition with optional database, accession, identifier and label. |
| `AssertionConditionRelationship` in `src/variant/statement/assertion_detail.rs` | Ticket 0040: A trait relationship the publisher states, with the conditions on each side. |
| `AssertionDocument` in `src/variant/statement/assertion_detail.rs` | Ticket 0040: Facts of a ClinGen Evidence Repository interpretation document. |
| `AssertionAssessment` in `src/variant/statement/assertion_detail.rs` | Ticket 0040: One criterion assessment in an evidence-repository document. |
| `DrugFdaApplication` in `src/drug/regulatory/fda.rs` | Ticket 0053: one Drugs@FDA application's shared brand, products, latest submission and original approval, as a search row summarizes it. |
| `DrugFdaLetterReference` in `src/drug/regulatory/fda.rs` | Ticket 0053: the document identifier and address of the FDA letter a submission links, each when supplied. |
| `DrugSafetySignalReport` in `src/drug/regulatory/notices.rs` | Ticket 0053: FDA's own caution on what a listing in its quarterly potential-signal reports means. |
| `DrugLabelTableContext` in `src/drug/label.rs` | Ticket 0053: the column headings and caption of the label table a matching row sits in. |
| `SourceReleaseDate` in `src/source_release.rs` | Ticket 0053: a release date or month exactly as the publisher writes it; an unfamiliar form is kept as text. |
| `SourceReleaseVersion` in `src/source_release.rs` | Ticket 0053: a release version a publisher or registry states, as checked text. |
| `SourceTimestampValue` in `src/source_timestamp.rs` | Ticket 0053: checked RFC 3339 publisher text kept with its offset and precision. |
| `SourceLocalTimestampValue` in `src/source_timestamp.rs` | Ticket 0053: checked publisher calendar and clock text that states no timezone. |
| `DeviceProductCodeCount` in `src/diagnostic/device.rs` | Ticket 0053: one FDA product code and its 510(k) record count from an openFDA count reply. |
| `PgxPhenotype` in `src/pgx/cpic.rs` | Ticket 0053: a phenotype as CPIC words it for one gene, kept as text. |
| `TrialDocumentCover` in `src/trial_publications.rs` | Ticket 0053: the version a posted trial document prints on its cover, beside its `TrialDocument`. |
| `AuthorList` in `src/author/records.rs` | Ticket 0053: the author names one paper's citation record states, in source order. |
| `HgvsNormalization` in `src/variant/normalization.rs` | Ticket 0053: one normalization service's normalized and corrected HGVS, mapping and version rows, resolved description and transcript fits. |
| `HgvsNormalizationField` in `src/variant/normalization.rs` | Ticket 0053: one mapping or version row: the provider's field name or assembly label and its unchanged text. |
| `HgvsTranscriptFit` in `src/variant/normalization.rs` | Ticket 0053: one transcript where VariantValidator found the given reference base, with its genomic description. |
| `HgvsNormalizationMessage` in `src/variant/normalization.rs` | Ticket 0055: the unchanged body of one message a normalization service returns; its category and code stay with the consumer. |
| `DrugLabelWording` in `src/drug/label.rs` | Ticket 0056: wording from a drug label section as printed: a slice of the section, or the words around a match. |
| `DrugSafetyCommunicationText` in `src/drug/regulatory/notices.rs` | Ticket 0056: an FDA Drug Safety Communication page's text as FDA wrote it, as checked text. |
| `DocumentText` in `src/source_text_value.rs` | Ticket 0056: text read from a published document such as a PDF, verbatim: the whole text or a passage. |
| `PmaApprovalOrderText` in `src/diagnostic/regulatory.rs` | Ticket 0056: all or part of a premarket approval record's approval order statement, unmodified. |
| `NciTrialText` in `src/trial_nci.rs` | Ticket 0056: all or part of a text field NCI's trial registry publishes, whitespace included. |
| `OncokbText` in `src/gene/oncokb.rs` | Ticket 0056: all or part of a narrative text field in an OncoKB reply (shape only, no OncoKB data). |
| `SupplementUrl` in `src/article/files.rs` | Ticket 0056: a supplementary file's address as an archive's file list gives it; `SupplementFile` gains it as an optional `url`. |
| `SupplementCellText` in `src/article/files.rs` | Ticket 0056: all or part of one supplementary file cell's text, as the file holds it. |
| `GeneMatch` in `src/gene/model.rs` | Ticket 0056: how a gene input matched a source's record (`MatchKind`) and the record's text that matched. |
| `VariantComponentNote` in `src/variant/predictor.rs` | Ticket 0056: an aggregator's caveat about one component's snapshot, as checked text. |
| `ReferenceAssembly` in `src/reference.rs` | Ticket 0058: a reference assembly as a publisher names it (GRCh38, GRCh37, NCBI36 known); any other name is kept unchanged. `Representation` gains it as an optional `assembly`; `Build` does not change. |
| `RepresentationError` in `src/variant/model.rs` | Ticket 0062: `Representation::new` refused a build that disagrees with a GRCh37, GRCh38 or NCBI36 stated assembly (`representation.build.mismatch`). |
| `Stated` in `src/stated.rs` | Ticket 0093, frozen: a part a source may leave out, written as not stated or as what the source states, with no default. |
| `PanelVersion` in `src/panel/mod.rs` | Ticket 0093, frozen: one version of a test panel, with its laboratory, dates, samples, source document and targets. |
| `PanelUse` in `src/panel/mod.rs` | Ticket 0093, frozen: the dates a panel version was in use, never ending before they start. |
| `PanelEnd` in `src/panel/mod.rs` | Ticket 0093, frozen: a panel version is still in use, or left use on a date. |
| `PanelSource` in `src/panel/mod.rs` | Ticket 0093, growable: the document a panel's list came from, and when the list was checked against it. |
| `PanelSample` in `src/panel/mod.rs` | Ticket 0093, extension point: what a panel runs on and what a result on it speaks for, with another sample held under its own name. |
| `PanelTargets` in `src/panel/mod.rs` | Ticket 0093, frozen: the listed targets, that the panel has no fixed list, or that the source gives none. |
| `PanelTarget` in `src/panel/target.rs` | Ticket 0093, frozen: one kind of change on one subject, with its method and detection limit, refused when they do not fit together. |
| `PanelChange` in `src/panel/target.rs` | Ticket 0093, extension point: the kind of change looked for, with each class of small change, copy gain, amplification, copy loss and an unstated direction apart, and another kind held in the source's words. Ticket 0098: which kinds include or touch each other. |
| `PanelMethod` in `src/panel/target.rs` | Ticket 0093, extension point: how a target is read. |
| `PanelStain` in `src/panel/target.rs` | Ticket 0093, growable: a stain, with its antibody's clone. |
| `PanelSubject` in `src/panel/subject.rs` | Ticket 0093, extension point: what a target is on. |
| `PanelGene` in `src/panel/subject.rs` | Ticket 0093, growable: a gene, with how much of it is read. |
| `PanelExtent` in `src/panel/subject.rs` | Ticket 0093, extension point: the whole gene, its coding exons, with or without the splice sites beside them, or a part the source does not name. |
| `PanelStretch` in `src/panel/subject.rs` | Ticket 0093, frozen: a run of a gene's exons, introns or codons, with their transcript when stated. `Region` and `TranscriptRegion` need a total that panel documents may not give. |
| `PanelExactChange` in `src/panel/exact.rs` | Ticket 0093, growable: one exact change, with the transcript it is numbered along when stated. |
| `PanelAlteration` in `src/panel/exact.rs` | Ticket 0093, frozen: the change itself, held as an `Alteration` and written as its canonical text. Unknown, ambiguous and broad names are refused. |
| `PanelGenePart` in `src/panel/subject.rs` | Ticket 0093, growable: a named part of a gene that is no exon. |
| `PanelPart` in `src/panel/subject.rs` | Ticket 0093, extension point: which part that is, such as the promoter. |
| `PanelRearrangedGene` in `src/panel/subject.rs` | Ticket 0093, growable: a gene rearranged with any partner, or a definite pair. `Fusion` holds every reading of a written name instead. |
| `PanelPartner` in `src/panel/subject.rs` | Ticket 0093, frozen: any gene, or one named gene. |
| `PanelBands` in `src/panel/subject.rs` | Ticket 0093, frozen: a stretch of one chromosome in ISCN's chromosome, arm and band values. |
| `PanelProtein` in `src/panel/subject.rs` | Ticket 0093, growable: a protein, with its accession when stated. |
| `PanelScore` in `src/panel/subject.rs` | Ticket 0093, extension point: a score for the whole sample. |
| `AssertionObservation` in `src/variant/statement/assertion_detail.rs` | Ticket 0061: one observation a publisher lists for an assertion: origin, species, affected status and collection method, each as written. |
| `SourceReference` in `src/variant/statement/assertion_detail.rs` | Ticket 0061: one reference a publisher gives for an assertion: role, method label when grouped, identifier system, the publisher's name for another system, and the original ID. |
| `SourceReferenceRole` in `src/variant/statement/assertion_detail.rs` | Ticket 0061: classification support or method; a method reference is never support. |
| `SourceReferenceSystem` in `src/variant/statement/assertion_detail.rs` | Ticket 0061: PubMed, DOI, Bookshelf or other. |
| `TranscriptReferenceError` in `src/protein_site.rs` | Ticket 0064: a transcript spelling named no transcript accession (`transcript.reference.invalid`). |
| `safe_integer` in `src/safe_integer.rs` | Ticket 0065: one rule for every published integer: within JavaScript's safe range, stated by every schema and enforced by every reader. |
| `MAX` in `src/safe_integer.rs` | Ticket 0065: the safe bound, 2^53 - 1 (9007199254740991). |
| `REFUSAL` in `src/safe_integer.rs` | Ticket 0065: the refusal code `integer.safe_range.exceeded`. |
| `SafeInteger` in `src/safe_integer.rs` | Ticket 0065: a value whose integers lie within the safe range; `SourceIdentifier<T>` requires it, and every 64-bit record field reads through it. `Decimal.digits` is published as canonical decimal text. |
| `UncheckedNotation` in `src/variant/model.rs` | Ticket 0058: a published sequence notation kept exactly as written that did not pass the `Expression` check; it is never an `Expression`. |
| `PublisherDate` in `src/publisher_date.rs` | Ticket 0059: a publisher's date, the checked `PartialDate` when its text reads as one, otherwise the text kept unchanged as `{"kind":"source_text","value":...}`. Every record field that held a `PartialDate` publisher date holds it; a readable date keeps its JSON. `ReportDate` is now an alias of it, so adverse-event readable dates serialise as plain date strings. |
| `UncheckedRepresentation` in `src/variant/model.rs` | Ticket 0058: one source's unchecked notation and stated assembly; `Variant` gains them as `unchecked_representations`. |
| `fusion` in `src/fusion.rs` | Ticket 0080 adds a separate reader for names the caller knows describe a gene fusion. |
| `parse` in `src/fusion.rs` | Read one explicit pair or every valid hyphen split in written order. |
| `Fusion` in `src/fusion.rs` | Keep the candidate pairs and unread suffix. A caller's predicate can identify a unique known pair. |
| `Separator` in `src/fusion.rs` | Distinguish a double colon from a hyphen. |
| `FusionCode` in `src/fusion.rs` | Distinguish a missing separator, invalid partners and extra double colons. |
| `SO_CODE` in `src/fusion.rs` | Sequence Ontology identifies gene fusion as `SO:0001565`. |
| `Vocabulary` in `src/vocabulary.rs` | Ticket 0097, frozen: a checked set of terms that answers what is above, under and apart from each. Ticket 0099: which terms some words mean. |
| `VocabularyTerm` in `src/vocabulary.rs` | Ticket 0097, growable: one term as a consumer lists it, with the ids right above it and those apart from it. Ticket 0099: and its other names. |
| `VocabularyRefusal` in `src/vocabulary.rs` | Ticket 0097, frozen: why a list of terms is no vocabulary, as a stable code and the place of the term at fault. |
| `Segment` in `src/alteration/event.rs` | Ticket 0100, frozen: an antigen-receptor gene segment (`V`, `D`, `J` or `C`) stated in parentheses before a gene event. |
| `ChromosomeArm` in `src/id/gene.rs` | Ticket 0085, frozen: a whole nuclear chromosome arm (reference `Chromosome` 1–22, X, Y and `iscn::Arm`), written as `5q` or `Xp`, with containment over `Cytoband`. |
| `ClinGenSop` in `src/disease/curation.rs` | Ticket 0106, frozen: checked ClinGen gene-disease clinical validity standard operating procedure version (`SOP` followed by a positive whole number). |
| `GenccClassificationCode` in `src/coding/vocab.rs` | Ticket 0106, extension point: GenCC's eight active gene-disease clinical validity classification codes (`GENCC:100001` to `GENCC:100006`, `GENCC:100008`, `GENCC:100009`). |
| `NoCountReason` in `src/variant/population.rs` | Ticket 0108, frozen: why a `PopulationFrequency` record carries no allele count (`kind_not_in_data_set`, `not_covered`, `not_in_data_set`). |
| `is_delins` in `src/sequence.rs` | Ticket 0108: whether trimming equal flanks via `trim_flanks` leaves bases on both sides and not one on each. |
| `Program` in `src/annotation.rs` | Ticket 0107, growable: a program's name and version when a record was computed rather than attributed to a publisher. |
| `ProteinState` in `src/annotation.rs` | Ticket 0107, frozen: whether a program predicted a protein change (`known`), could not determine it (`unknown`), had none to name (`absent`), or refused with its own code (`refused`). |
| `UniprotFeatureTypeCode` in `src/coding/vocab.rs` | Ticket 0114, extension point: UniProtKB's 36 `featureType/@type` values from `uniprot.xsd`. |
| `ClinvarImpactAssertionType` in `src/clinvar_value.rs` | Ticket 0116: ClinVar somatic clinical impact assertion type (`therapeutic`, `diagnostic`, `prognostic`); any unlisted word is kept unchanged in `Unknown(SourceText)`. |
| `ClinvarImpactSignificance` in `src/clinvar_value.rs` | Ticket 0116: ClinVar somatic clinical impact significance (`sensitivity_response`, `resistance`, `reduced_sensitivity`, `supports_diagnosis`, `excludes_diagnosis`, `better_outcome`, `poor_outcome`); `from_source_label` maps XML spellings and keeps any unlisted word in `Unknown(SourceText)`. |
| `ClinvarClinicalImpact` in `src/clinvar_value.rs` | Ticket 0116: checked ClinVar somatic clinical impact pair (`assertion_type` and optional `significance`), refusing a pair only when both words are known and do not belong together; replaces `impact_assertion_type` and `impact_clinical_significance` on `AssertionDetail`. |
| `ClinvarClassificationTermCode` in `src/coding/vocab.rs` | Ticket 0118, extension point: the 19 ClinVar-specific single classification terms outside the four guideline vocabularies (`clinvar_classification` on `FrameworkCode`), with ASCII case-insensitive `from_source_label`. |
| `CivicRating` in `src/civic_rating.rs` | Ticket 0119, frozen: checked CIViC curator star rating (`u8` constrained to `1..=5`, refusing `0` and `> 5` with `civic.rating.range`). |
| `CivicVariantOriginCode` in `src/coding/vocab.rs` | Ticket 0121, extension point: CIViC's seven variant origin codes (`civic_variant_origin` on `FrameworkCode`), with `from_source_label` reading GraphQL and nightly TSV spellings. |
| `AcmgAmp2015CriterionCode` in `src/coding/vocab.rs` | Ticket 0120, extension point: the 28 evidence criterion codes of the 2015 ACMG/AMP guidelines (`acmg_amp_2015_criterion` on `FrameworkCode`). |
| `EvidenceStrength` in `src/variant/statement/criterion.rs` | Ticket 0120: the five ACMG/AMP strengths a rule can be applied at; any other word is kept unchanged in `Unknown(SourceText)`. |
| `AppliedCriterion` in `src/variant/statement/criterion.rs` | Ticket 0120: a rule with the strength the publisher changed, replacing plain text in the criteria lists of `Statement` and `AssertionDetail`. Refuses an empty part and a strength known to contradict its rule; `parse_clingen` reads the Evidence Repository's spelling. |

## Approved author namespace removal

The PM's 2026-11-01 ruling removes the `semanticscholar:` alias from `AuthorId`. Only `semantic-scholar:` identifies that provider. The AuthorId pattern loses the alternate namespace and its schema description loses the obsolete acceptance clause; every reachable copy changes identically. This is one alias removal. Other existing schema roots, names and identities stay unchanged except where they embed this AuthorId definition.

## Approved API removals

Ticket 0109 removes `TranscriptRegion` and `TranscriptRegionKind` from `src/transcript_region.rs`. `Region` carries numbered exons and introns with optional `bases_to_start` and `bases_to_end`, and transcript flanks use Sequence Ontology terms (`SO:0001631`, `SO:0001632`) or consumer-internal values.

Winnow 1.0.4 declares only `ascii` and `alloc`, with defaults off. The resolved `parser` feature comes from `ascii`; `std` stays disabled. The feature declaration changes no parser API or wire contract.

### Exported macro feature ownership

Every exported macro family uses BioData-selected helpers for serde and schema. `wire_enum!` preserves closed-vocabulary errors and described schemas; `native_enum!` preserves unknown publisher values. Featureless callers use a renamed dependency and instantiate `text_value!`, both forms of `wire_enum!`, `canonical_enum!`, `native_enum!`, `checked_id!` and `text!`, exercising their hidden helpers in all three dependency feature modes.

### Frozen additive operations

The shared values retain the additive operations present in the frozen API without changing their stored representation, constructors, existing parsers or serialized values. Scalar hashes follow existing equality, including `AccessionBase`'s versionless key. `Position1` converts through its existing checked constructor and keeps `CoordinateError`. `Expression` exposes its optional syntax version by borrow.

`Build`, `Strand`, `ManeStatus`, `ExpressionSyntax`, `RefSeqPrefix` and `EnsemblFeature` retain canonical value lists, conversions, ordering and hashing. Existing `Build::FromStr` keeps its typed error. The two prefix enums keep their current standalone snake-case serialization; their newly restored deserialization accepts only that wire form. Their newly restored `FromStr` accepts only canonical prefix text. These contexts stay distinct; no compatibility alias is added and no existing parser or output changes.

The eight closed coding enums retain their frozen wire-vocabulary operations; the actual open `native_enum!` family keeps its existing unknown-value representation and operations. `AminoAcids` and `UniProtIsoform` retain frozen additive text/ordering/hash operations while their existing constructors and typed conversion errors remain unchanged. Removed borrowed-text accessors on compact values and merged ClinVar type names remain deliberate consumer adaptations.

### Closed choice schema shape

`Category` and `RegionKind` use a plain string `enum`, replacing their derived `oneOf` of string `const` branches. Values and order stay unchanged. Each branch's description moves, unchanged and in the same order, to `x-enum-descriptions`, the existing vocabulary metadata convention. Root descriptions, titles, schema identities, serde behavior and parsing stay unchanged. The schema transform applies only to these two types. The exported-root guard rejects this malformed choice shape anywhere, including embedded definitions.

| Exported root | Approved changed schema nodes |
| --- | --- |
| `Category` | `/schema` |
| `RegionKind` | `/schema` |
| `Region` | `/schema/$defs/RegionKind` |
| `PopulationFrequency` | `/schema/$defs/Category`, `/schema/$defs/RegionKind` |
| `PredictorScore` | `/schema/$defs/Category`, `/schema/$defs/RegionKind` |
| `Statement` | `/schema/$defs/Category`, `/schema/$defs/RegionKind` |
| `Subject` | `/schema/$defs/Category`, `/schema/$defs/RegionKind` |
| `VariantRef` | `/schema/$defs/Category`, `/schema/$defs/RegionKind` |

The comparator permits exactly this metadata-preserving shape rewrite at those nodes, beside the approved AuthorId pattern and description removal. Every other schema byte and identity remains fixed.

### Object helper input boundary

Validated object values refuse positional JSON arrays before deserializing their fields. A shared generic serde map visitor delegates to each existing derived helper and validating conversion. Existing field validation, error codes, serialized output and schemas stay unchanged. Arrays inside object fields remain permitted.

The struct-helper values are `Span0`, `Bound`, `UncertainSpan0`, `GeneRef`, `Mane`, `TranscriptConsequence`, `Region`, `ProteinSite`, `TrialCoordinates`, `Allele`, `DrugTargetRelation`, `DrugInteractionClaim`, `SourceGeneRef`, `Expression`, `PopulationFrequency`, `ScientificPValue` and `ProfileExpression`. `Subject` applies the same boundary before its untagged gene and region wire helpers. `VariantRef`'s internally tagged helper already requires an object. Primitive text, numeric and collection values keep their own input shapes. The exported value macros deserialize primitive strings or enum names; their schema-only helper structs do not deserialize values.

The adjacently tagged enums `FrameworkCode`, `PathwayId`, `GtrTestRelation` and `DiagnosticRecord` also refuse positional arrays, which serde's generated helper previously accepted. Each enum and its private deserialization helper share one variant declaration. Their cases, serialized object fields and schemas stay unchanged. Plain directly derived public records retain their existing serde behavior. Non-human-readable deserializers retain the original helper path.


### Transcript string schema unions

`TranscriptReference` and `TranscriptId` serialize one JSON string. Their schemas use one string pattern alternating the exact `Accession` and `AccessionBase` patterns, in that order. The description names both forms. Schema identities, parsing and serialized values stay unchanged. The old `anyOf` branches and component definitions that become unreferenced disappear. Other component definitions remain unchanged. Ticket 0064 makes both opaque values over one checked form: a spelling has one state, an LRG transcript is always a base, and a chromosome, genomic, gene or protein accession is refused (`TranscriptReferenceError`, `transcript.reference.invalid`); the shared pattern names only the transcript forms the reader accepts.

The affected roots are `TranscriptReference` and `TranscriptId` at `/schema`; `ProteinSite`, `PopulationFrequency`, `Statement`, `Subject` and `VariantRef` at `/schema/$defs/TranscriptReference`; and `PredictorScore` at both `/schema/$defs/TranscriptReference` and `/schema/$defs/TranscriptId`. The comparator constructs exactly these rewrites from the frozen component patterns and permits only their exact field deltas and newly unreferenced `Accession`/`AccessionBase` definition removals. The exported-root guard rejects every `anyOf` or `oneOf` whose branches resolve to strings, including local references and nested string unions. Nullable or mixed-type unions remain valid.


### Subject level union

`Subject` emits one `oneOf` discriminated by the required `level` string constant. Its existing `VariantRef` branches are copied byte-identically and in the same order from their canonical generated definition. Gene and region branches reuse their existing object definitions with only `level` replaced by the corresponding direct string constant. Existing payload definitions stay unchanged and registered. The wire helpers, serde behavior, parsing, schema identity and public operations do not change.

Only `Subject` at `/schema` and its `Statement` embedding at `/schema/$defs/Subject` replace the old `anyOf` with this exact `oneOf`. The comparator constructs that exact replacement from frozen payload definitions. The exported-root guard rejects nonnullable untagged unions wrapping tagged unions, including references; ordinary nullable wrappers and field-presence constraints such as `Bound` and `DrugTargetRelation` remain unchanged.
