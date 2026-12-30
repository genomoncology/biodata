# One set of types

Date: 2026-12-30

## Ruling

Ian: "I want one cohesive, coherent, complete, comprehensive set of data types, patients, biomarkers, etc.", used by every consumer. On storage: "anything you're storing to disk is optimized for performance, not maximized for sharing." On fields: "Things that could have a home, have a home, and we go from there." On choices: "There should be one and only one way to do anything in biodata." On strictness: "Things, not strings." Ian agreed to all eleven principles the same day.

## What it means

- The principles stand in [AGENTS.md](../../AGENTS.md).
- A field may exist before any consumer fills it, when an open standard or a real file has it. It is optional then. A submission date is an example: it has a place here, and a consumer whose index would get slower leaves it out.
- Standards such as FHIR, mCODE and the GA4GH models are examples to compare with and formats to exchange. They aren't BioData's model.
- Adapters that read and write those formats come when a consumer needs the first one.
- **When standards disagree:** compare with FHIR and mCODE first, since they are the backbone of every review. Take the design that supports the most standards. Only where two truly contradict each other does the higher one win: FHIR and mCODE, with FHIR Genomics Reporting, come first. The order of the others isn't settled. HGVS and ISCN decide how a variant is written, outside this order. Each tie that the order breaks is written down with its reason.
- A type is reviewed before it is built ([type review](../type-review.md)).
