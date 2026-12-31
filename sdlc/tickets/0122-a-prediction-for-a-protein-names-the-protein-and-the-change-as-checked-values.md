# 0122 — A prediction for a protein names the protein and the change as checked values

Status: COMPLETE.
Landed: e03e422d7d0e406724106b921d8309998ee63aad

## Problem

`PredictorScore` (`crates/biodata/src/variant/predictor.rs`) carries optional `gene` and `transcript` qualifiers but has no `protein` field, so consumers publishing AlphaMissense scores—such as `Q8NH21` (`V2L`, score `0.2937`) or `P51587` (`BRCA2` `R2336H`)—must drop the UniProt accession. Meanwhile `VariantRef::Protein` (`variant/statement/reference.rs`) accepts only an accession-qualified `hgvs: Option<HgvsText>` (requiring a RefSeq, Ensembl or LRG accession) or an unchecked `label: Option<Text>`, and `hgvs::ProteinChange` (`hgvs/protein.rs`) derives only `Serialize`, forcing bare protein changes like `V2L` or `R2336H` into plain `label`.

## Wanted

- Add optional `pub protein: Option<UniProtIsoform>` to `PredictorScore` (`variant/predictor.rs`), omitted when `None`, reusing `UniProtIsoform` (`uniprot_feature.rs`, which checks 6- and 10-character UniProtKB accessions and optional `-isoform` suffixes).
- Implement validated `Deserialize` on `hgvs::ProteinChange`, `hgvs::ProteinSite`, `hgvs::ProteinRange`, `hgvs::Extension`, `hgvs::Distance` (`hgvs/protein.rs`) and `Residue` (`residue.rs`), enforcing parser invariants (refusing `from == to` substitution, reversed `ProteinRange`, invalid stop positions, and `frameshift` with `to == Ter` or `stop == 1`), plus `hgvs::ProteinChange::parse(&str)` reading bare changes (`"R2336H"`, `"V2L"`, `"Arg2336His"`, `"p.Arg2336His"`).
- Add optional `change: Option<hgvs::ProteinChange>` to `ProteinRef` inside `VariantRef` (`variant/statement/reference.rs`), with `VariantRef::protein_change(gene, change, label: Option<Text>)` and `VariantRef::protein_change_value(&self) -> Option<&hgvs::ProteinChange>`.
- Enforce invariants on `VariantRef::Protein`: require at least one of `hgvs`, `change` or `label`, and refuse setting both `hgvs` and `change` together (one way to state the change, preventing contradictions).

## Proof

- Fails first: `PredictorScore` with `protein: Some("P51587".parse()?)`, `Some("A0A024R1R8".parse()?)` or `Some("P51587-2".parse()?)` and subject `VariantRef::protein_change` for `R2336H` (`{"level":"protein","gene":{"label":"BRCA2"},"change":{"substitution":{"site":{"residue":"Arg","position":2336},"to":"His"}}}`) round-trips cleanly through JSON; `hgvs::ProteinChange::parse("V2L")` and `"R2336H"` parse and deserialize back to equal values.
- Fails first: invalid UniProt strings (`"NP_000050.3"`, `"P51587-0"`) fail with `id.uniprot_isoform.invalid`; `hgvs::ProteinChange` JSON refuses `Arg2336Arg` and reversed `ProteinRange`; `VariantRef::Protein` refuses both `hgvs` and `change` set together, and refuses all three of `hgvs`, `change` and `label` absent.
- Unchanged: existing `PredictorScore` without `"protein"` (e.g. REVEL, or `AlphaMissense_isoforms_hg38.tsv.gz`), existing `VariantRef::Protein` with `hgvs` or `label`, all other `VariantRef` levels, and `biodata.hgvs-protein-change/1` JSON output stay byte-for-byte identical.

## Type review

