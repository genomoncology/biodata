# 0050 — HGNC gene status keeps statuses HGNC adds later

Status: OPEN.

## Outcome

BioData's HGNC gene status list keeps a status HGNC adds later instead of refusing it: the list is open, with a text arm for unlisted statuses, like the other publisher vocabularies.

## Why

The reviewer of the core gene-section conversions found HGNC's status list in BioData is closed, so a third status from HGNC would make the record fail to read. Unknown publisher values are never refused or dropped (wave 1 lesson, applied to every family).

## Starts from

The HGNC status type in BioData's gene records. Follow the existing open-list pattern (an `unlisted_*` text arm, as the trial and citation records do).

## Keeps

Known statuses keep their spelling and JSON. Schema majors change only if the shape changes.

## Proof

A round-trip test with a synthetic unlisted status that fails on main and passes on the branch; regenerated schemas and TypeScript.
