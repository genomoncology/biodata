# 0025 — older-recall-number-forms

Status: COMPLETE.
Landed: 7b138af560f87cf348f51501a5686439c336f315

Milestone: 1

## Outcome

`DeviceRecallNumber` also accepts FDA's older device recall form `Z-NNNN-YY`, with a two-digit year, and `DrugRecallNumber` also accepts the older drug form `D-NNN-YYYY`, with a three-digit sequence. Their schema patterns widen to `^Z-[0-9]{4}-([0-9]{4}|[0-9]{2})$` and `^D-[0-9]{3,4}-[0-9]{4}$`. Every other spelling is still refused, and every value that parsed before parses unchanged.

## Why

openFDA publishes these older forms on real recalls. A scan of openFDA's bulk exports on 2026-11-15 (public, no key) found 5,511 of 59,705 device recall records numbered `Z-NNNN-YY`, initiated 1997 to 2006, and 2,541 of 18,110 drug enforcement records numbered `D-NNN-YYYY`, initiated 2006 to 2015, mostly 2012 to 2014. A consumer that types these numbers with BioData could neither show nor look up those recalls. The other odd spellings in the scan are few and look like typos or cut-short values (`Z1006-2010`, `Z-3011-201`, `D-751-013`, `D00432-2015`), so they stay refused. The 29 drug records numbered `D-NNNNN-NNN` in late 2013 carry the recall event number with a product suffix, not a recall sequence, and also stay refused.

## Proof

- Proof: `crates/biodata/tests/values_diagnostic_contracts.rs` round-trips both current and older forms and refuses the near misses above, a one-digit year, a missing hyphen, lowercase, blank and `N/A`. One `pm job` runs `make gate` and passes.

## Starts from

- Starts from: `recall` and `drug_recall` in `crates/biodata/src/diagnostic/id.rs`, at the 1.0.0 commit the consumer pins.
- Ian, 2026-11-11: BioData is "not officially 1.0 yet, so make whatever changes necessary."

## Keeps

- Keeps: the type names, schema IDs (`biodata.device-recall-number/1`, `biodata.drug-recall-number/1`) and refusal code. A widened pattern accepts more values, so readers of the old schema can see values its pattern refused; the consumer records that widening in its own schema review.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biodata/src/diagnostic/id.rs`, `crates/biodata/tests/values_diagnostic_contracts.rs`.
