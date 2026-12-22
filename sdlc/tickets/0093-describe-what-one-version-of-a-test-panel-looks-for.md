# 0093 — Describe what one version of a test panel looks for

Status: COMPLETE.
Landed: b709ba7b868f7cd10dfe82731235f701f4908366

## Outcome

A program can say exactly what one version of a laboratory test panel looks for, in BioData's own values. A consumer that reads "nothing found" can then tell "tested, not found" from "never tested". BioData states the panel's content. Deciding whether a panel covers a given rule stays with the consumer.

## Starts from

BioData has no such type. The GTR records in `crates/biodata/src/diagnostic/gtr.rs` hold a registry's gene list, but not the kind of change, the part of the gene, the sample or the method.

## Behavior

**A panel version** states: laboratory, name, version, the dates it was in use, the samples it runs on, the document its list came from with the date that was checked, and its targets.

**A target** states:

| Part | What it can say |
|---|---|
| Kind of change | all small changes; an internal tandem duplication, a small insertion or a small deletion alone; copy gain, copy loss, copy number with no direction stated, exon skipping, rearrangement, expression, methylation, chromosome change, an inherited genotype such as a drug-metabolism or HLA type, a score for the whole sample, or another kind in the source's words |
| What it is on | a gene; a gene's exons or codons, with their transcript when the source names one; one exact change, held in BioData's own alteration value, with its transcript; a named part that is no exon, such as a promoter; a stretch of positions with its build; one gene rearranged with any partner; a definite pair of genes; a stretch of chromosome bands; a protein; or, for a whole-sample score, the score's name |
| How much of the gene | the whole gene, its coding exons, or only part of it with no word on which part |
| Method | such as sequencing of DNA, of RNA or with no word on which, or a stain, with the antibody clone |
| Detection limit | the lowest detectable fraction, above zero |

**Small changes.** `small_change` means all small changes. A narrower kind speaks only for itself: a panel that looks for exon 19 deletions says nothing about substitutions there. A small insertion includes a short duplication, and a small deletion includes a deletion that also inserts. All of them fit a gene, exons, codons and positions; a tandem duplication also fits introns. Another kind, in the source's words, fits every subject but a whole-sample score, and nothing may be concluded from it beyond those words.

**The sample** states what it is and what a result on it speaks for: tumor tissue, tumor DNA in blood, blood or marrow of a blood cancer, a sample taken for inherited changes, or another sample under its own name, such as spinal fluid or urine. A result on another sample speaks for nothing else. A panel run on one doesn't speak for another. Every target is read on every sample the panel lists; a product that reads fewer genes in normal tissue than in tumor is two panel versions.

**Not stated.** Every part a source may leave out can say so, and it reads and writes as such. No reader or constructor fills it in, and no default stands for it. A gene listed with no word on how much of it is read says "not stated", never "whole gene".

**The targets** are a list, a statement that the panel has no fixed list, as a test made for one patient has none, or a statement that the source gives no list, as when a test of all genes has no published one.

**One gene, two extents** is a real design, such as a deep reading of one region over a shallower reading of the whole gene. Both targets are kept.

**Refused,** each with a stable code unless it says otherwise:

- a target whose kind and subject don't fit, such as a stain on a stretch of positions;
- an exon or codon range that runs backwards;
- positions with no build;
- an exact change with an unknown or ambiguous letter, position or length, or a name that covers several changes;
- a detection limit of zero;
- a stated list with no targets;
- the same target twice. A gene is compared by its HGNC number when both have one, and otherwise by its symbol without regard to capitals, but two different NCBI or Ensembl numbers are two genes. A range of bands is compared without regard to direction. The source's other names are compared as written;
- anything a position's reader doesn't know, including a null. The JSON reader words these refusals, and they have no code;
- dates in the wrong order.

## Reuse

`GeneSymbol`, `HgncId`, `TranscriptReference`, `Position1`, `GenomicInterval`, `PartialDate`, and the ISCN chromosome, arm and band. One public type for each fact.

Two existing types look close and don't fit. Don't bend them or copy them:

- `Region` and `TranscriptRegion` need the total number of exons, which panel documents may not give. Hold exon numbers as `Position1` bounds.
- `Fusion` holds every possible reading of a written name. A definite pair is two `GeneSymbol`s.

If another type doesn't fit, stop and tell the ticket's owner.

## Keeps

- Every existing type, schema, refusal code and JSON shape. This only adds.
- `crates/biodata/tests/hgvs_layout.rs`, unchanged.
- The ruling on [which types may grow](../decisions/2026-12-13-which-public-types-may-grow-after-1-0.md): say for each new type whether it is growable, frozen or an extension point.

## Proof

- Tests, written first, with **made-up laboratories, panels and gene lists**: a long gene list with nothing said about how much is read; a panel with exons, codons and positions; exons with a transcript, and with none stated; a panel that reports copy gains only; a gene read only in part; a test for one exact change; a stain with its clone; two panels alike in everything but the sample; a panel with no fixed list; and each refusal beside its nearest valid neighbor.
- Each reads from JSON, writes back the same bytes, and matches its published schema and TypeScript declaration.
- "Not stated" survives the round trip for every part that can say it.
- The full `relay ticket check` gate passes on the pushed commit.
- A reviewer who hasn't seen the design reads it before it lands.

## Limits

This repository is public. No real laboratory's gene list, no private project's or client's name, and no case from either, in code, tests, commits or this ticket.

Stop and tell the owner past 600 lines without tests and generated files. That number is a guess.

**Defers.** Any comparison of a panel with a rule, any catalog of real panels, and readers for vendors' files.

