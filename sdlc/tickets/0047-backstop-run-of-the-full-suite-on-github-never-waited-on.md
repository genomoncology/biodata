# 0047 — Backstop run of the full suite on GitHub, never waited on

Status: COMPLETE.
Landed: 5b43df668b0b130923b0a1c5288c1d672241dd58

A backstop run of BioData's full suite (`make gate`) runs on GitHub Actions on landed main when the PM or Relay dispatches `.github/workflows/backstop.yml`, and nobody waits on it: the workflow runs only on manual dispatch on main (no push, pull request or schedule trigger), reads no secrets, allows one run at a time, and `sdlc/relay.json` gains `"public": true` and a `backstop` entry (`github:backstop.yml`, every 10 landings or 24 hours with a landing, at most 3 runs a day). Why: Ian decided on 2026-12-10 that after every few landed tickets the project's full suite runs on landed main, on GitHub for public repositories and capped at a few runs a day, so that changes which together break a third area are caught without holding any landing; a release needs a green backstop at its commit. The paired BioMCP ticket is 1455 in the core repository. Proof: the workflow passes actionlint in a focused job, Relay's parser accepts the config, and the gate passes; the first dispatched run is the PM's call, green or with its failures ticketed.

## Notes

- The workflow runs `make gate`, BioData's whole suite, on the runner's Python 3.12 and the Rust toolchain `rust-toolchain.toml` pins; `make gate` installs its own pinned `cargo-shear` and TypeScript. An optional `revision` input checks an older main commit; a first step fails on any ref but main.
- Not done here: the first dispatched run, which is the PM's call. Its time sets the workflow's 120-minute timeout.