# 0105 — A list that may grow keeps an unknown word and marks it as unread

Status: OPEN.

**Held on 2026-12-30, before anybody outside uses BioData.** Today's consumers move together and never meet an unknown word. Two type reviews said no, because the ticket left the hard part to the builder. Before it starts it needs: a table of every list, `FrameworkCode`'s systems included, that says "grows" or "frozen"; and, for each list that can turn a claim around, the call that refuses (`direction` is a public field, `statement/mod.rs:80`). A marked list then names the known words without forbidding others, and `Strand` loses its marker, which a consumer's own check must allow first.

Wave A. Beside 0104: that one settles the numbers, this one the words.

## Problem

All 28 lists marked `x-enum-open` refuse a word they don't know, and so do the effect codes and ClinVar's lists, which carry no marker (`clinvar_value.rs:278`, `:314`; `coding/mod.rs:168`). A consumer built last month can't read a whole record that holds one new word. Lists made with `native_enum!` keep such a word as `Unknown`. So BioData has two ways to meet the same thing.

## Wanted

- **One way:** a list that may grow keeps an unknown word as it was sent, marked as unread, and writes it back byte for byte. It is never mapped to a known word and never dropped.
- **The ticket names each list,** grows or not, in one table, before code. Settled already:
  - `Strand` (`schema_compat/strand.rs:20`) is marked open but ruled frozen: it loses the marker and keeps refusing.
  - `Build` keeps refusing. `Chromosome::accession` treats every build but GRCh37 as GRCh38 (`reference.rs:97`), so an unread build would give wrong accessions.
  - A word that can turn a claim around, such as `Direction` (`statement/mod.rs:256`) or a withdrawn status: the record is read, but whoever uses it as a claim gets a refusal that names the unread word. Look for all such lists.
- A list that may grow carries the marker in its schema, `native_enum!`'s too.

## Not in this ticket

New words. Unknown fields: an older reader ignores them (0104).

## Look at first

`wire_enum!`, `native_enum!`, `canonical_enum!` and `__biodata_enum_schema!` in `crates/biodata/src/macros.rs`. Values of `wire_enum!` are `Copy`; one that holds text can't be, so look at who relies on it before choosing the shape. `hgvs_layout.rs` stays as it is.

## Proof

- Records with 0102's six words are read by a reader that lacks them: kept, marked, and written again byte for byte.
- For each list that can turn a claim around: a record with an unread word can't be used as a claim.
- Frozen lists refuse as today, each with a test.
- Every value that can be read today gives the same value and the same JSON.

## Type review

1. **Does BioData have it already?** Twice, in two ways. One stays.
2. **How do FHIR and mCODE say it?** A binding is required, extensible, preferred or example. "Extensible" allows another code only when none in the list fits. FHIR R4 advises a reader to ignore unrecognized codes except on a modifier element, one that can change the meaning. That is the line drawn above.
3. **Who needs it?** Each consumer that reads records from another version.
4. **What is optional, what does empty mean?** "Unread" is told apart from "not stated".
5. **Who has to change?** Rust callers that copy these values or match them without a catch-all. No JSON that is written today changes.
