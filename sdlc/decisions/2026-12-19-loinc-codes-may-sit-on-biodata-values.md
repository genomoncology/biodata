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

These are the sentences to compare:

1. The grant: "Permission is hereby granted in perpetuity, without payment of license fees or royalties, to use, copy, or distribute the Licensed Materials for any commercial or non-commercial purpose"
2. Section 1: the materials may not "be used for the purpose of developing or promulgating a different standard for identifying patient observations"
3. Section 2: "The contents of any fields in the Group 3 Artifacts shall not be changed." Group 3 includes the LOINC Answer File.
4. Section 8: LOINC codes "may be used in electronic records and electronic messages in conjunction with laboratory test results and clinical observations without the need to include this Copyright Notice and License"
5. Section 10: "portions of the Group 1 Artifacts or Group 3 Artifacts may be incorporated into other products and services, such as laboratory test compendiums, data dictionaries, online terminology services, software programs"
6. Section 10, the notice: "This material contains content from LOINC (http://loinc.org). LOINC is copyright © 1995 through current year, Regenstrief Institute, Inc. and the Logical Observation Identifiers Names and Codes (LOINC) Committee and is available at no cost under the license at http://loinc.org/license. LOINC® is a registered United States trademark of Regenstrief Institute, Inc."
7. Section 10, where it goes: "this notice must be accessible on the same Internet page from which the product is available for download"
8. Section 10.3: "Any information that is extracted from the Licensed Material must always be associated with the corresponding identifier from LOINC" and "include the corresponding LOINC display name"
9. Section 10.2: "Any such product or service is either (1) in compliance with all applicable third-party copyright license terms as described in the Notice of Third-Party Content and Copyright Terms section of this license, or (2) third-party copyrighted contents (e.g., third-party survey instruments and answers) are deleted"

## Options considered

- Leave the codes in each consumer. Rejected: every consumer that writes FHIR or HL7 would repeat the same table.
- Ship LOINC answer lists as data. Rejected: BioData needs codes for its own values, not a terminology service.
