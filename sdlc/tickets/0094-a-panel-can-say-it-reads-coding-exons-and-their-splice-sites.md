# 0094 — A panel can say it reads coding exons and their splice sites

Status: COMPLETE.
Landed: 4eee5e64045cabb08d94cf78f3938d7a4f60b647

**Files:** `crates/biodata/src/panel/subject.rs`, its tests, schemas, bindings and panel documentation.

**Outcome.** A panel version can say that a test reads a gene's coding exons and the splice sites beside them.

## Why

`PanelExtent` has `whole_gene`, `coding_exons` and `part_not_named`. Many sequencing tests read each coding exon and a few bases of the intron on both sides, and their documents say so. Today such a test must be recorded as `coding_exons`, which leaves the splice sites out, or as `whole_gene`, which claims the introns. A program that asks "was every mutation in this gene looked for?" then gets a needless "can't tell", or a wrong yes.

## Build

Add one value to `PanelExtent`: `coding_exons_and_splice_sites`. It means every coding exon and the splice sites next to them, the two bases of the intron on each side. It promises nothing further into the intron, and nothing about untranslated exons. A test that states a wider margin still fits, because the value says the least that was read.

Say in the documentation of `coding_exons` that it doesn't include splice sites, and that a source which doesn't mention them must be recorded as `coding_exons`.

The type is already an extension point, so this is an added value, not a new major version. Regenerate the schemas and bindings.

## Done when

- A made-up panel with this extent reads and writes unchanged, in Rust and through the bindings.
- The pairs table that says which kinds of change fit which subjects covers it, with the same answers as `coding_exons`.
- Schema compatibility and every other gate pass.

**Not here:** a number of bases for the margin. Add it when a real source needs it.
