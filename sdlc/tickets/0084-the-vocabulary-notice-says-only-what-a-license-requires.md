# 0084 — The vocabulary notice says only what a license requires

Status: COMPLETE.
Landed: 1ca841b77f2a125f804affd6c1cd56fb458dec84

## Outcome

`crates/biodata/NOTICE.md` is under 15 lines and credits only text or code we copied, or a source whose license asks for a notice for what we use.

## Why

Ian, 2026-12-19, on the credits: "We're not taking any of their intellectual property. We're just using it as a reference." The notice from 0083 goes further than that. It says part of the crate follows a share-alike license, though we use only code numbers with our own names and descriptions.

## Behavior

1. Remove the statement that BioData follows CC BY-SA 4.0 for Sequence Ontology material. Say only that the numbers refer to that ontology, with a link.
2. Remove entries where we use only a code, a category name or a label, and entries for sources that are CC0 or in the US public domain. That covers the classification, publisher and US government tables and the notation section. Useful links belong in the code comments beside the values they explain.
3. Keep an entry only where we copied text or code, or where the license asks for a notice for what we use. The handoff quotes the license sentence that requires each entry kept. HPO is the likely one.
4. Compare our descriptions for GA4GH and EFO values with the sources. Where one follows the source's wording, rewrite it in our own words and drop the entry. Codes, names and meanings don't change.
5. Remove `LICENSE-Apache-2.0.txt` unless copied text or code remains.
6. Both READMEs say that the code is MIT-licensed, that codes refer to outside vocabularies, and link to the notice. Remove their lists of sources and any claim that part of the crate is outside the MIT license.

## Keeps

Every type, code and JSON value. If a description changes, regenerate the schemas and TypeScript with the repository's scripts.

## Proof

- The packaged crate's file list contains the notice.
- `relay ticket check` passes.

## Defers

- OncoKB descriptions are rewritten in 0081.
- LOINC's required notice arrives with its first code.
