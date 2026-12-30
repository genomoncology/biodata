# 0106 — What ClinGen and GenCC state about a gene, whole

Status: COMPLETE.
Landed: 8493cf334b0d04c2ebc3c66efc6adba2a2146adf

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

1. **Does BioData have it already?** Yes. `ClinGenValidity` and `GenccSubmission` stay and are mended. Inheritance and validity use `Term` (label and code), as `Statement` does. New are only the number of ClinGen's procedure and GenCC's list of classifications.

2. **How do FHIR and mCODE say it, and then the others?**
   - *FHIR Genomics Reporting 3.0.0* and *mCODE 4.0.0* have nothing for how well a gene is tied to a disease. For inheritance, FHIR's [Diagnostic Implication](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-diagnostic-implication.html) prefers a [list of HPO codes](https://hl7.org/fhir/uv/genomics-reporting/ValueSet-condition-inheritance-mode-vs.html). We use the same codes; it lacks HP:0000005 (unknown) and HP:0010984 (digenic).
   - *GA4GH VA-Spec 1.1.0* has a draft [`GeneDiseaseValidityProposition`](https://va-spec.ga4gh.org/en/1.1.0/va-standard-profiles/base-profiles/proposition-profiles.html#genediseasevalidityproposition): `subject`, `object`, `modeOfInheritanceQualifier`. Its `Statement` adds `classification`, `specifiedBy` (our `sop`), `reportedIn` (our `report_url`) and dated `contributions`. We keep the publisher's record flat; each field has its place there. *Cat-VRS 1.1.1 and VRS 2.1.1* describe variants only.
   - *They differ on dates:* FHIR R4's [`date`](https://hl7.org/fhir/R4/datatypes.html#date) has no time, VA-Spec's contribution has one. We follow FHIR.

3. **Which real file or consumer needs it?** Two consumers, for ClinGen's validity file (3,548 rows) and GenCC's export (31,860). The examples are real rows. Two things that the files show:
   - **`supportive` is GenCC's word, not ClinGen's.** So GenCC gets its own list, `gencc_classification`, with its own codes (`GENCC:100001` to `100006`, `100008`, `100009` occur). `Disputed Evidence` then needs no translation.
   - **One of the 14,431 links is a text,** "Pseudoautosomal region, recessive". The reader reports it and doesn't send it as a link.

4. **Which fields are optional, and what does empty mean?** GenCC demands only `id`.
   - **A word that we don't know** keeps its label and has no code, in inheritance and in classification.
   - **`sop`** is a checked value, `SOP` and a whole number. It isn't a list: SOP4 to SOP12 occur, and SOP13 will come.
   - **Dates are the day as the publisher wrote it; a time is cut, never converted.** 3,474 ClinGen rows and 30,261 GenCC rows have one. As written, the day is the one in ClinGen's own report link in all 3,474; another time zone would move some. The field's description tells the reader: "The day. A time in the file is left out." One function beside `PublisherDate::from_compact` does it for everybody.
   - **IDs:** `submitter_id` and every `disease_id` become `Curie`, with today's JSON. `classification_id` and `mode_of_inheritance_id` go into the `Term`.
   - **Strings that stay:** the publisher's names for disease, submitter and panel (the file has no ID for the panel), and GenCC's `id` and `version`.

5. **Who has to change when it changes?** From 1 to 2: `clin-gen-validity`, `gencc-submission`. New: the procedure's number, GenCC's list. New words and `sop` and `report_url` raise no number: whoever drops them misreads nothing. One consumer publishes these records, and a reader of a validity or an inheritance takes the label or the code instead of a text. The other replaces its own types.

ClinGen, validity:

```json
{"disease":"BRCA2-related cancer predisposition","mondo_id":"MONDO:0700269","mode_of_inheritance":{"label":"AD","codings":[{"system":"hpo","code":"HP:0000006"}]},"sop":"SOP10","classification":{"label":"Definitive","codings":[{"system":"clingen_gene_validity_2017","code":"definitive"}]},"classification_date":"2024-08-29","expert_panel":"Hereditary Cancer Gene Curation Expert Panel","report_url":"https://search.clinicalgenome.org/kb/gene-validity/CGGV:assertion_4e504fdc-d8b1-474e-8f01-d1b1f8267c79-2024-08-29T170000.000Z"}
```

GenCC, from a consumer that doesn't hold the version:

```json
{"id":"SGC-123066","disease_id":"MONDO:0011584","disease":"Fanconi anemia complementation group D1","classification":{"label":"Definitive","codings":[{"system":"gencc_classification","code":"GENCC:100001"}]},"mode_of_inheritance":{"label":"Autosomal recessive","codings":[{"system":"hpo","code":"HP:0000007"}]},"submitter_id":"GENCC:000112","submitter":"G2P","evaluated_date":"2025-01-28","submitted_date":"2025-07-02","report_url":"https://www.ebi.ac.uk/gene2phenotype/lgd/G2P00807"}
```

Type review: yes, by BioData's PM, December 30, 2026. It joins what was said twice, keeps each publisher's own words with their own codes, and cuts a time without moving the day.

## Where this stands

- Done (2026-12-30): implemented `ClinGenSop`, `GenccClassificationCode` (`gencc_classification`), six `HpoInheritanceCode` additions (and matching `ModeOfInheritance` constants), `PublisherDate::from_date_or_timestamp`, and the reviewed shapes of `ClinGenValidity` and `GenccSubmission`; merged `origin/main` (including tickets 0085 and 0104), regenerated schemas and TypeScript declarations, updated reconciliation and tests, and verified all 3,548 ClinGen validity rows and 31,860 GenCC rows round-trip and validate against their schemas.
- Not done / open: none; all checks pass, including `make check-schema-majors` under ticket 0104's rule.
- Assumed: `ClinGenSop` grammar is `^SOP[1-9][0-9]*$`, `GENCC:100007` is excluded as inactive, `PublisherDate::from_date_or_timestamp` requires `HH:MM:SS` when a time is present, and ClinGen's `UD` maps to `HP:0000005`.

## Report

**What to doubt first:** `ClinGenSop` (`^SOP[1-9][0-9]*$`) refuses `SOP0`, leading zeros, case variants, spaces and decimals, so a future fractional SOP would need a change. `GenccClassificationCode` omits inactive `GENCC:100007`; if an older export emits it, callers keep the label in `Term` with empty `codings`. `PublisherDate::from_date_or_timestamp` requires a full `HH:MM:SS` clock (refusing partial `HH:MM` to `SourceText`) and accepts `T`, `t` or one space; wire JSON remains `PartialDate` or `source_text` only. `ModeOfInheritance` (`inheritance.rs`) also gained the five missing HPO constants to stay aligned with `HpoInheritanceCode` (no schema or JSON change). For `HP:0000005`, `ModeOfInheritance` says that the code alone does not mean undetermined; the `Term` label carries that meaning (`"Unknown"` in GenCC, `"UD"` in ClinGen) beside the code.

**Whole-file counts (2026-12-30, CC0 exports):**

- ClinGen validity (2026-05-04, 3,548 rows): 3,548 read, byte-for-byte JSON round-tripped and schema-valid (example: `BRCA2`/`MONDO:0700269`, `SOP10`, `AD`/`HP:0000006`, `Definitive`/`definitive`, `2024-08-29`; SOP4–SOP12 all read); 0 kept without a code; 0 unread dates (3,474 `Z`-timestamps, 74 local timestamps); 0 refused rows or links.
- GenCC export (2026-12-27, 31,860 rows): 31,860 read, byte-for-byte JSON round-tripped (with and without `version`) and schema-valid (example: `SGC-123066`/`MONDO:0011584`, `Definitive`/`GENCC:100001`, `Autosomal recessive`/`HP:0000007`, `G2P`/`GENCC:000112`, `2025-01-28`, `2025-07-02`); 0 kept without a code; 0 unread dates (30,261 timestamps, 1,599 plain days); 14,430 valid `report_url` links; 1 refused link omitted (`SGC-101959`: `"Pseudoautosomal region, recessive"`); 0 refused rows.
- Spot check: 10 non-OMIM rows of each file checked by eye against raw columns and ClinGen's report-URL dates (including `04:00Z` and `05:00Z` rows that a time-zone shift would move).

**Schemas (new, changed, gone):**

- New (4): `biodata.clin-gen-sop/1`, `biodata.gencc-classification-code/1`, `biodata.clin-gen-validity/2`, `biodata.gencc-submission/2`.
- Gone (2): `biodata.clin-gen-validity/1`, `biodata.gencc-submission/1`.
- Changed in place, same number (21): `biodata.hpo-inheritance-code/1`, `biodata.framework-code/2`, and 19 schemas inlining them (`civic-common-statement/3`, `civic-member/3`, `civic-native-claim/3`, `civic-profile/3`, `civic-statement/4`, `cohort-observation/3`, `curated-implication/3`, `gnomad-counts/3`, `gnomad-population/3`, `population-frequency/10`, `predictor-score/3`, `protein-feature/3`, `statement/9`, `subject/3`, `term/2`, `transcript-consequence/3`, `uniprot-feature/2`, `variant-assertion/4`, `variant-ref/3`). No other schema or unreviewed schema number changed.

**What a consumer has to change:**

- `ClinGenValidity`: pass `Term` for `mode_of_inheritance` and `classification`, `PublisherDate` (`PublisherDate::from_date_or_timestamp`) for `classification_date`, optional `ClinGenSop` for `sop`; readers take `.label` or `.codings` instead of a string.
- `GenccSubmission`: call `GenccSubmission::new(id)` (`version` is now `Option<Text>`), move `classification_id` and `mode_of_inheritance_id` into `Term` codings (`gencc_classification` and `hpo`), parse `disease_id` and `submitter_id` as `Curie`, dates via `PublisherDate::from_date_or_timestamp`, and set optional `report_url` only for valid links.
- Matchers over `HpoInheritanceCode` handle the six added codes; `FrameworkCode` callers handle `GenccClassification` (`FrameworkCode` is `#[non_exhaustive]`).

**What ran and what didn't:**

- Ran and passed: red tests on `main` (all 6 cases failed first), `check-reconciliation.py --merged`, `check-fixture-provenance.py` (26 files), `make check-schema-majors` (3 pinned commits checked against 753 current schemas under ticket 0104; no schema numbers changed because of 0104), `unittest discover -s scripts` (50 tests), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked` (including doctests), `check-macro-callers.py` (`basic`/`serde`/`schema`), `make check-public-schemas` (753 roots, 8,427 descriptions), `make check-crate-alone`, `make check-typescript` (`generate-typescript.py --check` + `tsc --noEmit --strict`), `make check-dependencies` (`cargo-shear`, no issues), and the standalone whole-file proof.
- Didn't run: live network fetch of publisher web pages (spot check compared CSV columns and report-URL dates); single-shot `make gate` (each target ran in parts).
