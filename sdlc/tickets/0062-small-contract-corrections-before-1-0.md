# 0062 — Small contract corrections before 1.0

Status: COMPLETE.
Landed: 0ad1ca9a128048c20afa1e871ab6ccc1655a9585

## Outcome

BioData's public contract has no field two records both write, no build that disagrees with the assembly a source states, no advertised syntax that cannot be constructed, and no schema that accepts input its Rust reader refuses.

## Why

The BioData 1.0 cross-project review (2026-12-13, ranks 4, 6 and 7):
- `TrialNci` flattens `TrialEligibility`, and both own `unlisted_sex`: writing both emitted `{"unlisted_sex":"X","unlisted_sex":"Y"}`, and an inner value read back as the outer one.
- `Representation` accepted a known GRCh37 build with a source-stated GRCh38 assembly, and the `Build` comment still describes the source rather than the caller's selection.
- `ExpressionSyntax::Iscn` is published but `Expression` has no successful ISCN branch: `46,XX` passes the ISCN parser and schema, then `Expression` refuses it.
- Five strict serde readers (`TranscriptConsequenceFields`, `ProteinSiteFields`, `GeneRefFields`, `RegionFields`, `SiteFields`) have schema roots that permit extra properties, so a document passes the schema and fails the reader.
- The source-retention guarantee in `AGENTS.md` overstates what a serialized `Parsed` keeps.

## Decisions (PM, 2026-12-13)

- Keep only the inner `unlisted_sex`; one key on the wire.
- `Representation` refuses a build that disagrees with a known stated assembly; an unknown stated assembly never implies a build; fix the `Build` comment.
- Remove the ISCN arm from the checked `Expression` contract; ISCN text stays as unchecked notation.
- Make the five schema roots forbid extra properties, including embedded copies.
- Say plainly in `AGENTS.md` that a refusal is source-free and `Parsed` carries the source.

## Proof

One raw-output occurrence of `unlisted_sex`; the build/assembly refusal; `46,XX` refused or kept as unchecked text the same way through both entry points; one extra property refused by schema and reader for each of the five; `make gate` through `relay ticket check`.

## Defers

Evolution rules are their own ticket.
