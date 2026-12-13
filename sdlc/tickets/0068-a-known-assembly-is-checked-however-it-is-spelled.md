# 0068 — A known assembly is checked however it is spelled

Status: COMPLETE.
Landed: 82176d4a48bc6d038c44342dfd664a0ffe9df8e5

## Outcome

`Representation::new` and `set_placement` refuse a build that disagrees with a stated assembly however the caller spells the assembly: a known spelling passed through `ReferenceAssembly`'s unknown variant is treated as the known value before the check and before it is stored.

## Why

The BioData 1.0 re-review (2026-12-13, rank 6, Medium): `Representation::new` refused GRCh37 with `ReferenceAssembly::GRCh38`, but accepted GRCh37 with `ReferenceAssembly::Unknown("GRCh38")` and wrote `"build":"GRCh37","assembly":"GRCh38"`, which BioData's reader then refused. Ticket 0062 promised no disagreement.

## Proof

Every known spelling through both variants, for both entry points; the state unchanged after a refused update; a genuinely unknown assembly still accepted with no build inferred. `make gate` through `relay ticket check`.

## Defers

Nothing.
