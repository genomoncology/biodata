# BioData

BioData is a free, open-source Rust library of biomedical identifiers, typed values, and records, with parsers and JSON schemas. It includes identifiers, coordinates and variant notation (HGVS, ISCN, VCF and alterations), and records for genes, variants and their curated statements, GWAS associations and studies, population frequencies, diseases, phenotypes, pathways, proteins, drugs and their regulatory records, clinical trials and their results, sites, documents and biomarkers, articles and their authors, research grants, genomic studies, cell lines, pharmacogenomics, diagnostics, what laboratory test panels look for, adverse event reports, sets of terms with what is above, under and apart from each, and publisher release dates and versions. BioMCP builds on it.

BioData 1.0 merges the data-model crates of two consumers, BioMCP and a second consumer, and ships with BioMCP 1.0. BioData 1.1 adds the publisher content that BioMCP's replies carry, which BioMCP used to define itself. Later releases add patient-level values read from FHIR and OMOP.

To see what BioData does with a name, in plain words and examples, read the pages in [`specs/`](specs/README.md). The tests run every row.

Find versioned JSON Schemas and their Rust types in [`schemas/`](schemas/ids.json). With the `schema` feature, `biodata::schema::published()` returns the same documents, byte for byte, as `(id, document)` pairs. The crate embeds its own copy under `crates/biodata/schemas/`, which `make update-schemas` writes with the rest, so a vendored or packaged crate builds from its own folder. Import the corresponding TypeScript types from [`bindings/typescript/`](bindings/typescript/index.d.ts).

After changing a public record, run `make update-schemas && make update-typescript` to refresh both. New records get IDs automatically. When renaming a Rust type, update its entry in `schemas/ids.json` and keep its ID. A schema's major number goes up only when an older reader could misread a record or generated types would break (at most once between joint consumer moves); new words in a list and new kinds in a tagged choice keep the published ID, and new optional fields or description edits keep it once a passing type review confirms no misreading. `make check-schema-majors` enforces this rule against the commits listed in [`schemas/pins.json`](schemas/pins.json) and type-review rulings in [`schemas/reviews.md`](schemas/reviews.md). `make gate` runs that check, verifies that both generated sets are current, and compiles the declarations with TypeScript.

The plan lives in `sdlc/plan.md`.

## License

BioData's code is MIT-licensed. Some codes refer to external vocabularies. See the [vocabulary notice](crates/biodata/NOTICE.md).
