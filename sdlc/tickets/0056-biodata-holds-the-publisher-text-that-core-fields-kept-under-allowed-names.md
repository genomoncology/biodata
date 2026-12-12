# 0056 — BioData holds the publisher text that core fields kept under allowed names

Status: OPEN.

## Outcome

BioData holds every addition that core tickets D1, D2 and D3 in core's `sdlc/records/2026-12-12-allowed-name-audit.md` (section 4) need:
- **D1:** a label-wording value in `drug::label`, and an FDA communication page-text value in `drug::regulatory::notices`.
- **D2:** a document-text value for text read from a PDF, plus fragment values for the PMA approval-order statement, an NCI trial text field and an OncoKB text field.
- **D3:** an optional `url` on `SupplementFile`, a supplement cell-text value, `gene::GeneMatch { kind, text }`, and a MyVariant component-caveat value.

All are transparent values or additive optional fields, so core keeps its reply JSON.

## Why

The audit found 22 core fields that hold publisher text but pass the content-type guard only because their names are on an allowed word list. The 1.0 release keeps publisher values in BioData.

## Starts from

The record's section 4 and the core fields it names. Existing patterns: `CitationContext` for a transparent text value, `MatchKind` for gene matches, and the FDA caveat record from 0053.

## Keeps

Every existing record unchanged, apart from the additive optional fields named.

## Proof

One round trip per new value or record, schema IDs, TypeScript from the make targets, and the gate.
