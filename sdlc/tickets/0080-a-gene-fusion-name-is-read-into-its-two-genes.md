# 0080 — A gene fusion name is read into its two genes

Status: COMPLETE.
Landed: d0efdcf3599a0d6399d2af4a95658aa4eca0452c

## Outcome

Text a caller already knows names a gene fusion is read into its two genes, and the Sequence Ontology code for a gene fusion is available beside it.

## Starts from

`GeneSymbol` and `gene_symbol_prefix` in `crates/biodata/src/value.rs`; `Category` in `alteration/event.rs`; the Sequence Ontology codes in `annotation.rs`, `edit.rs` and `coding/mod.rs`; `Parsed` in `outcome.rs`.

## Behavior

- `::` separates the two genes without doubt, so `AAA::BBB` gives one pair in written order.
- A hyphen is ambiguous, because gene symbols contain hyphens. Return every way to split the text at a hyphen into two valid symbols, in order, and say the separator was a hyphen. Never pick one.
- A helper takes the caller's own test for "is this a known gene" and returns the pair only when exactly one split has two known genes. BioData ships no gene list.
- Text after the pair, such as exon details in parentheses, is returned as unread text. It is never dropped.
- One gene, an empty partner or more than two genes joined by `::` is refused with a named code.
- The fusion code is `SO:0001565`. Check the number and its definition against the Sequence Ontology before adding it.

PM decision (2026-12-19): this is a separate entry point. `alteration::parse` doesn't change, because a hyphenated gene such as `NKX2-1` must never start to read as a fusion there.

## Keeps

Every existing parser's outcome, code, span and JSON.

## Proof

- A new integration test covers both separators, a hyphenated gene on either side, a single hyphenated gene, unread detail, the helper finding no split, one split and two splits, and each refusal.
- `relay ticket check` passes.

## Defers

Reading exon details waits for a consumer that needs them.
