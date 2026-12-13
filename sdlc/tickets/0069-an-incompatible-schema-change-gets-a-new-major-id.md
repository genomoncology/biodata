# 0069 — An incompatible schema change gets a new major ID

Status: COMPLETE.
Landed: 1684d9544efc393052049da6cebcf0eb10daddb1

## Outcome

Every BioData schema whose shape changed incompatibly since the last published set (commit 3f40f24) has a new major ID, and a check fails whenever a published schema changes incompatibly under an existing ID.

## Why

A consumer compared the schemas it serves with the candidate 49f5a74 and found structural changes under unchanged IDs: `PartialDate` became a date-or-source-text value in authorization-date/3, authorization-event/4, disease-association/7, disease-relation/4, disease-statistic/4, disease-synonym/3, drug-identity-relation/6, drug-identity/5, drug-indication-claim/8, drug-interaction-claim/8, drug-label-reference/4, drug-label-section/4, drug-product/6, drug-recall-header/3, drug-target-relation/8, drug-who-row/3, gene-summary/3, gene/8, population-frequency/8 and statement/7; new safe-integer maxima in disease-association/7, disease-statistic/4 and population-frequency/8; narrower transcript families and closed nested records in population-frequency/8 and statement/7; ISCN removed from expression-syntax/1, expression/3, representation/5 and variant/7. That list covers only the schemas that consumer serves. A reader that cached a document by ID gets a different shape under the same name.

## Decisions

- PM decision 2026-12-13: compare every published BioData document, not only that list, against the 3f40f24 set, and give each incompatible change (a type change, a narrower value set, a new maximum or required field, a removed option, a closed record) the next major ID. Purely additive optional fields keep their ID.
- Check in the 3f40f24 schema set as the comparison baseline, and add a test that fails when a document differs incompatibly from the baseline under the same ID. When BioData 1.0 is released, its set becomes the new baseline.
- Update `schemas/ids.json`, the TypeScript bindings and every `$ref` to a bumped ID.

## Proof

The new test fails on main and passes after the bumps; a planted incompatible change under an unchanged ID fails it; `make gate` through `relay ticket check`. The handoff lists every bumped ID with its reason.

## Defers

Nothing.

## Report

The comparison against `3f40f24` found 166 changed schema families. The generalized `PublisherDate` schema uses `biodata.report-date/2`, carrying forward the published report-date family. The TypeScript export keeps the name `PublisherDate`. The published schemas embed their dependencies through local `$ref` pointers.

