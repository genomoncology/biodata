# 0055 — A normalization service's message text is a BioData value

Status: OPEN.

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
