# 0106 — What ClinGen and GenCC state about a gene, whole

Status: OPEN.

Wave A. What two consumers need before they can send ClinGen's validity records and GenCC's statements whole. ClinGen's dosage follows as a ticket of its own once this has landed.

## Wanted

**Optional:** `GenccSubmission.version` (`disease/curation.rs:57`). A consumer whose index doesn't hold it can't send any of 31,860 statements today.

**Missing:**

| Record | What | Publisher's column |
|---|---|---|
| `GenccSubmission` | Link to the group's page | `submitted_as_public_report_url`, filled in 14,431 rows |
| `ClinGenValidity` | The procedure's version, a fixed form such as `SOP10` | `SOP` |

**Text that is a thing:**

- Dates: `classification_date` (`disease/curation.rs:32`), `evaluated_date` and `submitted_date` (`:111`, `:117`) become `PublisherDate`. The day is kept as the publisher wrote it. A time beside it is left out and never converted.
- Inheritance (`disease/curation.rs:20`, `:87`, `:93`) and validity (`:26`, `:81`) hold the publisher's label and the code. The publisher's identifiers for classification and submitter are checked IDs.

**Words to add, with rows:** inheritance HP:0000005 unknown (1,008), HP:0001419 X-linked recessive (59 and 88), HP:0001423 X-linked dominant (49), HP:0012274 paternal imprinting (28), HP:0001450 Y-linked (2), HP:0010984 digenic (1); and GenCC's own list of classifications with its own codes, `GENCC:100001` to `100006`, `100008` and `100009`. `Supportive` (6,538) is GenCC's word and never ClinGen's.

## Proof

- Every row of ClinGen's validity file and of GenCC's file is read. Counts of what was read, unread and refused, in the ticket.
- Ten rows of each file, compared by eye with the publisher's page.
- Fixtures come only from files whose license allows republishing.

## Type review

To be answered by the builder's team before the build, and decided by BioData's PM: [the five questions](../type-review.md).
