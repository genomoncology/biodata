# 0108 — What gnomAD states about a variant and a gene, and why there is no count

Status: OPEN.

Wave A. What two consumers need before they can send gnomAD's frequencies and constraint whole.

## Wanted

**Why there is no count.** A frequency says one of four things, a fixed list: `seen`, `zero` (looked at, none found), `not_seen` (the whole data set was read and the allele isn't in it), `not_covered`. `not_seen` may only be said by a reader that has the whole data set. Data that a consumer doesn't hold isn't said here. A record can't contradict itself: `zero` with a count above zero is refused.

**Ways in from code** (`variant/population.rs:315` to `:377`). Today only the JSON reader can set the frequency, the top group with its `faf95`, and the four mitochondrial counts and frequencies. The same checks hold as for JSON.

**Constraint** (`gene/annotations.rs:25`), each optional:

| What | gnomAD 4.1 | gnomAD 2.1.1 |
|---|---|---|
| Missense and silent: ratio, lower and upper limit | `mis.oe`, `mis.oe_ci.lower`, `mis.oe_ci.upper`, the same with `syn.` | `oe_mis`, `oe_syn` and their limits |
| Loss of function: lower limit and Z | `lof.oe_ci.lower`, `lof.z_score` | `oe_lof_lower`, `lof_z` |
| Which transcript, with its version as the file has it, and whether it is MANE Select or canonical | `transcript`, `transcript_version`, `mane_select`, `canonical` | no MANE; some have no version |
| Flags on the gene | `gene_flags` | none |

gnomAD writes `NaN` in some cells. That isn't an empty cell, and the two are told apart.

**Text that is a thing:** groups and the top group (`population.rs:135`, `counts.rs:23`): `afr`, `amr`, `asj`, `eas`, `fin`, `mid`, `nfe`, `sas`, `remaining`; filters (`population.rs:377`) and constraint flags (`annotations.rs:69`), six words each. Read the full lists from the files, older releases and mitochondria included. The variant of `GnomadPopulation` (`counts.rs:60`) is a checked allele with its build.

**One way for one fact:** `GnomadCounts` holds data set, counts and filters itself and again inside `frequency` (`counts.rs:15` to `:49`). One of the two stays. It is a published record of one consumer: say what its JSON loses and what replaces it.

## Proof

- Every row of the constraint files of 4.1 and 2.1.1 is read; how many `NaN`, how many empty.
- Frequencies: ten alleles from the public browser, among them one seen, one with zero, one not covered, one mitochondrial, compared field by field.
- Each contradiction between status and counts is refused.
- What can be read today gives the same value and JSON, except where the ticket says otherwise.

## Type review

1. **Does BioData have it already?** The records exist; the reason for a missing count doesn't. `GnomadCounts` and `PopulationFrequency` overlap, and one of them gives way here.
2. **How do FHIR and mCODE say it?** FHIR Genomics Reporting has a population allele frequency as one number. It can't say why there is none, except by FHIR's general `dataAbsentReason`. GA4GH's VA-Spec has a cohort allele frequency study result with counts, number and frequency. To be checked against both texts before the answer.
3. **Who needs it?** Three consumers answer with gnomAD's numbers and define them themselves today.
4. **What is optional, what does empty mean?** All of constraint is optional, because the two releases differ. Empty means that the release doesn't state it. `NaN` is said.
5. **Who has to change?** Consumers that publish `gnomad-counts`, `gnomad-population`, `constraint` and `population-frequency`. Could an older reader that drops the status misread the record? Yes, a missing count without its reason looks like "none": a new number.
