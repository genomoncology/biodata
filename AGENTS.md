# Working on BioData

Read the ticket you build and `sdlc/plan.md`. Rulings live in `sdlc/decisions/`.

## Boundary

BioData holds typed values, their parsers and validators, and their JSON schemas. It makes no network call, holds no credential, reads no database and makes no clinical interpretation. Consumers own retrieval, storage and product behavior.

## Public text

This repository becomes public. Public text, tests, commit messages and diagnostics name no private project, machine or credential. Call a private consumer "the second consumer". Fixtures come from synthetic data or sources whose license allows republishing with attribution. Licensed or controlled-access data, and cases derived from it or from copyrighted references, never enter this repository, even as excerpts. Each fixture records its origin and license. Code from another repository arrives as a snapshot, never with its history.

## Gates

`make gate` runs formatting, lint and tests. The gate runs through Relay: `relay ticket check` runs it before review. Focused builds and tests run through `relay-job`, never in a local shell.

## Value contracts

Values parse without interpretation. Parsers return typed refusals with stable codes. A refusal carries no source text, but the `Parsed` around it keeps the text as given, so a serialized `Parsed` includes rejected input as its `source`. A reader never guesses between two meanings, and a loose reading says what it changed. Fields stay private behind validating constructors unless a plain record carries no invariant.

## Specs

`specs/` holds the pages that say what BioData decides, and the tests run every row ([how](specs/README.md)). Write the page before the code. When they disagree, find out which is wrong; never bend the page to fit. Long lists of odd cases stay in `crates/biodata/tests/cases/`.

## Traps

- `Chromosome::accession` treats every `Build` except GRCh37 as GRCh38. Fix it before adding a build such as NCBI36, or accessions will be wrong.
- Test a reader against the whole published set before filing its first ticket. Skipping that turned one HGVS reader into five tickets.
