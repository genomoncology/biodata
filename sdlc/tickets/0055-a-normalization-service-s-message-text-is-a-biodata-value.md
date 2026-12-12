# 0055 — A normalization service's message text is a BioData value

Status: COMPLETE.
Landed: a4e5dbc59f14faed3f18650309803f725305a6c6

## Outcome

BioData has a text value for a message body that a normalization service returns, kept unchanged: for example `variant::HgvsNormalizationMessage`, serialized as a plain string. Core's `NormalizationMessage.text` can hold it, so the JSON stays identical, while the message category, code and totals stay in core.

## Why

Core closing ticket 1493 found that `NormalizationMessage.text` holds a normalizer's own message text. It passes the content-type guard only because "text" is an allowed field name. The 1.0 release keeps publisher values in BioData.

## Starts from

`variant::normalization` and `HgvsNormalization`, from BioData 0053.

## Keeps

Every existing record unchanged.

## Proof

A round trip, the schema ID, TypeScript from the make targets, and the gate.

## Report

`variant::HgvsNormalizationMessage` is a transparent text value beside `HgvsNormalization`: any text, empty and surrounding whitespace kept, serialized as a plain string, so core's `NormalizationMessage.text` keeps its JSON. Schema ID `biodata.hgvs-normalization-message/1`; schemas, the published list and TypeScript come from `make update-schemas` and `make update-typescript`. Tests: a round trip in `values_closing_records.rs`, a whitespace and empty-text case, and the schema ID group. No existing record changed.
