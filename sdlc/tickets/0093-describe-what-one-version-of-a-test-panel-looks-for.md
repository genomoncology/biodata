# 0093 — Describe what one version of a test panel looks for

Status: OPEN.

## Outcome

A program can say exactly what one version of a laboratory test panel looks for, in BioData's own values. A consumer that reads "nothing found" can then tell "tested, not found" from "never tested". BioData states the panel's content. Deciding whether a panel covers a given rule stays with the consumer.

## Starts from

BioData has no such type. The GTR records in `crates/biodata/src/diagnostic/gtr.rs` hold a registry's gene list, but not the kind of change, the part of the gene, the sample or the method.

## Behavior

**A panel version** states: laboratory, name, version, the dates it was in use, the samples it runs on, the document its list came from with the date that was checked, and its targets.

**A target** states:

| Part | What it can say |
|---|---|
| Kind of change | small change, copy gain, copy loss, copy number with no direction stated, exon skipping, rearrangement, expression, methylation, chromosome change, drug-metabolism genotype, or a score for the whole sample |
| What it is on | a gene; a gene's exons or codons, with their transcript when the source names one; one exact change, held in BioData's own alteration value; a named part that is no exon, such as a promoter; a stretch of positions with its build; one gene rearranged with any partner; a definite pair of genes; a stretch of chromosome bands; a protein; or, for a whole-sample score, the score's name |
| How much of the gene | the whole gene, its coding exons, or only part of it with no word on which part |
| Method | such as sequencing or a stain, with the antibody clone |
| Detection limit | the lowest detectable fraction |

**The sample** states what it is and what a result on it speaks for: tumor tissue, tumor DNA in blood, blood or marrow of a blood cancer, or a sample taken for inherited changes. A panel run on one doesn't speak for another. Every target is read on every sample the panel lists; a product that reads fewer genes in normal tissue than in tumor is two panel versions.

**Not stated.** Every part a source may leave out can say so, and it reads and writes as such. No reader or constructor fills it in, and no default stands for it. A gene listed with no word on how much of it is read says "not stated", never "whole gene".

**Refused,** each with a stable code:

- a target whose kind and subject don't fit, such as a stain on a stretch of positions;
- an exon or codon range that runs backwards;
- positions with no build;
- a panel with no targets, unless it says that it has no fixed list, as a test made for one patient does;
- the same target twice;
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
