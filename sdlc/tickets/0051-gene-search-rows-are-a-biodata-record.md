# 0051 — Gene search rows are a BioData record

Status: COMPLETE.
Landed: babbfb2c585179834d6ea38d1792d807f2152f8e

## Outcome

BioData has a gene search-row record. It holds the HGNC values a gene search lists: HGNC ID, symbol, name, locus group, location, status and unlisted status. Core's gene search row can then carry BioData's record, flattened beside BioMCP's match, instead of copying fields from `Gene`.

## Why

Core ticket 1485's review found that core's gene search row copies BioData `Gene` fields, name and now unlisted status, under field exceptions. Only fields BioMCP computes may be exceptions, so the row needs a BioData record of its own.

## Starts from

`Gene` (gene /8) and its HGNC fields. Follow the repo's pattern for a record that is a smaller view of a larger one, with its own schema ID, round trip and TypeScript output from the make targets.

## Keeps

`Gene` unchanged. Field names and meanings match `Gene`'s, so core's reply JSON keeps its keys.

## Proof

A round-trip test, an unknown status kept as text, and the gate.

## Report

- Record: `GeneSearchRow` in `crates/biodata/src/gene/model.rs`, schema ID `biodata.gene-search-row/1`. It holds `hgnc_id`, `symbol`, `locus_group`, `location`, `status`, `unlisted_status` and `name` with `Gene`'s types, descriptions and serde attributes. Fields follow the order of the core repository's gene search row, so that row's JSON keeps its keys and their order when it holds this record flattened.
- `From<Gene>` and `From<&Gene>` keep the shown values, so a consumer builds a row from a gene in one call. `Gene` itself is unchanged (still `biodata.gene/8`).
- Unknown status: a status outside `GeneStatus` stays as HGNC's text in `unlisted_status` while `status` stays empty, as on `Gene`; nothing is refused or dropped.
- Proof (`crates/biodata/tests/values_gene_section_contracts.rs`): a round trip of a full synthetic row, a round trip of a row whose status HGNC adds later, and a check that both conversions keep exactly the shown values. Registered in `schema_ids.rs`, `object_inputs.rs`, the reconciliation inventory and the neutral-types note. Schemas, `ids.json`, `published.rs` and the TypeScript come from `make update-schemas` and `make update-typescript`.
