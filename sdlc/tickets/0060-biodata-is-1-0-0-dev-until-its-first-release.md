# 0060 — BioData is 1.0.0-dev until its first release

Status: COMPLETE.
Landed: 7ce9bce458bc3956f4c9b1b6905202f3e07054a4

## Outcome

BioData's workspace version is `1.0.0-dev.1` in `Cargo.toml` and `Cargo.lock`, and a decision records that BioData stays `1.0.0-dev.N` until its first release, which is 1.0.0.

## Why

Ian, 2026-12-13: "It's one point zero, and if you need to have something, you can call it dash dev one dash dev two or something, whatever you want to do. But it needs to be one point zero when we release, and we're not ready to release yet." Nothing has been released to a registry, and consumers pin exact commits. The earlier version tags are deleted.

## Decisions

- Raise the dev number only when a consumer needs to tell two pinned commits apart by version; never tag a dev version.
- At the first release, the version becomes `1.0.0` and that commit is tagged `v1.0.0`; a registry release still needs Ian.

## Proof

`make gate` through the landing gate.

## Defers

Nothing.
