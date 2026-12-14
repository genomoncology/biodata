# BioData stays unpublicized for now

Date: 2026-12-14. Decided by: Ian. Supersedes the publication timing in [2026-12-13-biodata-is-1-0-0-dev-until-its-first-release.md](2026-12-13-biodata-is-1-0-0-dev-until-its-first-release.md) and [2026-11-02-publish-biodata-1-0.md](2026-11-02-publish-biodata-1-0.md).

- BioData stays hidden and unpublicized for now as an internal dependency pinned by exact commit, with no public tag or registry release yet.
- Consumers may release while pinning a `1.0.0-dev.1` commit of BioData instead of waiting for BioData to tag `1.0.0`. The workspace version stays `1.0.0-dev.1`.
- Colliding generic top-level names (`Coding`, `Identifier`, `IdentifierNamespace`, `Concept`, `Code`, `InputCode`) are renamed now (`FrameworkCode`, `SourceIdentifier`, `SourceIdentifierNamespace`, `SourceConcept`, `RefusalCode`, `InputRefusalCode`) while BioData has no external users.
- Before BioData cuts its own public 1.0 release and baseline, it settles the pre-1.0 architecture items listed in `sdlc/plan.md`: reader compatibility across builds with wire-open extensible enums, stopping cascading schema major bumps from inlined shared definitions and additive open-enum values, and deciding clinical record shape ownership across consumers with clinical values in their own crate.
- Publishing BioData or cutting a public `v1.0.0` tag still requires Ian's approval.
