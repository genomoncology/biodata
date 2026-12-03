# BioData

BioData is a free, open-source Rust library of biomedical identifiers, typed values, and records, with parsers and JSON schemas. It includes disease and article identifiers, and records for genes, variants, drugs, clinical trials, proteins, pathways, studies, cell lines, phenotypes, pharmacogenomics, diagnostics, and adverse event reports. BioMCP builds on it.

BioData 1.0 merges the data-model crates of two consumers, BioMCP and a second consumer, and ships with BioMCP 1.0. Later releases add patient-level values read from FHIR and OMOP.

Find versioned JSON Schemas and their Rust types in [`schemas/`](schemas/ids.json). Import the corresponding TypeScript types from [`bindings/typescript/`](bindings/typescript/index.d.ts).

After changing a public record, run `make update-schemas update-typescript` to refresh both. `make gate` checks that both are current and compiles the declarations with TypeScript.

The plan lives in `sdlc/plan.md`. The license is MIT.
