# BioData plan

Owner: BioData PM. This plan says what to build, why and in what order. It never says what is done. Read status from Relay (`relay board`).

Rulings: [decisions](decisions/). Milestones: [milestones](planning/milestones.md).

## Outcome

BioData is one Rust crate of typed biomedical values. Its consumers read, check, exchange and write biomedical facts through it, so none of them keeps its own copy of a notation, a vocabulary or a publisher's record ([owner and purpose](decisions/2026-12-19-biodata-has-its-own-pm.md)). BioMCP and three other consumers build on it.

Consumers' adapters map standards such as mCODE, FHIR, HL7 and OMOP to and from BioData's values. BioData ships no readers for them ([ruling](decisions/2026-10-30-clinical-milestone-builds-small-values-only.md)). SDKs in other languages come later.

## What 1.0 must keep

- BioMCP's replies show an empty diff against its last in-tree build. Its `biodata.*` schemas change only by optional additions the reconciliation record lists, where the second consumer's shape is wider.
- BioMCP pins an exact revision that resolves on clean hosted runners and in its offline release build.
- The second consumer's hot-path values keep their byte layout, parse behavior and cost. Its output and index bytes stay identical, and its lookups get no slower.
- The crate makes no network call, holds no credential, reads no database and makes no clinical interpretation.

## Order

1. Fix what consumers find wrong in values they use today, starting with the karyotype reader.
2. Compare every science field a consumer reads or writes with BioData. File a ticket for each real gap. LOINC answer codes may sit on values BioData owns ([ruling](decisions/2026-12-19-loinc-codes-may-sit-on-biodata-values.md)).
3. Give loosely written variant notation one home, so consumers don't each write a tolerant reader. The strict parsers stay strict.
4. Bring every consumer to one commit. Each proves the move with its own checks, at a time that doesn't disturb its release.
5. Review names, near-identical types and types no consumer uses, before anything public is frozen.
6. Settle the architecture items below. With Ian's approval, cut the 1.0 schema baseline and tag `1.0.0`. Until then consumers pin exact commits ([ruling](decisions/2026-12-14-biodata-stays-unpublicized-for-now.md)).

The Python distribution name waits for the SDK milestone, because `biodata` is taken on PyPI.

## Pressure testing

Ian's rule: the first users are public datasets, experiments and papers that we try to replicate. A replication failure in a 1.0 value is a fix for 1.0. The replication set milestone holds this work.

## Checks

`make gate`, run once per ticket through Relay (`relay ticket check`); focused builds use one combined `relay-job` per commit.

## Architecture items to settle before BioData 1.0 (2026-12-14)

Before tagging BioData 1.0 or publishing it externally ([ruling](decisions/2026-12-14-biodata-stays-unpublicized-for-now.md)):

- Reader compatibility across builds and wire-open extensible enums, rather than requiring every caller to share one pinned revision for public APIs.
- Stopping cascading schema major bumps caused by inlined shared definitions and additive open-enum values, before cutting the 1.0 schema baseline.
- Deciding clinical record shape ownership across consumers and placing clinical values in their own crate rather than growing the core biomedical value crate into a clinical record model.

## After 1.0 (cross-project review, 2026-12-13)

Planned, not blocking 1.0: an exact-quantity value (original decimal text, scale, unit, conversion rule, loss reason); a versioned serialization profile for signed bytes, since two JSON writers produced different bytes for the same value; clinical assertion content once two callers consume it; a strict contig helper and a VCF record around `Site`; distinct TypeScript export names per schema version; an opt-in parse result that retains no input. BioData stays one small public Rust library; the clinical platform's tables stay with their consumer.
