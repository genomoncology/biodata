# 0071 — A cited reference is not called classification support

Status: COMPLETE.
Landed: 58450591e448d708e3b2a5d51ac733e8f5a82a13

## Outcome

A source reference can say the publisher cited it without stating that it supports the classification: the reference role gains `cited`, and a reference keeps the publisher's own citation type and abbreviation as text, so a consumer never has to call a practice guideline or a general citation "classification support".

## Why

The BioData 1.0 second re-review (2026-12-13, rank 1, High): ClinVar attaches some citations directly to a submission with a stated type (`practice guideline`, `general`) and no statement that they support the classification, e.g. SCV000893740 cites "ACMG, 2015" (PMID 25741868, PMC4544753, DOI 10.1038/gim.2015.30) as a practice guideline, and SCV000301436 cites PMID 27495310 as `general`. `SourceReferenceRole` offers only `classification_support` and `method`, and the 2026-12-13 public-type decision freezes closed enums at 1.0, so a third role added later would be a breaking change.

## Decisions

- PM decision 2026-12-13, the role policy: `classification_support` only for a citation the publisher places with the classification itself; `method` for a citation the publisher attaches to an assessment or observation method; `cited` for any other citation the publisher attaches, with the publisher's citation type (native vocabulary, unknown values kept) and abbreviation kept as text. `supporting_pmids()` still returns `classification_support` only.
- This changes `biodata.source-reference-role` and the records that embed it incompatibly: give them new major IDs under 0069's check.

## Proof

Round trips for all three roles with and without a citation type; `supporting_pmids()` excludes `method` and `cited`; the schema ID check passes with the new majors. `make gate` through `relay ticket check`.

## Defers

The consumer's adapter mapping is its own ticket.
