# HGVS nucleotide changes

These examples are synthetic or use public names from the ticket, under MIT.

## What does an exact DNA repeat say?

Keep the written position or range. A single position needs a unit. A range may omit it. If the span is known, it must fit a whole number of stated units. The count gives the total in the described sequence. It tells us nothing about the number in the reference.

| HGVS | Answer | Written back as | Says |
|---|---|---|---|
| `NM_003491.4:c.586GAG[1]` | read | `NM_003491.4:c.586GAG[1]` | `position = 586`<br>`repeat.unit = GAG`<br>`repeat.count = 1` |
| `NM_002111.8:c.52CAG[20]` | read | `NM_002111.8:c.52CAG[20]` | `position = 52`<br>`repeat.unit = CAG`<br>`repeat.count = 20` |
| `NC_000004.12:g.3074877CAG[20]` | read | `NC_000004.12:g.3074877CAG[20]` | `number = 3074877`<br>`repeat.unit = CAG`<br>`repeat.count = 20` |
| `NM_003491.4:c.586_588[1]` | read | `NM_003491.4:c.586_588[1]` | `range.first.anchor.position = 586`<br>`range.second.anchor.position = 588`<br>`repeat.unit = not given`<br>`repeat.count = 1` |
| `g.586[1]` | not supported | — | `code = hgvs.repeat.unsupported`<br>`at = [` |
| `n.7_12AT[8]` | read | `n.7_12AT[8]` | `repeat.unit = AT`<br>`repeat.count = 8` |
| `n.7_11AT[8]` | not valid | — | `code = hgvs.edit.invalid`<br>`at = the end` |

## Which units and counts can we read?

Use uppercase DNA letters, including ambiguity codes. In coding sequence a stated unit must be a multiple of three bases long. Introns and untranslated regions can have shorter units. Read one positive decimal count through 4294967295, without leading zeros. A repeat also needs unpadded coordinates and offsets so the spelling survives.

| HGVS | Answer | Written back as | Says |
|---|---|---|---|
| `c.88T[14]` | not supported | — | `code = hgvs.repeat.unsupported`<br>`at = [` |
| `c.88+2T[14]` | read | `c.88+2T[14]` | `offset = 2`<br>`repeat.unit = T` |
| `c.-128GGC[69]` | read | `c.-128GGC[69]` | `repeat.count = 69` |
| `c.*5CA[3]` | read | `c.*5CA[3]` | `repeat.unit = CA` |
| `m.13NR[2]` | read | `m.13NR[2]` | `repeat.unit = NR` |
| `g.13NR[0]` | not supported | — | `code = hgvs.repeat.unsupported`<br>`at = [` |
| `g.13NR[02]` | not supported | — | `code = hgvs.repeat.unsupported`<br>`at = [` |
| `g.013NR[2]` | not supported | — | `code = hgvs.repeat.unsupported`<br>`at = [` |
| `c.88+02T[14]` | not supported | — | `code = hgvs.repeat.unsupported`<br>`at = [` |
| `g.13NR[?]` | not supported | — | `code = hgvs.repeat.unsupported`<br>`at = [` |
| `g.13NR[(20_30)]` | not supported | — | `code = hgvs.repeat.unsupported`<br>`at = [` |
