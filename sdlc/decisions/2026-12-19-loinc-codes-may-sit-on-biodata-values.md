# LOINC answer codes may sit on values BioData owns

Date: 2026-12-19. Decided by the BioData PM.

## Ruling

A value BioData already owns, such as a genome build, a chromosome or a variant classification, may carry the LOINC answer code published for it, as other values carry Sequence Ontology and HPO codes. BioData copies no LOINC table, and takes only codes a consumer needs.

## Conditions, from the LOINC license

Read in a copy of the license [republished by a vendor in January 2022](https://www.nextgen.com/-/media/Files/legal/third-party/HLI%20ThirdParty%20Terms%2020220120%20MSS.pdf), because loinc.org refuses automated reading.

- Section 10 lets portions go into software, free of charge. The short notice it words must be in the product and on the page it is downloaded from, so it goes in the README and in a notice file inside the crate.
- Section 10.3 requires each answer code to carry its LOINC identifier and its display text. A code without its text is not allowed.
- Section 2 forbids changing a field's contents, so the text is copied exactly.
- Section 1 forbids using LOINC to build a different standard for identifying observations. BioData doesn't identify observations.
- LOINC content stays under LOINC's license, not this repository's MIT license. The notice file says so.
- Section 10.2 requires third-party terms to be met. Each added answer list is checked for a third-party copyright.

## Before the first code lands

The current license text at loinc.org/license is read by a person and compared with these conditions. If it differs, this decision is revised first.

## Options considered

- Leave the codes in each consumer. Rejected: every consumer that writes FHIR or HL7 would repeat the same table.
- Ship LOINC answer lists as data. Rejected: BioData needs codes for its own values, not a terminology service.
