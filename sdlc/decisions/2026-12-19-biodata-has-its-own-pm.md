# BioData has its own PM

Date: 2026-12-19. Decided by: Ian.

## Ruling

Ian, 2026-12-19: "you can stand up a new PM with your own tmux and make that the PM of BioData."

Ian, the same day, on what BioData is for: "the inputs to reporting and really the inputs and outputs for most things should be biodata based... We've got to have mCODE and all the other standards that biodata needs to support need to make sense as well. And the design needs to make sense, and the naming needs to make sense. And we can't be repeating code or spending lots of code on this that's duplicative."

## What changes

This replaces two lines of [2026-11-11](2026-11-11-consumers-build-changes-and-pin-commits.md):

- BioData's own PM owns its plan and orders its work. BioMCP's PM no longer does.
- The repository has a standing owner. A consumer may still build a change here when that is quicker, after telling BioData's PM.

The rest of that agreement stands: consumers pin exact commits, consumers that exchange records share a pin, and the layout test is not relaxed without the agreement of the consumer whose hot path it protects.

## What does not change

- BioData holds pure content ([2026-11-01](2026-11-01-biodata-holds-pure-content.md)) and small values only, with no FHIR or OMOP readers ([2026-10-30](2026-10-30-clinical-milestone-builds-small-values-only.md)). mCODE and HL7 profiles and messages stay in each consumer's adapters, built from BioData's values.
- Publishing, a public tag or an announcement needs Ian ([2026-12-14](2026-12-14-biodata-stays-unpublicized-for-now.md)).
