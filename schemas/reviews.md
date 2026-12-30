# Reviewed schema changes

Every type-review ruling for a new optional field, changed description, or changed word description goes in this table, with the ticket number (or commit) in `Source`. While that ticket's file exists in `sdlc/tickets/`, its rows count only when its `## Type review` holds `Type review: yes, by ...`; once the ticket lands and its file is removed, the rows continue to count. Any row matching no difference to any commit in [`schemas/pins.json`](pins.json) fails the check so stale rows are removed when pins advance.

| Schema | Path | Change | Older reader misreads | Source | Reason |
|---|---|---|---|---|---|
| `biodata.alteration-scope/1` | `/oneOf/0/properties/coding_span/properties/tilde` | new optional field | no | `46e2ed4` | Only records whether the original text used a tilde rather than a hyphen; an older reader that drops it still reads the same inclusive coding interval. |
| `biodata.copy-change/1` | `/x-enum-descriptions/complete_genomic_loss` | word description | no | `0862076` | Wording fix only (`"Entire genome is absent."` to `"The source reports no copies of the region."`); the wire code keeps the same meaning. |
| `biodata.copy-number-change/1` | `/$defs/CopyChange/x-enum-descriptions/complete_genomic_loss` | word description | no | `0862076` | Wording fix only on embedded `CopyChange`; the wire code keeps the same meaning. |
