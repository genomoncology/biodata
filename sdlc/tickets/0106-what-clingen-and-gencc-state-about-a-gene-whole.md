# 0106 — What ClinGen and GenCC state about a gene, whole

Status: OPEN.

Wave A. What two consumers need before they can send ClinGen's and GenCC's records whole.

## Wanted

**Optional:** `GenccSubmission.version` (`disease/curation.rs:57`). A consumer whose index doesn't hold it can't send any of 31,860 statements today.

**Missing:**

| Record | What | Publisher's column |
|---|---|---|
| `GenccSubmission` | Link to the group's page | `submitted_as_public_report_url`, filled in 14,431 rows |
| `ClinGenValidity` | The procedure's version, a fixed form such as `SOP10` | `SOP` |
| `ClinGenGeneDosage` | The disease, a checked ID | `Haploinsufficiency Disease ID`. There is none for one copy more |
| Dosage | One record with score, words, papers and disease for both directions, instead of two types | the same file |

**Text that is a thing:**

- Dates: `classification_date` (`disease/curation.rs:32`), `evaluated_date` and `submitted_date` (`:111`, `:117`), `dosage_date` and the region's `date` (`gene/clingen.rs:28`, `:139`) become `PublisherDate`. Some files add a time: say what happens to it.
- Inheritance (`disease/curation.rs:20`, `:87`, `:93`) and validity (`:26`, `:81`) hold the publisher's label and the code. The publisher's identifiers for classification and submitter are checked IDs.
- The dosage score (`gene/clingen.rs:42`, `:149`) is `ClingenDosageScoreCode`. 30 and 40 are codes, not amounts.

**Words to add, with rows:** inheritance HP:0000005 unknown (1,008), HP:0001419 X-linked recessive (59 and 88), HP:0001423 X-linked dominant (49), HP:0012274 paternal imprinting (28), HP:0001450 Y-linked (2), HP:0010984 digenic (1); validity `supportive` (6,538); GenCC's `Disputed Evidence` (307) and `Refuted Evidence` (59) read as `disputed` and `refuted`; dosage "not yet evaluated" (262).

## Proof

- Every row of ClinGen's validity and dosage files and of GenCC's file is read. Counts of what was read, unread and refused, in the ticket.
- Ten rows of each file, compared by eye with the publisher's page.
- Fixtures come only from files whose license allows republishing.

## Type review

To be answered by the builder's team before the build, and decided by BioData's PM: [the five questions](../type-review.md).
