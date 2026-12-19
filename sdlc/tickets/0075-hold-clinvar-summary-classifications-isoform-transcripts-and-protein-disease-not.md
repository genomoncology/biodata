# 0075 — Hold ClinVar summary classifications, isoform transcripts and protein disease notes

Status: OPEN.

## Outcome

BioData can hold a ClinVar record's title with its classifications, the transcripts UniProt gives for each protein isoform, and UniProt's disease notes.

## Why

BioMCP reads all three from the publishers and has nowhere to put them, so agents make extra calls or never see them (found in the new-question review, 2026-12-19).

- ClinVar's summary gives a title and up to three classifications. 983225 is germline "Uncertain significance" and somatic clinical impact "Tier II - Potential". `ClinvarVariationTitle` holds only a label.
- UniProt ties RefSeq and Ensembl cross-references to an isoform. P08581-2 is NM_001127500.3 and ENST00000318493.11. `ProteinIsoform` has no transcripts.
- UniProt disease comments have no type. P08581 has nine: five with a structured disease and a note, four with a note only.

## Decisions

- PM decision 2026-12-19: add a ClinVar summary classification with its type (germline, somatic clinical impact or oncogenicity), the classification as written, the review status and the evaluation date. Carry a list of them beside the title. A summary is not a full assertion, so do not reuse that type.
- Add isoform transcript references to `ProteinIsoform`. Each holds the database, the transcript ID with its version and the protein ID when UniProt gives one. Reuse `TranscriptId` for the transcript.
- Add a protein disease type with an optional structured disease (name, UniProt disease ID, acronym, description and cross-reference), notes with their own evidence, and the molecule when stated. A comment needs a disease or a note.
- Every addition is optional on existing types. Existing data keeps parsing. Use the names that fit the crate and record them in the report.
- Check the public types against at least ten real records, including a comment with only a note.

## Proof

- Cases for each type with full, partial and empty input, refusals, and the updated JSON schemas.

## Defers

- Moving each consumer to the new commit.
