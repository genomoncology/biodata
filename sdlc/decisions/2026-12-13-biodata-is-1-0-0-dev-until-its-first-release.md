# BioData is 1.0.0-dev until its first release

Date: 2026-12-13. Decided by: Ian.

Ian, 2026-12-13: "It's one point zero, and if you need to have something, you can call it dash dev one dash dev two or something, whatever you want to do. But it needs to be one point zero when we release, and we're not ready to release yet."

- The workspace version is `1.0.0-dev.N` until the first release. Raise N only when a consumer needs to tell two pinned commits apart by version. Dev versions are never tagged.
- The tags `v1.0.0`, `v1.1.0`, `v1.1.1` and `v1.2.0` are deleted. Nothing was released to a registry, and consumers pin exact commits.
- At the first release the version becomes `1.0.0` and that commit is tagged `v1.0.0`. A registry release still needs Ian.
