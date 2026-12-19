# 0076 — The karyotype reader takes numbered markers and unknown ring segments and refuses a first clone that points back

Status: COMPLETE.
Landed: 89215c419cfb00dd47003aef4675fe16a04699b3

## Outcome

`biodata::iscn::parse` reads numbered markers, numbered rings and a ring segment of unknown origin, refuses a first clone that refers to an earlier one, and names alternatives between whole events as unsupported instead of calling them invalid.

## Starts from

- `marker`, `valid_shape` and `parts` in `crates/biodata/src/iscn/structure.rs`; `karyotype`, `clone` and `event_body` in `grammar.rs`; `Item` and `CloneBase` in `types.rs`; `render.rs`; `IscnCode` in `mod.rs`.
- `alteration` shares the event grammar, so check its entry points too.
- The rules are in ISCN 2016 and ISCN 2024, which agree on each point below.

## Behavior

1. An Arabic number after `mar` or after a bare `r` tells distinct markers or rings apart. It is a label and never a chromosome. Copies follow the number, as in `mar2x3`. A count before the symbol, as in `3mar`, keeps its meaning. A count before a numbered symbol stays refused.
2. In a ring, `?` as a whole breakpoint group is valid for a segment whose chromosome is `?`. A ring with one known breakpoint on a chromosome stays refused.
3. `idem`, `sl` and `sdl` refer back to an earlier clone, so the first clone in a karyotype may not use them. Refuse with a new code, `iscn.clone_base.invalid`, spanning the term.
4. ` or ` between two whole events is valid notation that the crate doesn't read. Refuse with a new code, `iscn.alternative.unsupported`, spanning ` or `. ` or ` between two single bands inside brackets keeps parsing.

PM decision (2026-12-19): whole-event alternatives are refused by name, not parsed. A new optional field that a caller overlooks would turn an uncertain finding into a certain one.

PM decision (2026-12-19): ` or ` between pairs of breakpoints inside one bracket, as in `(pApB or pCpD)`, stays invalid. Neither edition writes it.

PM decision (2026-12-19): a numbered marker or ring is a new `Item` variant, so a caller that matches every item stops compiling until it decides what to do with the number. An unknown ring segment keeps both its unknown chromosome and its unknown breakpoint in the value. The handoff lists every input form whose outcome changes, and every changed type and refusal code.

## Keeps

- Every karyotype that parses today, except one whose first clone uses `idem`, `sl` or `sdl`, gives the same value, text and JSON bytes. Plain `mar`, plain `r` and `5mar` keep their JSON.
- `crates/biodata/tests/hgvs_layout.rs` is unchanged.

## Proof

- New tests in `crates/biodata/tests/iscn_synthetic.rs` fail on current main and cover each numbered behavior, its neighboring refusals and a parse, display, parse round trip.
- Every test string is composed fresh from the rules. None may appear in either ISCN edition (`sdlc/decisions/2026-10-29-licensed-data-is-used-privately-never-redistributed.md`).
- `relay ticket check` passes, with schemas, TypeScript and schema majors updated by the repository's scripts.

## Defers

Parsing whole-event alternatives waits until a consumer needs the value.

## Report

- In karyotypes and isolated alteration events, `marN` and bare `rN` now parse with the usual event qualifiers and optional copy multiplier. New `iscn::Item::NumberedMarker(NonZeroU32)` and `NumberedRing(NonZeroU32)` carry positive decimal labels written without leading zeroes. A prefix count still requires an unnumbered item.
- A ring segment with chromosome `?` and the entire breakpoint group `?` now parses, including in `dic r`, `trc r` and derivative changes. The existing `Part` keeps both unknowns. A single known breakpoint remains invalid.
- A first clone using `idem`, `sl` or `sdl`, including numbered stemline and sideline references and references with multipliers, now returns `IscnCode::CloneBaseInvalid` (`iscn.clone_base.invalid`) over the base including any number. Later references retain their meaning.
- Whole events separated by ` or ` now return `IscnCode::AlternativeUnsupported` (`iscn.alternative.unsupported`) over the separator in both readers. Single-band alternatives still parse. Pairs of breakpoints separated by ` or ` stay invalid.
- Only `Item` and `IscnCode` gained Rust variants. The JSON schemas and TypeScript declarations for ISCN Item, Event, Clone, Karyotype and alteration Cytogenetic move from major 1 to 2. Alteration Kind and Alteration move from 3 to 4.
