# 0054 — BioData's move list is closed and versioned

Status: COMPLETE.
Landed: b73370de263c81719f08d62fbbb25021cc4d43ea

## Outcome

Plan step Z-2 (core's `sdlc/planning/biodata-move.md`, Closing):
- `sdlc/designs/2026-11-01-neutral-types-left-in-biomcp.md` has no row left in core.
- The idea to move the content types is closed.
- The README's list of records matches the modules.
- The workspace version is 1.1.0, and the commit core pins is tagged (decision 7: tags are routine, and a crates.io release waits for Ian).

## Why

Closing the BioData move.

## Starts from

Core's Z-2 section in `sdlc/records/2026-12-12-closing-classification.md`. Runs after the BioData closing ticket lands.

## Proof

The gate.

## Report

- The neutral types list was checked against BioMCP's `origin/main` at `d28779886` and BioData main at `bfb4c3f`, which holds the BioData values of BioMCP's open closing tickets 1493 and 1497 to 1499. Its last 42 candidate rows are deleted, with a table of the BioData type that holds each now. Six of those names are still declared in BioMCP and hold no content of their own: `ArticleInput` (a request input), `DrugFdaSubmission`, `DrugFdaDocument` and `DrugWhoCard` (wrappers), `GwasStudy` (a reply body that flattens BioData's record) and the adapter's private HGNC file row `Withdrawn`. The wrapper table now says what each wrapper holds; `Indexing`, `BiomarkerHeader` and `BiomarkerCard` are gone. Of the vocabularies, `NciBiomarkerUse` stays in BioMCP as a trial search filter.
- Idea 0016 is closed.
- The README's list of records names every record module, including GWAS, population frequencies, authors, grants, trial documents and publisher release values, which it lacked.
- The workspace version is 1.1.0 in `Cargo.toml` and `Cargo.lock`. Nothing else states the crate version: schema `$id`s carry each record's own schema version (such as `biodata.allele/3`), not the crate's, so no schema changes, and BioData keeps no changelog.
- Tag: the lander tags the landed commit `v1.1.0`. BioData's interface has changed since `v1.0.0` in ways a semantic-version reading would call breaking (ticket 0024's release note); the no-backwards-compatibility ruling and the plan's 1.1.0 stand. No crates.io release.
