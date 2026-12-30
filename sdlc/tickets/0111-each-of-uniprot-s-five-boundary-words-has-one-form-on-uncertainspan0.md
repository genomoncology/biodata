# 0111 — Each of UniProt's five boundary words has one form on UncertainSpan0

Status: OPEN.

Wave A.

## Problem

`UncertainSpan0` (`crates/biodata/src/uncertain.rs`) models three of UniProt's five `positionType/@status` values—`certain` (`{"min":n,"max":n}`), `less than` (`{"max":n}`) and `greater than` (`{"min":n}`)—but cannot represent the other two. It requires both `start` and `end` (refusing 224 human Swiss-Prot `status="unknown"` features such as `Q8NFV4` `ABHD11` transit peptide `<begin position="1"/><end status="unknown"/>` and chain `PRO_0000281003` `<begin status="unknown"/><end position="306"/>`), and it collapses `status="uncertain"` (JSON `modifier="UNSURE"`, e.g. `O14514` `ADGRB1` chain `PRO_0000441804` `<begin position="31"/><end position="327" status="uncertain"/>`) into an exact end. Adding a parallel `start_status`/`end_status` field on `UniProtFeature` would duplicate `less than`, `greater than` and `unknown` and permit self-contradictory spans.

## Wanted

- Change `UncertainSpan0` (`uncertain.rs`) so `start` and `end` are `Option<Bound>`, omitting an unknown end on the wire and refusing `(None, None)` with a stable refusal code. Keep ordering checks (`start.min <= end.max`) whenever both ends are present, keep zero-position refusal in `from_inclusive`, and keep `Bound` itself strict (`Bound::new(None, None)` still refused so `CopyNumberCount.copies` never accepts an empty bound).
- Add `start_approximate: bool` and `end_approximate: bool` on `UncertainSpan0`, omitted when `false` and validated in Rust constructors and JSON `TryFrom`: refuse `start_approximate == true` unless `start` is `Some(bound)` with `bound.min() == bound.max()` (and identically for `end_approximate` and `end`), because an unknown, one-sided (`less than`/`greater than`) or ranged end cannot also be an approximate point.
- Do not add `start_status`/`end_status` to `UniProtFeature`: each of UniProt's five words (`certain`, `less than`, `greater than`, `uncertain`, `unknown`) has exactly one form on `UncertainSpan0`.
- Update `schema_compat/uncertain_span0.rs` (`anyOf: [{"required":["start"]},{"required":["end"]}]`, plus optional `start_approximate`/`end_approximate`). Per the 2026-12-30 pre-1.0 ruling on frozen types, every existing exact, ranged or one-sided `UncertainSpan0` reads to the same value and writes identical JSON.

## Proof

- Fails first: `UncertainSpan0` and `UniProtFeature` round-trip all five UniProt boundary kinds—including `Q8NFV4` transit peptide (`{"start":{"min":0,"max":0}}`, unknown end), `Q8NFV4` chain `PRO_0000281003` (`{"end":{"min":306,"max":306}}`, unknown start), and `O14514` chain `PRO_0000441804` (`end_approximate: true`, exact start `31`, uncertain end `327`).
- Fails first: Rust constructors and JSON deserialization refuse `(None, None)` / `{}`, `Bound::new(None, None)`, and `end_approximate: true` when `end` is absent (`unknown`), one-sided (`{"min":117}`, `greater than`, as on `P01742`), or a non-point range (`{"min":320,"max":330}`).
- Unchanged: every existing `UncertainSpan0` with both ends (`certain`, ranged, `less than`, `greater than`) reads with `*_approximate == false` and writes byte-for-byte identical JSON; reversed bounds and 1-based zero remain refused.

## Type review

1. **Does BioData have it already?** Partially. `UncertainSpan0` (`uncertain.rs`) already encodes `certain`, `less than` and `greater than` via `Bound`, leaving only `unknown` and `uncertain` unrepresentable. Adding status fields on `UniProtFeature` would create a second way to state inequalities and unknown ends.
2. **How do FHIR and mCODE say it, and then the others?** FHIR Genomics Reporting 3.0.0 and mCODE 4.0.0 do not model UniProt protein feature spans. GA4GH VRS 2.1.1 ([`SequenceLocation`](https://vrs.ga4gh.org/en/2.1.1/concepts/Location/SequenceLocation.html)) makes `start` and `end` optional (`Option<int | Range>`) while keeping `[null, null]` invalid—the exact unknown-end rule adopted here—and has no approximate-point flag. UniProt's [`uniprot.xsd`](https://ftp.uniprot.org/pub/databases/uniprot/current_release/knowledgebase/complete/uniprot.xsd) (2026-11-04, `positionType/@status`, CC BY 4.0) defines all five values (`certain` default, `uncertain`, `less than`, `greater than`, `unknown`); UniProt REST JSON ([`O14514.json`](https://rest.uniprot.org/uniprotkb/O14514.json), [`P01742.json`](https://rest.uniprot.org/uniprotkb/P01742.json)) uses `EXACT`, `UNSURE`, `OUTSIDE`, `UNKNOWN`.
3. **Which real file or consumer needs it?** Two consumers reading UniProt human Swiss-Prot XML ([`uniprot_sprot_human.xml.gz`](https://ftp.uniprot.org/pub/databases/uniprot/current_release/knowledgebase/taxonomic_divisions/uniprot_sprot_human.xml.gz), CC BY 4.0, 2026-11-04). In the first 2,171 human entries: `certain` (155,283), `unknown` (19: 11 `end`, 8 `begin`, all 19 lacking `position`, zero features with both unknown, e.g. `Q8NFV4`), `uncertain` (6: 4 `end`, 2 `begin`, all 6 carrying a `position`, e.g. `O14514`, `Q9Y653`). Across all human entries a consumer observed 224 `unknown`, 26 `uncertain`, 412 `greater than` and 45 `less than`.
4. **Which fields are optional, and what does empty mean?** `start` and `end` are each optional (never both absent); an omitted end means the source states no coordinate (`unknown`). `start_approximate` and `end_approximate` default to `false` and are omitted on exact, ranged or open ends (`certain` is UniProt XSD's default). No plain string is added.
5. **Who has to change when it changes?** Relaxing `required: ["start","end"]` and adding `*_approximate` (which an older reader dropping it would misread as exact) bumps all 9 schemas embedding `UncertainSpan0` once above `schemas/pins.json`: `biodata.uncertain-span0/1` to `/2`, `biodata.uncertain-location/1` to `/2`, `biodata.uniprot-feature/2` to `/3`, `biodata.protein-feature/3` to `/4`, `biodata.protein-domain-fragment/1` to `/2`, `biodata.interpro-domain-location/1` to `/2`, `biodata.interpro-domain-match/2` to `/3`, `biodata.copy-number-count/1` to `/2`, and `biodata.copy-number-change/1` to `/2`. Rust callers reading `span.start()`/`span.end()` handle `Option<Bound>`.

Type review: yes, by BioData's PM, December 30, 2026. Two of UniProt's five words had no form and one was read as exact; the flags are refused wherever the end already states its uncertainty, so nothing can be said twice.