| Published ID | New ID | Incompatible change |
| --- | --- | --- |
| `biodata.alpha-genome-biosample/1` | `biodata.alpha-genome-biosample/2` | 64-bit integers gained safe-range bounds. |
| `biodata.alpha-genome-gene/1` | `biodata.alpha-genome-gene/2` | 64-bit integers gained safe-range bounds. |
| `biodata.alpha-genome-ontology/1` | `biodata.alpha-genome-ontology/2` | 64-bit integers gained safe-range bounds. |
| `biodata.alpha-genome-track/1` | `biodata.alpha-genome-track/2` | 64-bit integers gained safe-range bounds. |
| `biodata.alpha-genome-value/1` | `biodata.alpha-genome-value/2` | 64-bit integers gained safe-range bounds. |
| `biodata.alteration/1` | `biodata.alteration/2` | Exact decimal digits changed from integers to canonical decimal text. |
| `biodata.alteration-change/1` | `biodata.alteration-change/2` | Exact decimal digits changed from integers to canonical decimal text. |
| `biodata.alteration-decimal/1` | `biodata.alteration-decimal/2` | Exact decimal digits changed from integers to canonical decimal text. |
| `biodata.alteration-kind/1` | `biodata.alteration-kind/2` | Exact decimal digits changed from integers to canonical decimal text. |
| `biodata.alteration-score/1` | `biodata.alteration-score/2` | Exact decimal digits changed from integers to canonical decimal text. |
| `biodata.alteration-score-bound/1` | `biodata.alteration-score-bound/2` | Exact decimal digits changed from integers to canonical decimal text. |
| `biodata.annotated-entity/1` | `biodata.annotated-entity/2` | 64-bit integers gained safe-range bounds. |
| `biodata.article/2` | `biodata.article/3` | Publisher dates can carry unreadable source text. |
| `biodata.article-citation/1` | `biodata.article-citation/2` | Publisher dates can carry unreadable source text. |
| `biodata.article-citation-counts/1` | `biodata.article-citation-counts/2` | 64-bit integers gained safe-range bounds. |
| `biodata.article-tldr/1` | `biodata.article-tldr/2` | 64-bit integers gained safe-range bounds. |
| `biodata.assertion-detail/1` | `biodata.assertion-detail/2` | Publisher dates can carry unreadable source text. Assertion citations and origins moved to typed references and observations. |
| `biodata.attribution/1` | `biodata.attribution/2` | Publisher dates can carry unreadable source text. |
| `biodata.author-card/1` | `biodata.author-card/2` | 64-bit integers gained safe-range bounds. |
| `biodata.author-counts/1` | `biodata.author-counts/2` | 64-bit integers gained safe-range bounds. |
| `biodata.author-header/1` | `biodata.author-header/2` | 64-bit integers gained safe-range bounds. |
| `biodata.author-paper-detail/1` | `biodata.author-paper-detail/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.authorization-date/3` | `biodata.authorization-date/4` | Publisher dates can carry unreadable source text. |
| `biodata.authorization-event/4` | `biodata.authorization-event/5` | Publisher dates can carry unreadable source text. |
| `biodata.biomarker-concept/1` | `biodata.biomarker-concept/2` | 64-bit integers gained safe-range bounds. |
| `biodata.biomarker-concept-detail/1` | `biodata.biomarker-concept-detail/2` | 64-bit integers gained safe-range bounds. |
| `biodata.cell-line-chembl-record/1` | `biodata.cell-line-chembl-record/2` | 64-bit integers gained safe-range bounds. |
| `biodata.cell-line-entry-dates/1` | `biodata.cell-line-entry-dates/2` | Publisher dates can carry unreadable source text. |
| `biodata.civic-common-statement/1` | `biodata.civic-common-statement/2` | Publisher dates can carry unreadable source text. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.civic-gene/1` | `biodata.civic-gene/2` | 64-bit integers gained safe-range bounds. |
| `biodata.civic-member/1` | `biodata.civic-member/2` | Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.civic-native-claim/1` | `biodata.civic-native-claim/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.civic-profile/1` | `biodata.civic-profile/2` | Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.civic-statement/1` | `biodata.civic-statement/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.civic-therapy/1` | `biodata.civic-therapy/2` | 64-bit integers gained safe-range bounds. |
| `biodata.cohort-observation/1` | `biodata.cohort-observation/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.companion-row-text/1` | `biodata.companion-row-text/2` | Publisher dates can carry unreadable source text. |
| `biodata.condition-count/1` | `biodata.condition-count/2` | 64-bit integers gained safe-range bounds. |
| `biodata.curated-implication/1` | `biodata.curated-implication/2` | Publisher dates can carry unreadable source text. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.device-product-code-count/1` | `biodata.device-product-code-count/2` | 64-bit integers gained safe-range bounds. |
| `biodata.device-recall/1` | `biodata.device-recall/2` | Publisher dates can carry unreadable source text. |
| `biodata.device-recall-header/1` | `biodata.device-recall-header/2` | Publisher dates can carry unreadable source text. |
| `biodata.device-recall-summary/1` | `biodata.device-recall-summary/2` | Publisher dates can carry unreadable source text. |
| `biodata.disease/1` | `biodata.disease/2` | Publisher dates can carry unreadable source text. |
| `biodata.disease-association/7` | `biodata.disease-association/8` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.disease-relation/4` | `biodata.disease-relation/5` | Publisher dates can carry unreadable source text. |
| `biodata.disease-statistic/4` | `biodata.disease-statistic/5` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.disease-synonym/3` | `biodata.disease-synonym/4` | Publisher dates can carry unreadable source text. |
| `biodata.disease-xref/1` | `biodata.disease-xref/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-essential-medicine-decision/1` | `biodata.drug-essential-medicine-decision/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-essential-medicine-listing/1` | `biodata.drug-essential-medicine-listing/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-fda-application/1` | `biodata.drug-fda-application/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-fda-document/1` | `biodata.drug-fda-document/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-fda-latest-submission/1` | `biodata.drug-fda-latest-submission/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-fda-original-approval/1` | `biodata.drug-fda-original-approval/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-fda-submission/1` | `biodata.drug-fda-submission/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-identity/5` | `biodata.drug-identity/6` | Publisher dates can carry unreadable source text. |
| `biodata.drug-identity-relation/6` | `biodata.drug-identity-relation/7` | Publisher dates can carry unreadable source text. |
| `biodata.drug-indication/1` | `biodata.drug-indication/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-indication-claim/8` | `biodata.drug-indication-claim/9` | Publisher dates can carry unreadable source text. |
| `biodata.drug-interaction-claim/8` | `biodata.drug-interaction-claim/9` | Publisher dates can carry unreadable source text. |
| `biodata.drug-label-reference/4` | `biodata.drug-label-reference/5` | Publisher dates can carry unreadable source text. |
| `biodata.drug-label-section/4` | `biodata.drug-label-section/5` | Publisher dates can carry unreadable source text. |
| `biodata.drug-label-version/1` | `biodata.drug-label-version/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-market-authorization/1` | `biodata.drug-market-authorization/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-product/6` | `biodata.drug-product/7` | Publisher dates can carry unreadable source text. |
| `biodata.drug-recall/1` | `biodata.drug-recall/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-recall-header/3` | `biodata.drug-recall-header/4` | Publisher dates can carry unreadable source text. |
| `biodata.drug-record/1` | `biodata.drug-record/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-record-details/2` | `biodata.drug-record-details/3` | Publisher dates can carry unreadable source text. |
| `biodata.drug-safety-communication/1` | `biodata.drug-safety-communication/2` | Publisher dates can carry unreadable source text. |
| `biodata.drug-target-relation/8` | `biodata.drug-target-relation/9` | Publisher dates can carry unreadable source text. |
| `biodata.drug-who-row/3` | `biodata.drug-who-row/4` | Publisher dates can carry unreadable source text. |
| `biodata.expression/3` | `biodata.expression/4` | ISCN left the checked expression syntax. |
| `biodata.expression-syntax/1` | `biodata.expression-syntax/2` | ISCN left the checked expression syntax. |
| `biodata.faers-drug/2` | `biodata.faers-drug/3` | Checked report dates changed from tagged objects to strings. |
| `biodata.faers-reaction-count/1` | `biodata.faers-reaction-count/2` | 64-bit integers gained safe-range bounds. |
| `biodata.faers-report/2` | `biodata.faers-report/3` | Checked report dates changed from tagged objects to strings. |
| `biodata.faers-report-head/1` | `biodata.faers-report-head/2` | Checked report dates changed from tagged objects to strings. |
| `biodata.gene/8` | `biodata.gene/9` | Publisher dates can carry unreadable source text. |
| `biodata.gene-summary/3` | `biodata.gene-summary/4` | Publisher dates can carry unreadable source text. |
| `biodata.gnomad-counts/1` | `biodata.gnomad-counts/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.gnomad-population/1` | `biodata.gnomad-population/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.grant/1` | `biodata.grant/2` | 64-bit integers gained safe-range bounds. |
| `biodata.grant-investigator/1` | `biodata.grant-investigator/2` | 64-bit integers gained safe-range bounds. |
| `biodata.gwas-ancestry/1` | `biodata.gwas-ancestry/2` | 64-bit integers gained safe-range bounds. |
| `biodata.gwas-association/1` | `biodata.gwas-association/2` | 64-bit integers gained safe-range bounds. |
| `biodata.gwas-study/1` | `biodata.gwas-study/2` | 64-bit integers gained safe-range bounds. |
| `biodata.gwas-study-sample/1` | `biodata.gwas-study-sample/2` | 64-bit integers gained safe-range bounds. |
| `biodata.hotspot-alternate/1` | `biodata.hotspot-alternate/2` | 64-bit integers gained safe-range bounds. |
| `biodata.hotspot-record/1` | `biodata.hotspot-record/2` | 64-bit integers gained safe-range bounds. |
| `biodata.identifier-int64/1` | `biodata.identifier-int64/2` | 64-bit integers gained safe-range bounds. |
| `biodata.identifier-nonzero-uint64/1` | `biodata.identifier-nonzero-uint64/2` | 64-bit integers gained safe-range bounds. |
| `biodata.interpro-domain-match/1` | `biodata.interpro-domain-match/2` | Publisher dates can carry unreadable source text. |
| `biodata.litvar-candidate/1` | `biodata.litvar-candidate/2` | 64-bit integers gained safe-range bounds. |
| `biodata.maude-device/1` | `biodata.maude-device/2` | Checked report dates changed from tagged objects to strings. |
| `biodata.maude-report/1` | `biodata.maude-report/2` | Checked report dates changed from tagged objects to strings. |
| `biodata.maude-report-head/1` | `biodata.maude-report-head/2` | Checked report dates changed from tagged objects to strings. |
| `biodata.orcid-work-assertion/1` | `biodata.orcid-work-assertion/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.orcid-work-group/1` | `biodata.orcid-work-group/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.orphanet-epidemiology/1` | `biodata.orphanet-epidemiology/2` | Publisher dates can carry unreadable source text. |
| `biodata.pathway/1` | `biodata.pathway/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pathway-event-ref/1` | `biodata.pathway-event-ref/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pathway-literature-ref/1` | `biodata.pathway-literature-ref/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pathway-member/1` | `biodata.pathway-member/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pathway-participant/1` | `biodata.pathway-participant/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pathway-summation/1` | `biodata.pathway-summation/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-allele-phenotype/1` | `biodata.pgx-allele-phenotype/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-annotation-detail/1` | `biodata.pgx-annotation-detail/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-annotation-header/1` | `biodata.pgx-annotation-header/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-annotation-history/1` | `biodata.pgx-annotation-history/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-cross-reference/1` | `biodata.pgx-cross-reference/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-diplotype-reference/1` | `biodata.pgx-diplotype-reference/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-drug-recommendation/1` | `biodata.pgx-drug-recommendation/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-evidence-term/1` | `biodata.pgx-evidence-term/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-gene-identity/1` | `biodata.pgx-gene-identity/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-location/1` | `biodata.pgx-location/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-pair/1` | `biodata.pgx-pair/2` | 64-bit integers gained safe-range bounds. |
| `biodata.pgx-recommendation/1` | `biodata.pgx-recommendation/2` | 64-bit integers gained safe-range bounds. |
| `biodata.phenotype-association-count/1` | `biodata.phenotype-association-count/2` | 64-bit integers gained safe-range bounds. |
| `biodata.phenotype-card/1` | `biodata.phenotype-card/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.phenotype-header/1` | `biodata.phenotype-header/2` | Publisher dates can carry unreadable source text. |
| `biodata.phenotype-hierarchy-link/1` | `biodata.phenotype-hierarchy-link/2` | Publisher dates can carry unreadable source text. |
| `biodata.phenotype-synonym/1` | `biodata.phenotype-synonym/2` | Publisher dates can carry unreadable source text. |
| `biodata.phenotype-xref/1` | `biodata.phenotype-xref/2` | Publisher dates can carry unreadable source text. |
| `biodata.population-frequency/8` | `biodata.population-frequency/9` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.predictor-score/1` | `biodata.predictor-score/2` | Publisher dates can carry unreadable source text. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.protein-audit/1` | `biodata.protein-audit/2` | Publisher dates can carry unreadable source text. |
| `biodata.protein-chembl-target/1` | `biodata.protein-chembl-target/2` | 64-bit integers gained safe-range bounds. |
| `biodata.protein-complex-header/1` | `biodata.protein-complex-header/2` | 64-bit integers gained safe-range bounds. |
| `biodata.protein-feature/1` | `biodata.protein-feature/2` | Publisher dates can carry unreadable source text. |
| `biodata.protein-sequence/1` | `biodata.protein-sequence/2` | Publisher dates can carry unreadable source text. |
| `biodata.protein-site/1` | `biodata.protein-site/2` | Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.region/1` | `biodata.region/2` | Records now reject extra properties. |
| `biodata.report-date/1` | `biodata.report-date/2` | Checked report dates changed from tagged objects to strings under the PublisherDate Rust type. |
| `biodata.representation/5` | `biodata.representation/6` | ISCN left the checked expression syntax. Conflicting known assemblies and builds are rejected. |
| `biodata.scientific-p-value/1` | `biodata.scientific-p-value/2` | 64-bit integers gained safe-range bounds. |
| `biodata.source-release/1` | `biodata.source-release/2` | Publisher dates can carry unreadable source text. |
| `biodata.statement/7` | `biodata.statement/8` | Publisher dates can carry unreadable source text. Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.statistic-estimate/1` | `biodata.statistic-estimate/2` | 64-bit integers gained safe-range bounds. |
| `biodata.study/1` | `biodata.study/2` | 64-bit integers gained safe-range bounds. |
| `biodata.study-file/1` | `biodata.study-file/2` | 64-bit integers gained safe-range bounds. |
| `biodata.study-header/1` | `biodata.study-header/2` | 64-bit integers gained safe-range bounds. |
| `biodata.study-mutation-allele/1` | `biodata.study-mutation-allele/2` | 64-bit integers gained safe-range bounds. |
| `biodata.study-resource-count/1` | `biodata.study-resource-count/2` | 64-bit integers gained safe-range bounds. |
| `biodata.study-sample-list/1` | `biodata.study-sample-list/2` | 64-bit integers gained safe-range bounds. |
| `biodata.subject/1` | `biodata.subject/2` | Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.symbol-gene-ref/1` | `biodata.symbol-gene-ref/2` | Records now reject extra properties. |
| `biodata.transcript-consequence/1` | `biodata.transcript-consequence/2` | Publisher dates can carry unreadable source text. Records now reject extra properties. |
| `biodata.transcript-id/1` | `biodata.transcript-id/2` | Transcript accession families narrowed. |
| `biodata.transcript-reference/1` | `biodata.transcript-reference/2` | Transcript accession families narrowed. |
| `biodata.trial-date/2` | `biodata.trial-date/3` | Publisher dates can carry unreadable source text. |
| `biodata.trial-document/1` | `biodata.trial-document/2` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.trial-enrollment/1` | `biodata.trial-enrollment/2` | 64-bit integers gained safe-range bounds. |
| `biodata.trial-event/1` | `biodata.trial-event/2` | 64-bit integers gained safe-range bounds. |
| `biodata.trial-event-group/1` | `biodata.trial-event-group/2` | 64-bit integers gained safe-range bounds. |
| `biodata.trial-event-stats/1` | `biodata.trial-event-stats/2` | 64-bit integers gained safe-range bounds. |
| `biodata.trial-organization/1` | `biodata.trial-organization/2` | 64-bit integers gained safe-range bounds. |
| `biodata.trial-protocol/2` | `biodata.trial-protocol/3` | Publisher dates can carry unreadable source text. 64-bit integers gained safe-range bounds. |
| `biodata.trial-protocol-summary/1` | `biodata.trial-protocol-summary/2` | Publisher dates can carry unreadable source text. |
| `biodata.trial-result-record/1` | `biodata.trial-result-record/2` | 64-bit integers gained safe-range bounds. |
| `biodata.unmapped-assertion/1` | `biodata.unmapped-assertion/2` | Publisher dates can carry unreadable source text. |
| `biodata.variant/7` | `biodata.variant/8` | ISCN left the checked expression syntax. Conflicting known assemblies and builds are rejected. |
| `biodata.variant-assertion/1` | `biodata.variant-assertion/2` | Publisher dates can carry unreadable source text. Transcript accession families narrowed. Records now reject extra properties. Assertion citations and origins moved to typed references and observations. |
| `biodata.variant-ref/1` | `biodata.variant-ref/2` | Transcript accession families narrowed. Records now reject extra properties. |
| `biodata.vcf-site/1` | `biodata.vcf-site/2` | Records now reject extra properties. |
