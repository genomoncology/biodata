# 0051 — Gene search rows are a BioData record

Status: OPEN.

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
