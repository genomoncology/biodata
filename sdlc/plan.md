# BioData plan

Ian paused this plan on 2026-12-20. On 2026-12-22 Ian agreed that one consumer's PM runs this repository, for what that consumer needs, and asked that specs come first. Everything else stays held.

Owner: that consumer's PM, until BioData has its own again. This plan says what to build, why and in what order. It never says what is done. Read status from Relay (`relay board`).

Rulings: [decisions](decisions/). Milestones: [milestones](planning/milestones.md).

**Small fixes only, for now.** Each is one ticket with its own proof, so this plan has no initiative pages. The first larger change gets one.

## Outcome

BioData is one Rust crate of typed biomedical values. Its consumers read, check, exchange and write biomedical facts through it, so none of them keeps its own copy of a notation, a vocabulary or a publisher's record ([owner and purpose](decisions/2026-12-19-biodata-has-its-own-pm.md)). BioMCP and three other consumers build on it.

Consumers' adapters map standards such as mCODE, FHIR, HL7 and OMOP to and from BioData's values. BioData ships no readers for them. Types for a client's own data get their own crate, `biodata-clinical`, which isn't started ([ruling](decisions/2026-12-24-a-clients-own-data-gets-its-own-crate.md)). SDKs in other languages come later.

## What 1.0 must keep

- BioMCP's replies show an empty diff against its last in-tree build. Its `biodata.*` schemas change only by optional additions the reconciliation record lists, where the second consumer's shape is wider.
- BioMCP pins an exact revision that resolves on clean hosted runners and in its offline release build.
- The second consumer's hot-path values keep their byte layout, parse behavior and cost. Its output and index bytes stay identical, and its lookups get no slower.
- The crate makes no network call, holds no credential, reads no database and makes no clinical interpretation.

## Order

Reopened on 2026-12-28. First, what BioData states about a fact is finished for the sources its consumers read today: repeats, chromosome arms, gene and dosage validity, computed effects, frequencies without a count, protein features, and the fixed words of ClinVar, CIViC and UniProt. Then its consumers move together.

A ticket needs a consumer that holds the same fact today. A type nobody asked for isn't filed.

Order:

1. The open tickets in [`tickets/`](tickets/), one after another where they share files.
2. One joint move of all consumers to that commit. Each landed ticket's Report says what a consumer has to change; the older lists stand in the Reports of tickets 0088 and 0091 (in the history of `sdlc/tickets/`, 0088 at `419b1cc`). Each consumer proves its move with its own checks.
3. Held: one public type per fact and one meaning per name (0086). It renames what the others touch, so it lands last.
4. Held: positions at an unknown distance in an intron (0087), and a list that may grow keeps an unknown word (0105).
5. LOINC answer codes may go on values BioData owns once a person has compared the current license ([ruling](decisions/2026-12-19-loinc-codes-may-sit-on-biodata-values.md)).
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
- Comparing schemas with what a released consumer carries. The check for major IDs uses a snapshot of 2026-12-13, but BioMCP 1.0.3 is released with the set of `537a0cf`, so a structural change since then can keep its ID unnoticed. Changes to the alteration and HGVS schemas did.

## After 1.0 (cross-project review, 2026-12-13)

Planned, not blocking 1.0: an exact-quantity value (original decimal text, scale, unit, conversion rule, loss reason); a versioned serialization profile for signed bytes, since two JSON writers produced different bytes for the same value; clinical assertion content once two callers consume it; a strict contig helper and a VCF record around `Site`; distinct TypeScript export names per schema version; an opt-in parse result that retains no input. ACMG criteria with their strength, and ICD-10 codes, wait until a consumer needs them. BioData stays one small public Rust library; the clinical platform's tables stay with their consumer.

## Open questions

- **A band that looks like a gene:** `Xp11 Loss` is read as a gene named Xp11, and `Xp11.2 Loss` is refused. No published name we hold is written that way, so it waits for one that is.
- **A faster check:** can developers have a check of under a minute, with the full check run once, on the commit that lands? `make gate` is the only check, and 25 full runs landed 10 tickets in the day before the pause. Schema checks could run before the tests, and the unused-dependency tool needn't be compiled on every run.
- **Efficiency:** when work resumes, this plan needs the typical ticket cost, the biggest waste and its remedy.
- **Loose HGVS names:** should the reader accept two unusual spellings in one name? None of 445,090 generated names needed it. Hand-typed names haven't been tested.
- **ISCN rules:** should a caller be able to ask whether a karyotype follows the rules on event order and breakpoints? The reader checks notation only, so `+mar,+r` parses although the standard puts rings first.
