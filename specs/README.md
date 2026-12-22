# Pages that say what BioData decides

Each page here answers plain questions about one kind of value. Its tables are the tests: `crates/biodata/tests/specs.rs` runs every row of every page, this one too.

- [Alteration names](alteration-names.md)

## Read a page

Start with a section's question and its rule. The table then shows the example that decides it, beside the nearest one that changes the answer.

| Name | Answer | Written back as | Says |
|---|---|---|---|
| `GENE Loss` | read | `GENE Loss` | `category = loss` |
| `GENE Inversion` | not supported | — | `code = alteration.inversion.unsupported`<br>`at = Inversion` |

## Add a row

1. Write what you expect before you run it. If the code answers otherwise, one of them is wrong. Find out which, and don't bend the page to fit.
2. Keep the four headings as they are. Put a name, a spelling and each part in backticks, and `<br>` between parts.
3. The answer is `read`, `not supported` or `not valid`. A refused name has a dash (—) under **Written back as**, and exactly a `code` and an `at` under **Says**.
4. A part is the end of its path in the value's JSON, with enough of the path to pick out one part. Items in a list are called `first`, `second`, `third` and `fourth`.
5. Use `not given` only for a part that another row of the same table has. Otherwise a misspelled part would always pass.
6. Make up the example, or use a well-known public name. Copy none from a licensed standard.

## Run it

`cargo test -p biodata --test specs`

`make gate` runs it too. A failure names the page, the line and the name.
