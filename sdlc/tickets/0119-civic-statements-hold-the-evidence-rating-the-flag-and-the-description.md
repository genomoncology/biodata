# 0119 — CIViC statements hold the evidence rating, the flag and the description

Status: OPEN.

## Problem

`CivicStatement` (`crates/biodata/src/variant/statement/civic.rs`) has no fields for CIViC's evidence star rating, open-flag indicator or prose statement. On real CIViC entries such as `EID7066` (`RET` Fusion, `rating: 4`, `is_flagged: false`), `EID2232` (`KRAS` G12V, unrated) and `AID41` (`VHL` L184P, `is_flagged: true`), consumers must drop CIViC's curator quality score, curator warning flag and evidence statement prose.

## Wanted

- Add checked `CivicRating` (`u8` constrained to `1..=5`, refusing `0` and `> 5` with a stable refusal code) with JSON schema integer `minimum: 1, maximum: 5`.
- Add three optional fields to `CivicStatement` (`variant/statement/civic.rs`), matching CIViC's GraphQL names:
  - `pub rating: Option<CivicRating>` (`evidenceRating` in GraphQL / `rating` in TSV): omitted on assertions and on unrated evidence items (45 of 5,067 accepted evidence items).
  - `pub flagged: Option<bool>` (`flagged` in GraphQL / `is_flagged` in TSV): `None` = not stated, `Some(false)` = explicitly unflagged, `Some(true)` = open curator flag. Never serialize `None` as `false` and never skip `Some(false)`.
  - `pub description: Option<Text>` (`description` in GraphQL / `evidence_statement` in evidence TSV / `assertion_description` in assertion TSV).
- `biodata.civic-statement` already went from `/4` to `/5` since the last joint move and doesn't rise a second time. This change alone would need the rise, because an older reader that drops `"flagged": true` loses an active curator warning on an otherwise `ACCEPTED` claim.

## Proof

- Fails first: `CivicStatement` round-trips `EID7066` (`rating: 4`, `flagged: false`, `description`), `EID2232` (no `rating`, `flagged: false`), and `AID41` (`flagged: true`, no `rating`).
- Fails first: `CivicRating::new(0)` and `CivicRating::new(6)` (and JSON `"rating": 0`, `"rating": 6`) are refused with a stable code, and `"description": ""` is refused.
- Fails first: `flagged: Some(false)` writes `"flagged": false`, whereas `flagged: None` omits `"flagged"`.
- Unchanged: every existing `CivicStatement` JSON without these fields reads with `None` for all three and writes the exact same JSON.

## Type review

1. **Does BioData have it already?** No. `CivicStatement` (`civic.rs`) has no rating, flag or description field. `CuratedImplication.description` (`curated.rs`) belongs to a separate curated-KB record.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 ([Therapeutic Implication](https://hl7.org/fhir/uv/genomics-reporting/StructureDefinition-therapeutic-implication.html)) and mCODE 4.0.0 have no CIViC star rating or curator-flag field (`Observation.note` holds general narrative prose). GA4GH VA-Spec 1.1.0 ([Statement](https://va-spec.ga4gh.org/en/1.1.0/core-information-model/entities/information-entities/statement.html)) has `description` on `Statement` but no 1–5 curation rating or flag boolean. CIViC's GraphQL schema ([`evidence_item_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/entities/evidence_item_type.rb), [`assertion_type.rb`](https://github.com/griffithlab/civic-v2/blob/main/server/app/graphql/types/entities/assertion_type.rb)) defines `evidenceRating`, `flagged` and `description`.
3. **Which real file or consumer needs it?** Two consumers indexing CIViC CC0 nightly summaries (2026-12-30). In [`nightly-ClinicalEvidenceSummaries.tsv`](https://civicdb.org/downloads/nightly/nightly-ClinicalEvidenceSummaries.tsv) (5,067 rows): `rating` is `3` (2,184), `2` (1,219), `4` (1,105), `1` (304), `5` (210), empty (45); `is_flagged` is `false` (4,882), `true` (185); `evidence_statement` is nonempty on all 5,067 rows. In [`nightly-AssertionSummaries.tsv`](https://civicdb.org/downloads/nightly/nightly-AssertionSummaries.tsv) (235 rows): `is_flagged` is `false` (200), `true` (35, e.g. `AID41`).
4. **Which fields are optional, and what does empty mean?** All three are optional; absent means not stated or not applicable (assertions have no star rating). None of the three is a closed word list: `description` (`Text`) keeps any curator prose verbatim, `flagged` is boolean, and an out-of-range integer on `CivicRating` is refused rather than dropped as unrated.
5. **Who has to change when it changes?** `rating` and `description` could be dropped without misreading, but dropping `"flagged": true` hides an open curator dispute on an accepted item; therefore the change belongs to `biodata.civic-statement/5`, which has been open since the last joint move and doesn't rise again, and `biodata.civic-rating/1` is published. Consumers publishing `CivicStatement` adopt `/5`.

Type review: yes, by BioData's PM, December 30, 2026. Three facts that CIViC states and that had no home; an open flag on an accepted item can change a reader's judgment, so the number goes up.
