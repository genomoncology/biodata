# 0085 — A whole chromosome arm is a checked value

Status: COMPLETE.
Landed: 0da2d77b7196035afaebb972dff14a8be2b9f084

Made smaller on 2026-12-30, after two type reviews. Reading a karyotype before an unread section is cut off, and so are ranges of bands: `PanelBands` (`panel/subject.rs:179`) has them, with arm ends, centromeres and whole chromosomes, and stays as it is.

## Outcome

A whole chromosome arm, such as `7q`, is a checked value, and a consumer can ask whether a band lies on it.

## Behavior

1. **A whole arm** is its own checked value: the reference `Chromosome` (1 to 22, X, Y) and an arm. It is written `5q` or `Xp`. It refuses a band, a `chr` prefix, the mitochondrial chromosome, an unknown chromosome and a missing arm. Its JSON is that text.
2. **`Cytoband` gives its parts:** chromosome, arm, and the band's digits as written. What it accepts, how it is written and its JSON don't change, `Yq11.221` and leading zeros included. `Cytoband` keeps refusing an arm.
3. **Containment:** an arm contains its bands, and a band contains its sub-bands. The digits compare one by one as text, so `.31` lies inside `.3`, and `.05` isn't `.5`.
4. **One arm type.** `iscn`'s arm (`iscn/types.rs`) serves here too. No second one.

## Not in this ticket

`iscn`'s band, whose sub-band is a number (`iscn/types.rs:315`), `ArmDeletion` and `ArmCopy`, `PanelBands`, and ClinGen's `cytoband` text (`clingen.rs:115`).

## Keeps

- `iscn::parse` and `alteration::parse` give the same outcome, code and span for every input.
- The JSON of every value that can be written today, and `crates/biodata/tests/hgvs_layout.rs`.

## Proof

- Autosomes, X and Y; each refusal; containment for the same arm, the other arm, another chromosome, and a sub-band.
- Every band of UCSC's `cytoBand` table for GRCh38, which is public, gives parts that write the same text and lies on exactly one arm. The table's 687 rows without a usable band are skipped and counted.
- Every test string is composed fresh. None may appear in an ISCN edition.

## Type review

1. **Does BioData have it already?** Not as a value of its own: `iscn` has an arm without a chromosome, and the shorthand variants carry both inside a change. `PanelBands` with equal ends can mean a whole arm (`panel/subject.rs:176`), but it is wider: it also holds ranges, arm ends, centromeres and whole chromosomes, so a consumer that wants an arm couldn't rely on getting one.
2. **How do FHIR and mCODE say it?** FHIR Genomics Reporting 3.0.0 has a cytogenetic location, LOINC 48001-2, as a coded value without a list, such as `1q21.1`. It has no separate arm. ISCN decides how a place is written, outside the order of standards.
3. **Who needs it?** A consumer's laboratory reports name whole arms, such as `7q` and `5q`, beside bands such as `17p13.1`.
4. **What is optional, what does empty mean?** Nothing is optional.
5. **Who has to change?** Nobody. One new schema.

Type review: yes, by an outside reviewer, 2026-12-30. A whole arm has no narrow type of its own.

## Where this stands

- Done: added `ChromosomeArm` (using reference `Chromosome` 1–22, X, Y and `iscn::Arm`) with `Error::ChromosomeArmInvalid`, exposed `Cytoband::{chromosome, arm, chromosome_arm, band, contains}` and `ChromosomeArm::contains`, added `Hash` to `iscn::Arm`, added `ChromosomeArm` to the reconciliation record, regenerated `biodata.chromosome-arm/1` and its TypeScript binding, and verified UCSC GRCh38 `cytoBand.txt` (1,549 rows: 862 usable bands across all 48 arms, 687 skipped rows without a band — 686 alt/fix/random/unplaced contigs and 1 `chrM`). `make gate` passed on the code commit (`af0af01`) and `public-scan --diff origin/main` is clean.
- Not done: nothing left for 0085; the ticket's out-of-scope items (`iscn::Band`, `ArmDeletion`, `ArmCopy`, `PanelBands`, ClinGen `cytoband`) stay untouched.
- Assumed: containment is reflexive (`band.contains(&band)` is true), matching `Span0::contains`. UCSC hg38 `cytoBand.txt.gz` is included decompressed under `crates/biodata/tests/corpora/ucsc-hg38/` with `LicenseRef-public-domain` per UCSC's hg38 database `README.txt` ("All the files and tables in this directory are freely usable for any purpose") and NCBI's public-domain GRCh38 ideogram source.
- Got in the way: the initial UCSC provenance wording triggered `public-scan`; reworded to UCSC / `genome.ucsc.edu`.
