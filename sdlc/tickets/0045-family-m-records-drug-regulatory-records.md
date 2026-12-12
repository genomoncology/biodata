# 0045 — Family M records: drug regulatory records

Status: COMPLETE.
Landed: f6cb788cc3920d684c95787a8ba3f68512f1c2dc

## Outcome

BioData declares the record types for this family (drug regulatory records), each with a description on every field, a schema ID and a round-trip test, so BioMCP can delete its own copies in the paired BioMCP ticket.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." This is the BioData half of family M of the move of BioMCP's remaining content types into BioData.

## Scope

Drugs@FDA products and submissions, Purple Book, drug recalls, safety communications, safety signals, withdrawals, WHO prequalification and essential medicines (21 types). BioData half (M): `drug::regulatory` gains them; `DrugFdaSubmission` extends `AuthorizationEvent`. Core half (M): `drug/fda.rs`, `purple_book*.rs`, `recall.rs`, `dsc.rs`, `safety_signal.rs`, `withdrawal.rs`, `who.rs`, `eml.rs`; adapters `drugsfda`, `purple_book`, `fda_drug_recall`, `fda_dsc`, `fda_signals`, `fda_withdrawals.rs`, `who_pq`, `who_eml`. JSON: unchanged. Depends on: L-c for the shared files.

Only the "BioData half" of the paragraph above is this ticket. The types and their fields are the ones BioMCP declares today in the files the paragraph names (public repository genomoncology/biomcp, crate `biomcp-types`); they move as they are unless the paragraph says a name changes.

## Keeps

- Keeps: existing BioData records and layouts, except a rename the Scope names. `crates/biodata/tests/hgvs_layout.rs` is never relaxed. Fixtures are synthetic or from a source whose licence allows republishing; nothing from OncoKB or COSMIC. Do not hand-merge generated schema or TypeScript files: regenerate them with the repository's make targets.

## Proof

- Proof: one round-trip test per new record from a recorded or synthetic value; `make gate`.

## Report

- `drug::regulatory` gains the family's records in five files: Drugs@FDA (`DrugFdaProduct`, `DrugFdaIngredient`, `DrugFdaSubmission`, `DrugFdaProperty`, `DrugFdaDocument`, `DrugFdaOriginalApproval`, `DrugFdaLatestSubmission`, `DrugFdaLetterPurpose`), the Purple Book (`PurpleBookLicense`, `PurpleBookPresentation`, `PurpleBookDesignationCount`, `PurpleBookReference`, `PurpleBookProduct`, `PurpleBookLicensedProduct`), recalls (`DrugRecallClassification`, `DrugRecallHeader`, `DrugRecall`), FDA safety notices (`DrugSafetyCommunication`, `DrugSafetySignal`, `DrugWithdrawal`) and WHO (`WhoDateStatus`, `DrugWhoRow`, `DrugEssentialMedicineListing`, `DrugEssentialMedicineDecision`).
- `DrugFdaSubmission` holds an `AuthorizationEvent` with the submission's own number, review priority, class code and property codes. It does not hold the application's documents: BioMCP pairs each `DrugFdaDocument` with letter text it reads, so it keeps the list.
- `DrugRecall` is the full recall record BioMCP calls its recall card. `PurpleBookLicensedProduct` is a row of the Purple Book's licence list BioMCP ships for products outside its searchable release. `DrugFdaLetterPurpose` is the purpose an approval letter states; BioMCP keeps the state of reading it.
- `PurpleBookProduct` and `PurpleBookDesignationCount` summarize one application's presentations in a release; they move because the Purple Book product row BioMCP returns is that summary, and BioData holds no other record for it.
- Built on ticket 0044's records, whose exports share the same lines.
- Proof: `tests/values_drug_regulatory_records.rs` round-trips one synthetic value per record, keeps unknown publisher values, and keeps a missing property list apart from an empty one; object-input witnesses and schema IDs cover every record.
- `DrugWhoRow` and `DrugRecallHeader` are published at major 3, not 1: BioMCP published them as `biomcp.drug-who-row/2` and `biomcp.drug-recall-header/2`, and its schema check accepts a namespace move only to a higher major with a reviewed successor. Their fields are unchanged (PM, question 1106).
- Review of 4b42a1a: a Purple Book licence type outside the three listed types is kept, as `TrialCodedArm` keeps an unlisted arm kind. `PurpleBookPresentation` and `PurpleBookDesignationCount` hold an optional `license_type` and an `unlisted_license_type` text field; they and `PurpleBookProduct`, which embeds the count, move to major 2. New round-trip cases keep an unknown licence type and unknown submission type and status, marketing status, recall status and eEML list and status. `DrugFdaOriginalApproval` and `DrugFdaLatestSubmission` stay apart: the latest submission also states its type, status and class code.
- Merged BioData main, which holds the landed family L records (0044) and 0046 to 0050, and regenerated the schema and TypeScript indexes with the make targets. Family L files take their landed form; `drug-record-details` is at major 2 as main publishes it.
