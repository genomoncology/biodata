# Pages that say what BioData decides

Each page here answers plain questions about one kind of value. Its tables are the tests: `crates/biodata/tests/specs.rs` runs every row of every page, this one too.

- [Alteration names](alteration-names.md)
- [HGVS nucleotide changes](nucleotide-changes.md)
- [Vocabularies](vocabularies.md): terms, what is above, under and apart from them, and their other names
- [Kinds of change](kinds-of-change.md): which kinds a test for one covers, and which can be the same change

## Read a page

Start with a section's question and its rule. The table then shows the example that decides it, beside the nearest one that changes the answer.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `GENE Loss` | read | `GENE Loss` | `category = loss` |
| `GENE Inversion` | not supported | — | `code = alteration.inversion.unsupported`<br>`at = Inversion` |

## Add a row

Write what you expect before you run it. If the code answers otherwise, one of them is wrong. Find out which, and don't bend the page to fit.

Make up the example, or use a well-known public name. Copy none from a licensed standard.

### To a page of names

1. Use `HGVS` for the first heading to run the strict HGVS reader or `Name` for alteration names. Keep the other three headings as they are. Put a name, a spelling and each part in backticks, and `<br>` between parts.
2. The answer is `read`, `not supported` or `not valid`. A refused name has a dash (—) under **Written back as**, and exactly a `code` and an `at` under **Says**.
3. A part is the end of its path in the value's JSON, with enough of the path to pick out one part. Items in a list are called `first`, `second`, `third` and `fourth`.
4. Use `not given` only for a part that another row of the same table has. Otherwise a misspelled part would always pass.

### To the page of vocabularies

1. Keep the headings and the wording of each question as they are. Put every term in backticks, and a comma between terms in a list.
2. A table of questions is about the last vocabulary above it. So is a table that says why one is refused, or lists every name.
3. A question can use a term the vocabulary doesn't have. The answer then has to say so.

### To the page of kinds of change

1. A new kind gets the next number, a row in the list of kinds, and a row and a column in both big tables.
2. Every pair is in exactly one row of the reasons for each question. `the same kind`, `every kind` and `any other pair` stand for the pairs they name.
3. Every reason has a source someone opened, or "Ours".

## Run it

`cargo test -p biodata --test specs`

`make gate` runs it too. A failure names the page, the line and the name.
