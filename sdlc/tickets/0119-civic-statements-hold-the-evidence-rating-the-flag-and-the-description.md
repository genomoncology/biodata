# 0119 — CIViC statements hold the evidence rating, the flag and the description

Status: COMPLETE.
Landed: cd0c0149788d9739d6e8316f46c8887b0fa310a6

## Problem

`CivicStatement` (`crates/biodata/src/variant/statement/civic.rs`) has no fields for CIViC's evidence star rating, open-flag indicator or prose statement. On real CIViC entries such as `EID7066` (`RET` Fusion, `rating: 4`, `is_flagged: false`), `EID2232` (`KRAS` G12V, unrated) and `AID41` (`VHL` L184P, `is_flagged: true`), consumers must drop CIViC's curator quality score, curator warning flag and evidence statement prose.

## Wanted

- Add checked `CivicRating` (`u8` constrained to `1..=5`, refusing `0` and `> 5` with a stable refusal code) with JSON schema integer `minimum: 1, maximum: 5`.
- Add three optional fields to `CivicStatement` (`variant/statement/civic.rs`), matching CIViC's GraphQL names:
  - `pub rating: Option<CivicRating>` (`evidenceRating` in GraphQL / `rating` in TSV): omitted on assertions and on unrated evidence items (45 of 5,067 accepted evidence items).
  - `pub flagged: Option<bool>` (`flagged` in GraphQL / `is_flagged` in TSV): `None` = not stated, `Some(false)` = explicitly unflagged, `Some(true)` = open curator flag. Never serialize `None` as `false` and never skip `Some(false)`.
  - `pub description: Option<Markdown>` (`description` in GraphQL / `evidence_statement` in evidence TSV / `assertion_description` in assertion TSV): retains paragraph line breaks (`\n`, `\r`, `\t`), matching trials' descriptions, and refuses empty or blank values.
- `biodata.civic-statement` already went from `/4` to `/5` since the last joint move and doesn't rise a second time. This change alone would need the rise, because an older reader that drops `"flagged": true` loses an active curator warning on an otherwise `ACCEPTED` claim.

## Proof

