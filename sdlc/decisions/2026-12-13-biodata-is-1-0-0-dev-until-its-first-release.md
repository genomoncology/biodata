# BioData is 1.0.0-dev until its first release

Date: 2026-12-13. Decided by: Ian.

Ian, 2026-12-13: "It's one point zero, and if you need to have something, you can call it dash dev one dash dev two or something, whatever you want to do. But it needs to be one point zero when we release, and we're not ready to release yet."

- The workspace version is `1.0.0-dev.N` until the first release. Raise N only when a consumer needs to tell two pinned commits apart by version. Dev versions are never tagged.
- The tags `v1.0.0`, `v1.1.0`, `v1.1.1` and `v1.2.0` are deleted. Nothing was released to a registry, and consumers pin exact commits.
- Every project that depends on BioData approves the 1.0 candidate before it is tagged. Each gets the exact commit, the changes since the commit it pins, and any breaking change (Ian, 2026-12-13: other projects rely on it and bless BioData 1.0 first).
- First a cross-project adversarial review of BioData, then BioData adjusted for the long-term goals of the projects that rely on it, then their approvals (Ian, 2026-12-13: "my goal is to not release BioMCP and BioData until I have at least some confidence that we've thought through as much as we know today"). Consumers do not release on a dev commit.
- At the first release the version becomes `1.0.0` and that commit is tagged `v1.0.0`. A registry release still needs Ian.
