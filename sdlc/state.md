# State of BioData

As of 2026-12-20. Paused by Ian, with no PM. Replace this page when work resumes.

**Read first:** this page, then [the plan](plan.md), then `AGENTS.md`.

## What is live

- Nothing is published: no crate, public release or announcement. The repository is public but unannounced. Consumers pin exact commits of `1.0.0-dev.1`.
- Newest code: `de94893`. Its full check passed, and only planning files changed after it.
- BioMCP pins `537a0cf` and stays there through its 1.0. The other three consumers pin `3d2e7d1` on their main branches. The second consumer is moving to `de94893`; its comparison lost no name it read before, but the move hasn't landed. A third will take the same commit from it.

## Finished but not landed

Nothing. The local branch `ticket/0024-protein-range-identity` is older work that main already contains, and can be deleted.

## What was about to happen

Nothing was under way. Three tickets are written and held: 0085, then 0086, with 0087 separate. Relay shows them as startable, but the plan says what each waits for.

- 0086 breaks consumers' code. It waits for 0085, BioMCP's 1.0 landings and the second consumer's next build. Tell BioMCP about every JSON and schema difference before landing it, and recheck which schema IDs BioMCP publishes.
- BioMCP will ask for a list of changes when it plans to move. The Reports in 0088 and then 0091 hold it, counted from `3d2e7d1`. BioMCP's `537a0cf` is newer and already has 0074 and 0075, so leave those two out.

No dates or promises to anyone outside.

## What must never happen

- Publishing, a public tag or an announcement without Ian's yes.
- A private project, client, machine or credential named in this repository. Say "a consumer".
- Licensed or controlled data in this repository, including examples from the ISCN books. ISCN test strings are composed fresh.
- Relaxing `crates/biodata/tests/hgvs_layout.rs` without the second consumer's agreement.
- A reader that guesses between two meanings, or a loose reading that doesn't say what it changed.
- LOINC codes added before a person compares the current license with [the ruling](decisions/2026-12-19-loinc-codes-may-sit-on-biodata-values.md).

## For the next brainstorm

- A check of under a minute for developers, with the full check run once, on the commit that lands. Today `make gate` is the only check. In the last day, 25 full runs landed 10 tickets.
- Run schema checks before the tests, and stop compiling the unused-dependency tool from source on every run.
- The plan needs an Efficiency section when work resumes: typical ticket cost, biggest waste, the remedy, the fast check, and what won't be cut.
- Should the loose HGVS reader accept two unusual spellings in one name? None of 445,090 generated names needed it. Hand-typed names haven't been tested.
- Should a caller be able to ask whether a karyotype follows ISCN's rules on event order and breakpoints? The reader checks notation only, so `+mar,+r` parses although the standard puts rings first.
- `Build` has no NCBI36, though `ReferenceAssembly` does. `Chromosome::accession` treats every build except GRCh37 as GRCh38, so adding a build without fixing it would give wrong accessions.
- Open enums, shared schema definitions and one schema bundle were agreed on 2026-12-16 and not started. They must be settled before 1.0.
- ACMG criteria with their strength, and ICD-10 codes, only when a consumer needs them.
- HGVS work arrived as five tickets in three hours (0078, 0088 to 0091). Next time, test a reader against the whole published set before filing the first ticket.