- Fails first: `CivicStatement` round-trips `EID7066` (`rating: 4`, `flagged: false`, `description`), `EID2232` (no `rating`, `flagged: false`), `AID41` (`flagged: true`, no `rating`), and `AID103` (multi-line paragraph prose from CIViC's live GraphQL reply, retaining `\n\n` verbatim).
- Fails first: `CivicRating::new(0)` and `CivicRating::new(6)` (and JSON `"rating": 0`, `"rating": 6`) are refused with a stable code, and empty or blank `"description"` (`""`, `"   "`, `"\n\n"`, `"\t  \n"`) is refused.
- Fails first: `flagged: Some(false)` writes `"flagged": false`, whereas `flagged: None` omits `"flagged"`.
- Unchanged: every existing `CivicStatement` JSON without these fields reads with `None` for all three and writes the exact same JSON.

## Type review

1. **Does BioData have it already?** No. `CivicStatement` (`civic.rs`) has no rating, flag or description field. `CuratedImplication.description` (`curated.rs`) belongs to a separate curated-KB record.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 ([Therapeutic Implication](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-therapeutic-implication.html)) and mCODE 4.0.0 have no CIViC star rating or curator-flag field (`Observation.note` holds general narrative prose). GA4GH VA-Spec 1.1.0 ([Statement](https://va-spec.ga4gh.org/en/1.1.0/core-information-model/entities/information-entities/statement.html)) has `description` on `Statement` but no 1–5 curation rating or flag boolean. CIViC's GraphQL schema ([`evidence_item_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/entities/evidence_item_type.rb), [`assertion_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/entities/assertion_type.rb)) defines `evidenceRating`, `flagged` and `description`.
3. **Which real file or consumer needs it?** Two consumers indexing CIViC CC0 nightly summaries (2026-12-30). In [`nightly-ClinicalEvidenceSummaries.tsv`](https://civicdb.org/downloads/nightly/nightly-ClinicalEvidenceSummaries.tsv) (5,067 rows): `rating` is `3` (2,184), `2` (1,219), `4` (1,105), `1` (304), `5` (210), empty (45); `is_flagged` is `false` (4,882), `true` (185); `evidence_statement` is nonempty on all 5,067 rows. In [`nightly-AssertionSummaries.tsv`](https://civicdb.org/downloads/nightly/nightly-AssertionSummaries.tsv) (235 rows): `is_flagged` is `false` (200), `true` (35, e.g. `AID41`).
4. **Which fields are optional, and what does empty mean?** All three are optional; absent means not stated or not applicable (assertions have no star rating). None of the three is a closed word list: `description` (`Markdown`) keeps curator prose with paragraph line breaks verbatim (refusing empty or blank values and escaping unsafe non-whitespace controls), `flagged` is boolean, and an out-of-range integer on `CivicRating` is refused rather than dropped as unrated.
5. **Who has to change when it changes?** `rating` and `description` could be dropped without misreading, but dropping `"flagged": true` hides an open curator dispute on an accepted item; therefore the change belongs to `biodata.civic-statement/5`, which has been open since the last joint move and doesn't rise again, and `biodata.civic-rating/1` is published. Consumers publishing `CivicStatement` adopt `/5`.

Type review: yes, by BioData's PM, December 30, 2026. Three facts that CIViC states and that had no home; an open flag on an accepted item can change a reader's judgment, so the number goes up.

## Where this stands

- Done: added checked `CivicRating` (`u8` in `1..=5`, refusing `0` and `> 5` with `Error::CivicRatingRange` / `civic.rating.range`) in `crates/biodata/src/civic_rating.rs` re-exported from `crates/biodata/src/lib.rs`, added optional `rating`, `flagged` and `description: Option<Markdown>` to `CivicStatement` in `crates/biodata/src/variant/statement/civic.rs`, added CC0 CIViC fixtures (`EID7066`, `EID2232`, `AID41`, and multi-line `AID103`) with `provenance.toml`, verified all 5,307 live accepted CIViC entries from `https://civicdb.org/api/graphql` (0 refused and 0 changed by `Markdown`), updated contract tests, `sdlc/designs/2026-10-28-reconciliation.md`, `schemas/reviews.md`, schemas (`biodata.civic-rating/1` and `biodata.civic-statement/5`) and TypeScript bindings, and passed `make gate`.
- Not done: consumers publishing `CivicStatement` still need to adopt `biodata.civic-statement/5` and populate `rating`, `flagged` and `description`.
- Assumed / got in the way: placed `CivicRating` in `crates/biodata/src/civic_rating.rs` (re-exported from `lib.rs`, matching `clinvar_value.rs` and `number.rs`) so `variant/statement/mod.rs` stayed untouched. Live GraphQL inspection revealed 282 accepted records with paragraph line breaks (`\n`), requiring `Option<Markdown>` instead of `Option<Text>`.

## Report

**What to doubt first:** `CivicStatement.description` uses `Markdown` (`biodata.markdown/2`), which retains `\n`, `\r`, `\t` and edge whitespace verbatim, refuses empty or whitespace-only text (`text.empty`), and escapes any other unsafe C0/C1/DEL/bidi control character as `\u{xxxx}` rather than dropping the record. Its JSON Schema rejects `""` and unsafe controls, while whitespace-only strings (`"   "`, `"\n\n"`) remain parser-enforced (`Error::TextEmpty`). `CivicRating` uses `Error::CivicRatingRange` (`civic.rating.range`) on the existing `#[non_exhaustive]` `Error` enum rather than introducing a separate error type.

**Counts from CIViC live GraphQL API (`https://civicdb.org/api/graphql`, CC0-1.0, queried sequentially page by page on 2026-12-30):**
- `assertions(status: ACCEPTED)` (235 items, 3 pages): `description` present on all 235 (max 1,746 chars); `Markdown` refuses **0** and changes **0**; **7** have `\n` line breaks (IDs `60`, `103`, `166`, `201`, `209`, `252`, `271`; 0 `\r`, 0 `\t`, 0 leading/trailing whitespace); `flagged` is `false` (200), `true` (35).
- `evidenceItems(status: ACCEPTED)` (5,072 items, 51 pages): `description` present on all 5,072 (max 3,318 chars); `Markdown` refuses **0** and changes **0**; **275** have `\n` line breaks (0 `\r`, 0 `\t`, 1 with leading/trailing whitespace); `evidenceRating` is `1` (304), `2` (1,219), `3` (2,188), `4` (1,106), `5` (210), `null` (45), 0 out of range; `flagged` is `false` (4,887), `true` (185).
- Total across all 5,307 live accepted CIViC entries: `Markdown` refuses **0** and changes **0** (whereas `Text` would have refused 282 multi-line descriptions and trimmed 1).

**Counts from CIViC CC0 nightly TSV summaries:**
- `nightly-ClinicalEvidenceSummaries.tsv`: 5,067 accepted rows; `rating` is `1` (304), `2` (1,219), `3` (2,184), `4` (1,105), `5` (210), empty (45), 0 out of range; `is_flagged` is `false` (4,882), `true` (185); `evidence_statement` has 0 empty, 0 control/bidi characters (flattened to single lines in TSV).
- `nightly-AssertionSummaries.tsv`: 235 accepted rows; `is_flagged` is `false` (200), `true` (35); `assertion_description` has 0 empty, 0 control/bidi characters.

**Schemas changed:** 1 new schema (`biodata.civic-rating/1`) and 1 updated schema (`biodata.civic-statement/5`, adding optional `rating`, `flagged`, `description` referencing `#/$defs/Markdown`, and `$defs/CivicRating` + `$defs/Markdown`), plus `schemas/ids.json`, `schemas/reviews.md` (3 rows under `biodata.civic-statement/4`, source `0119`, with `flagged` marked `Older reader misreads: yes`), `crates/biodata/schemas/`, and `bindings/typescript/`. `biodata.civic-statement` stayed at `/5` because `/5` was already opened past pinned `/4` in ticket `0112`.

**What a consumer has to change:** Adopt `biodata.civic-statement/5`; map CIViC `evidenceRating`/`rating` to `Option<CivicRating>` (omitting unrated evidence items and assertions), `flagged`/`is_flagged` to `Option<bool>` (preserving `Some(false)` vs `None`), and `description`/`evidence_statement`/`assertion_description` to `Option<Markdown>`.

**What ran and what didn't:** Before any production code, 3 wire-level tests failed red while 5 existing `civic_statement` tests passed green; before switching `description` from `Text` to `Markdown`, `aid103_round_trips_multiline_paragraph_description` failed red with `Error("text.control")` while 10 existing tests passed. After switching to `Option<Markdown>`, `--no-default-features` and `--no-default-features --features serde` checked cleanly, `make update-schemas` and `make update-typescript` regenerated `biodata.civic-statement/5` and its TypeScript binding, `make gate` passed in full (`check-reconciliation.py --merged`: 863 public items, 0 problems; `check-fixture-provenance.py`: 27 data files; script `unittest`: 51 tests; `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; `cargo test --workspace --all-features --locked` including 11/11 `civic_statement` tests; `check-macro-callers.py`: basic/serde/schema; `check-public-schemas`: 762 roots, 8,756 properties; `check-crate-alone`; `check-typescript`: 762 roots + `tsc --strict`; `cargo-shear`: 0 issues), full-history `check-schema-majors.py` checked 3 pinned commits against 762 schemas, all 5,307 live accepted CIViC GraphQL entries were scanned sequentially (0 refused, 0 changed by `Markdown`), and `public-scan --diff origin/main` reported 0 findings. Submitted and rejected (non-accepted) CIViC GraphQL entries and downstream consumer migrations were not checked.
