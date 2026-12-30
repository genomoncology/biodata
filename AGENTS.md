# Working on BioData

Read the ticket you build and `sdlc/plan.md`. Rulings live in `sdlc/decisions/`.

## Boundary

BioData holds typed values, their parsers and validators, and their JSON schemas. It makes no network call, holds no credential, reads no database and makes no clinical interpretation. Consumers own retrieval, storage and product behavior.

## Principles

The reasons are in [the ruling](sdlc/decisions/2026-12-30-one-set-of-types.md).

1. **One set.** What a consumer sends out, or passes between its own modules, uses BioData's types. An exception has a very good reason, written down.
2. **For sharing, not for storing.** Indexes and tables keep their own fast shape and turn into BioData's types at the door. No index grows for BioData's sake.
3. **A thing that could have a home has one.** Many fields are optional.
4. **Empty never means no.** "Not stated", "not held here" and "looked for and not found" are told apart. A consumer says once, for each source, which fields it doesn't hold.
5. **Mend, don't fork.** Where a type doesn't fit, BioData changes. Nobody makes a second one.
6. **Every type and field has a source:** an open standard or a real file. Nothing is invented.
7. **Pure content.** No paging, storage, network or clinical judgment.
8. **Structure only.** No patient, client or licensed content.
9. **One version.** Consumers prove a new version together and move the same day.
10. **One and only one way.** No two fields for one fact, and no filling in by standard. Where standards say one thing in several ways, the adapter translates.
11. **Things, not strings.** A date is a date, a gene is a gene, an amount has its unit. A date may be only a year or a month, and says so. What can't be read stays as sent, marked as unread, and is never guessed.

A new or changed public type needs a [type review](sdlc/type-review.md) in its ticket before it is built.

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
