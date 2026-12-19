# 0078 — Loosely written HGVS names have one reader that says what it changed

Status: COMPLETE.
Landed: 0877ab35629fa0e6fb918572cfde891c6ba8debc

## Outcome

A caller can ask for one known loose HGVS spelling to be read as the standard form. The result says which rewrite was made and keeps everything the writer stated. `hgvs::parse` stays strict and doesn't change.

## Why

Outside laboratories print spellings that HGVS doesn't allow. Two consumers already keep their own tolerant readers, and these can drift apart.

## Starts from

`parse` and `Hgvs` in `crates/biodata/src/hgvs/mod.rs`; `NaEdit`, `distance` and the stated-length check in `hgvs/nucleotide.rs`; `hgvs/protein.rs`; `Parsed` and `Refusal` in `outcome.rs`.

## Behavior

Add one entry point beside `hgvs::parse`. It parses strictly, applies at most one rewrite if that is refused, then parses strictly again. Its value holds the typed `Hgvs`, the kind of rewrite if any, the rewritten spelling, and any stated length or bases that `Hgvs` itself can't hold. `Parsed.source` keeps the original.

| Written | Read as | Kept for the caller |
| --- | --- | --- |
| A length after `del`, `dup` or `inv`, or between `del` and `ins` | The same change without it | The length |
| Bases after `inv` | The inversion | The bases |
| A range with `>` between bases | `delins` | The replaced bases, as the deleted bases |
| Lower-case DNA bases in `g.`, `c.`, `n.`, `m.` or `o.` | Upper case | Nothing else is lost |
| One closing parenthesis at the end, with no partner | Without it | Nothing else is lost |
| A protein range with `>` before residues | `delins` | Nothing else is lost |
| Residues after a protein range deletion | The deletion | The residues |

- A stated length or sequence is a claim. Check it against the range when the range alone fixes the length, and check protein residues against the named first and last residues. Refuse a contradiction with a new code that says so. Never choose which half is right.
- When the range can't fix the length, return the claim marked as unchecked.
- RNA keeps its lower-case rule, so it gets no case rewrite.
- A position with no change is refused. It isn't a variant.
- If two rewrites could apply and give different readings, refuse. Never guess between them.
- If no rewrite applies, or the rewritten text is refused, return the strict parser's original refusal.

PM decision (2026-12-19): the caller asks for loose reading by name. Strict parsing never falls back to it.

## Keeps

`hgvs::parse` and the alteration parsers give the same outcome, code, span, cost and layout. `crates/biodata/tests/hgvs_layout.rs` is unchanged.

## Proof

- A new integration test through the public entry point covers each row, each contradiction, an unchecked claim and each refusal above. It fails on current main.
- Property test: any text the strict parser accepts gives the same value with no rewrite.
- Test strings are composed fresh. The public text rules in `AGENTS.md` apply.
- `relay ticket check` passes. The handoff lists every new type and refusal code.

## Defers

Further spellings are added when a consumer brings a real example. Checking a claim against the reference sequence stays with the consumer.