## Report

`PanelVersion` holds a panel version, and `PanelTarget` holds each thing it looks for. Both are in `crates/biodata/src/panel/`. Every part a source may leave out is a `Stated` value (`crates/biodata/src/stated.rs`), written as `"not_stated"` or `{"stated": ...}`. A document that leaves such a part out is refused.

Choices beyond the words above:

- **Exact changes** state a change and its transcript, as `{"change": "SYNA1 c.179T>A", "transcript": {"stated": "NM_000001.1"}}`. The change is held as an `Alteration` and written as its canonical text. The alteration's own JSON object can be written but not read. Codons, kinds of change, uncertain changes and changes marked germline or somatic are refused.
- **Broad names.** `SYNA1 V60fs` is refused, and so is any frameshift without both its first new residue and its stop, because it doesn't say which shift the test finds. `SYNA1 *1/*2` is refused, because a pair is a person's result; a panel lists each allele. `HLA-B*57` is accepted, and the Rust documentation, the schema and the TypeScript text say that it covers several alleles: tests do look for a named group of HLA alleles as one, and no other subject could hold it.
- **No change** written as a substitution, such as `SYNA1 V60V`, is refused as `SYNA1 V60=` already was.
- **Introns** can be numbered as exons are, because lists of rearrangements name them.
- **A rearranged gene's partner** can be not stated. A definite pair has no order, so a pair listed again the other way round is the same target twice.
- **Two targets are the same** when every part is alike, including extent, transcript, method and detection limit. One gene read by two methods is two targets, so a fusion read in DNA and in RNA is two.
- **Bands** keep the source's order when written. The same arm at both ends is the whole arm.
- **Also refused:** an empty stretch of positions, an unknown chromosome or band, and a stated list of samples that is empty or repeats one.

Four existing ISCN values gained JSON readers, because panels must be read and these could only be written. Ticket 0085 holds changes to the same values, so its builder should know of them. `SiteKind` has a derived reader in `crates/biodata/src/iscn/types.rs`, and the others are in `crates/biodata/src/iscn/read.rs`:

| Value | Refuses |
|---|---|
| `Chromosome` | an autosome outside 1 to 22, `iscn.chromosome.invalid` |
| `Arm` | anything but `p` or `q`, `iscn.breakpoint.invalid` |
| `Band` | a number `Band::new` refuses, `iscn.breakpoint.invalid`, and unknown fields |
| `SiteKind` | what its arm or band refuses |

They read the JSON these values already wrote. No existing schema or shape changed.

The [reconciliation record](../designs/2026-10-28-reconciliation.md) says for each of the 24 new types whether it is growable, frozen or an extension point.

### Second round

A fresh reviewer rejected `4743d10`. Each commit and what it fixes, by the number in the owner's list:

| Commit | Fixes |
|---|---|
| `04b75bf` | 1, unknown and ambiguous letters, decided from the parsed value; 10, broad names |
| `34a1880` | 4, one gene with two extents is kept, and `panel.extent.conflict` is gone; 5, repeats in other words; 7, a detection limit of zero |
| `e0a2d4d` | 2, positions read strictly, with a closed schema that requires the build; 3, an exact change's transcript; 6, `genotype`; 8, `other` samples; 9, `list_not_stated`; 11, nulls; 12, the table of all pairs |
| `5ee275b` | lint only, in the tests |
| `47853c7` | descriptions the schema check wants, one of them missing since the first round |

The table of kinds against subjects matches the code as it stood, so no pair changed.

The first round's handoff said the full gate had passed on `4743d10`. It had not: that gate failed at the public schema check, on the description of a protein.

That round ended at 1280 added lines without tests and generated files, past the 850 the ticket's owner had agreed to. The owner then accepted the size, with two cuts that the third round made.

The tests are in `crates/biodata/tests/values_panel_contracts.rs`. Each valid document reads, writes back the same bytes and matches the published schema. The TypeScript declaration was checked once by hand, by compiling made-up panels against it. Three kinds of document that must fail did: a note beside a position, a position with no build, and an exact change with no transcript.

### Third round

The reviewer confirmed the earlier fixes and asked for four changes and two cuts.

- **Narrower small changes.** `internal_tandem_duplication`, `small_insertion`, `small_deletion` and `other` are kinds of change. They fit the subjects the owner named, and I agree with a tandem duplication on introns, because one can start in an exon and end in the next intron. `PanelChange` is now read like the other choices that hold the source's words, so an unknown kind is refused in the JSON reader's words, not as `wire_enum.unknown`.
- **Long tandem duplications.** One can be longer than a small change, and the documentation says so. Whether a panel that states only `small_change` finds a long one is left to the consumer.
- **Genes.** One symbol with two different NCBI or Ensembl numbers is two genes, unless both have the same HGNC number, which settles it.
- **Methods.** `dna_sequencing` and `rna_sequencing` stand beside `sequencing`.
- **Null readers, cut.** The choices have ordinary derived readers. They still refuse a name that holds a value it doesn't take, two names in one object, a missing value and an unknown name, and a test covers these. A name that takes no value now also reads from `{"ongoing": null}`, and a band reads a null `band` or `sub` as left out. Neither loses meaning, and the published panel schema still refuses the first. Positions still refuse nulls and unknown fields.
- **Capitals, cut.** Only genes and exact changes are compared without regard to capitals. The owner's list of cuts names clones, methods, parts and scores. Protein names and other samples went with them, because the owner keeps the comparison for genes and exact changes alone.

The code is now 1131 added lines without tests and generated files.

**Later work,** left out of this ticket: repeat expansions, which no kind of change names yet.
