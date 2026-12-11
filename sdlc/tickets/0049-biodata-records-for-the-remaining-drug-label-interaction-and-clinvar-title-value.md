# 0049 — BioData records for the remaining drug label, interaction and ClinVar title values

Status: OPEN.

## Outcome

BioData has records for the publisher-stated drug label, drug interaction and ClinVar title values that BioMCP still holds itself: a label heading as the label prints it, the label's own recent major changes lines and section headings, DDInter's interaction level as published, ClinVar's own variation title, and the kind (brand or research code) of a drug record's other names. Each is reused from an existing BioData record where one fits; a new record is made only where none fits.

## Why

The core pair (BioMCP ticket 1452) empties BioMCP's family L and family J pending lists: values a publisher states belong in BioData, and the 1.0 release needs zero allow-list entries. The drug-name kind lets BioMCP's abbreviation rule tell a brand from an abbreviation (core ticket 1473 found that adapters flatten every name into `alternate_names`).

## Starts from

- Starts from: `DrugLabelSection`, `DrugLabelReference` and `DrugRecordDetails` in `src/drug/`; `Variant` in `src/variant/model.rs`; `DrugInteractionClaim` in `src/drug/interaction.rs`; unknown publisher values are kept, never refused.

## Keeps

- Keeps: every existing BioData schema's major version unless its shape changes (then /N+1); synthetic test values only.

## Proof

- Proof: one record or field per listed value with a synthetic sample; `make gate`.