1. **Does BioData have it already?** Both value types already exist—`UniProtIsoform` (`uniprot_feature.rs`, used on `UniProtFeature` and `ProteinDomainMatch`) and `hgvs::ProteinChange` (`hgvs/protein.rs`, `biodata.hgvs-protein-change/1`)—but `PredictorScore` lacks `protein`, `VariantRef::Protein` lacks `change`, and `hgvs::ProteinChange` lacks `Deserialize`.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 ([Variant](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-variant.html)) holds `amino-acid-change` (`p.` HGVS) as a component and has no in-silico predictor score profile; mCODE 4.0.0 inherits it. GA4GH VA-Spec 1.1.0 has no dedicated UniProt predictor qualifier. HGVS 21.1 ([Protein substitution](https://hgvs-nomenclature.org/21.1.3/recommendations/protein/substitution/)) defines the syntax `hgvs::ProteinChange` parses and formats (`Arg2336His`, or `R2336H` via `{:#}`). AlphaMissense ([`README.pdf`](https://storage.googleapis.com/dm_alphamissense/README.pdf), 2024-03-13, CC BY 4.0) defines `uniprot_id` alongside `transcript_id` and `protein_variant` (`<Ref><Pos><Alt>` without a RefSeq/Ensembl accession).
3. **Which real file or consumer needs it?** Two consumers publishing AlphaMissense canonical predictions (`AlphaMissense_hg19.tsv.gz`, `AlphaMissense_hg38.tsv.gz`, `AlphaMissense_aa_substitutions.tsv.gz`; documented examples `Q8NH21` `V2L` `0.2937` and `A0A024R1R8` `M1A` `0.4673` in `README.pdf`, 2024-03-13; data not downloaded) and protein-level assertions.
4. **Which fields are optional, and what does empty mean?** `PredictorScore.protein` is optional (`None` = not stated, e.g. `AlphaMissense_isoforms_hg38.tsv.gz` or genomic predictors like REVEL); on `VariantRef::Protein`, `hgvs`, `change` and `label` are each optional, at least one is required, and `hgvs`/`change` are mutually exclusive. Neither field is a closed word list: `UniProtIsoform` checks accession syntax (covering future accessions), and any protein-change notation a publisher adds tomorrow that `hgvs::ProteinChange` cannot parse stays verbatim in `VariantRef::Protein.label` instead of vanishing as absent.
5. **Who has to change when it changes?** An older non-Rust JSON reader of `biodata.variant-ref/3` dropping `"change"` when `"label"` is omitted loses the variant's identity; therefore these rise by one, each at most once above `schemas/pins.json`: `variant-ref/3` to `/4`, `subject/3` to `/4`, `statement/9` to `/10`, `predictor-score/3` to `/4`, `population-frequency/10` to `/11`, `gnomad-counts/3` to `/4`, `gnomad-population/3` to `/4`, `cohort-observation/3` to `/4`, `civic-profile/3` to `/4`, `civic-member/3` to `/4`, `curated-implication/3` to `/4`. Already above the last joint move and not rising again: `variant-assertion/5`, `civic-statement/5`. `statement` and `curated-implication` rise in `0120` too; whichever lands first raises them, the other doesn't. `biodata.hgvs-protein-change/1` keeps its number.

Type review: yes, by BioData's PM, December 30, 2026. Both values exist already; the change stands in one place only, either in the full name or by itself.

## Where this stands

- What changes: a protein change can be read back from its own JSON and from bare text, `VariantRef` can hold it as a checked value, and `PredictorScore` can name the UniProt entry or isoform.
- What gets deleted: nothing.
- What will prove it: every kind of protein change, generated and written out, reads back to the same value exactly when the HGVS reader takes its name; the documented AlphaMissense examples; and the unchanged JSON of everything that has no new field.
- Done: all four points under Wanted. `crates/biodata/tests/protein_change.rs` failed before the change and passes after it.
- Two everyday forms that strict HGVS refuses are read back too, because the alteration reader can write them: a frameshift that starts at a stop (`Ter394fs`), and an extension at the start with a new residue (`Met1Valext-5`).
- `VariantRef::protein_change` returns a `Result`, because the public fields of `ProteinChange` let a caller build a change such as `Arg2336Arg`.
- `ProteinChange::parse` refuses the parentheses of a predicted change, because the change alone cannot say that it is predicted.
- Open: `peptide::difference` and `peptide::replacement` can give a deletion-insertion whose range ends at the stop, such as `Ala2_Ter4delinsGlyTer`. The HGVS reader refuses that name, so its JSON is refused as well.
