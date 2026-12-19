# BioData

BioData is a free, open-source Rust library of biomedical identifiers, typed values, and records, with parsers and JSON schemas. It includes identifiers, coordinates and variant notation (HGVS, ISCN, VCF and alterations), and records for genes, variants and their curated statements, GWAS associations and studies, population frequencies, diseases, phenotypes, pathways, proteins, drugs and their regulatory records, clinical trials and their results, sites, documents and biomarkers, articles and their authors, research grants, genomic studies, cell lines, pharmacogenomics, diagnostics, adverse event reports, and publisher release dates and versions. BioMCP builds on it.

BioData 1.0 merges the data-model crates of two consumers, BioMCP and a second consumer, and ships with BioMCP 1.0. BioData 1.1 adds the publisher content that BioMCP's replies carry, which BioMCP used to define itself. Later releases add patient-level values read from FHIR and OMOP.

Find versioned JSON Schemas and their Rust types in [`schemas/`](schemas/ids.json). With the `schema` feature, `biodata::schema::published()` returns the same documents, byte for byte, as `(id, document)` pairs. The crate embeds its own copy under `crates/biodata/schemas/`, which `make update-schemas` writes with the rest, so a vendored or packaged crate builds from its own folder. Import the corresponding TypeScript types from [`bindings/typescript/`](bindings/typescript/index.d.ts).

After changing a public record, run `make update-schemas && make update-typescript` to refresh both. New records get IDs automatically. When renaming a Rust type, update its entry in `schemas/ids.json` and keep its ID. For a structural change to a published schema, advance its major ID in `schemas/ids.json` before regenerating. Documentation edits and new optional properties can keep the published ID. `make check-schema-majors` compares the current documents against [the published baseline](schemas/baseline/README.md). `make gate` runs that check, verifies that both generated sets are current, and compiles the declarations with TypeScript.

The plan lives in `sdlc/plan.md`.

## License and vocabulary credits

BioData's code is MIT-licensed. Outside vocabularies retain their own licenses. The [vocabulary notice](crates/biodata/NOTICE.md) lists the terms used, versions, licenses and citations for each source.

* The Sequence Ontology project supplies consequence and edit codes. BioData follows CC BY-SA 4.0, the stricter of the project's two license statements.
* This product uses the [Human Phenotype Ontology](https://hpo.jax.org/) for inheritance codes and labels (release 2026-12-09 checked). We thank the Human Phenotype Ontology Consortium.
* EMBL-EBI's Experimental Factor Ontology supplies copy change codes under Apache 2.0. The Information Artifact Ontology supplies the replacement property under CC BY 4.0.
* BioData also uses classifications from ACMG, AMP, ASCO, CAP, ClinGen, CGC, VICC, CIViC and OncoKB, and codes or labels from GA4GH, AlphaGenome, HGNC, the Human Protein Atlas, Cellosaurus, UniProt, gnomAD, Semantic Scholar, NCBI, Ensembl, ClinicalTrials.gov, NCI and FDA.
