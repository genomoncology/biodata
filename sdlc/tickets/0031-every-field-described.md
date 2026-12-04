# 0031 — every-field-described

Status: COMPLETE. Landed at 7e3fa009a by fast-forward; full gate j54529 passed on that exact commit.

Milestone: 3

## Outcome

Every public BioData type, field and enum variant has a doc comment that says what the value is, in plain words, with its unit or format where it has one. The doc comments are the one source of descriptions: they flow into the generated JSON schemas (`description`), the TypeScript declarations and the docs site. The crate denies `missing_docs`, so a new undocumented field fails the build. Descriptions name no source API's field names unless they say "from X's `field`".

## Why

Ian, 2026-12-03, on BioData on the docs site: "so people understand what the classes are, what their fields are, what their types are... and the descriptions of them. How are we managing the descriptions of the fields?" On main, 355 of 370 public types and 588 of 963 public fields have doc comments; on the schema branch 2,842 of 4,339 schema properties carry a description.

## Proof

- Proof: `missing_docs` denied; the build passes.
- Proof: every property in the generated schemas has a description (a check over `schemas/`).
- Proof: the BioData gate through `pm job`.

## Changes

- Changes: doc comments across the crate; lint setting; schema description check. Runs after BioData 0027–0030 land, to avoid colliding with those lanes.
