# 0073 — Preserve written reference base on HGVS nucleotide identity (NaEdit::Same)

Status: COMPLETE.
Landed: 18ee824e7abe0b9e3da4b0c5c5a0a147236b0541

## Problem

In `crates/biodata/src/hgvs/nucleotide.rs` (`266f36b1`), parsing an HGVS nucleotide identity discards any explicitly written reference base: `c.123A=`, `c.123T=`, and plain `c.123=` all parse to the same unit variant `NaEdit::Same` (lines 704 and 719), and `Display` always writes `"="` (line 816).

Downstream consumers validating transcript/genomic coordinates cannot recover the written reference base from the parsed edit, so a wrong stated base (e.g. `c.123T=` when the transcript carries `A`) can silently pass as a valid unchanged placement.

## Goal

1. Add a failing test first demonstrating that `c.123A=`, `c.123T=`, and `c.123=` currently lose the written reference base.
2. Preserve the optional stated reference base on `NaEdit::Same` (e.g., `NaEdit::Same(Option<Nucleotide>)`, matching `Deletion(Option<Nucleotides>)` and `Duplication(Option<Nucleotides>)`, or inspect existing `biodata-public` serde/schema/display contracts to keep serialization, JSON Schema, and `Display` clean and round-trip accurate so `c.123A=` displays `A=` and `c.123=` displays `=`, plus any `n.`/`g.`/`r.` identity forms).
3. Update checked-in schemas/docs/tests cleanly as required by `biodata-public` gates and verify with `relay ticket check biodata-public/0073 --fast` (or `relay ticket check biodata-public/0073`).
4. Keep strict public-text hygiene (zero private project names, hostnames, or workspace paths).
