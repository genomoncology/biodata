# 0056 — BioData holds the publisher text that core fields kept under allowed names

Status: COMPLETE.
Landed: 09f1e4cded9c2ec8895f0712a4d8fa2b44760814

## Outcome

BioData holds every addition that core tickets D1, D2 and D3 in core's `sdlc/records/2026-12-12-allowed-name-audit.md` (section 4) need:
- **D1:** a label-wording value in `drug::label`, and an FDA communication page-text value in `drug::regulatory::notices`.
- **D2:** a document-text value for text read from a PDF, plus fragment values for the PMA approval-order statement, an NCI trial text field and an OncoKB text field.
- **D3:** an optional `url` on `SupplementFile`, a supplement cell-text value, `gene::GeneMatch { kind, text }`, and a MyVariant component-caveat value.

All are transparent values or additive optional fields, so core keeps its reply JSON.

## Why

The audit found 22 core fields that hold publisher text but pass the content-type guard only because their names are on an allowed word list. The 1.0 release keeps publisher values in BioData.

## Starts from

The record's section 4 and the core fields it names. Existing patterns: `CitationContext` for a transparent text value, `MatchKind` for gene matches, and the FDA caveat record from 0053.

## Keeps

Every existing record unchanged, apart from the additive optional fields named.

## Proof

One round trip per new value or record, schema IDs, TypeScript from the make targets, and the gate.

## Report

Every addition is new at schema version 1, except `SupplementFile`, which gains one optional field. Each text value is declared by one crate-private macro (`publisher_text!` in `src/source_text_value.rs`) and writes the bare JSON string it holds, so a core field that held the string keeps its JSON when it holds the value. Values whose core field was `Box<str>` or `String` keep the text exactly, empty included; values whose core field was `Text` hold `Text` and keep its checks.

| Core field (core type today) | BioData |
|---|---|
| `DrugLabelText.text`, `DrugLabelExcerpt.text` (`Box<str>`) | `DrugLabelWording` (`drug/label.rs`) |
| `DrugSafetyCommunicationCard.text` (`Option<Text>`), `fda_dsc::SearchRow.text` (`Option<String>`) | `DrugSafetyCommunicationText`, holds `Text` (`drug/regulatory/notices.rs`) |
| `PdfText.text`, `PdfTextHit.text`, `pdf::Embedded.text`, `TrialDocumentHit.text` | `DocumentText` (`source_text_value.rs`) |
| `DiagnosticRegulatoryFragment.text` (`Option<Box<str>>`) | `PmaApprovalOrderText` (`diagnostic/regulatory.rs`) |
| `NciTextPage.text` (`Box<str>`) | `NciTrialText` (`trial_nci.rs`) |
| `OncokbVariantRecord::Text.text` (`Box<str>`) | `OncokbText` (`gene/oncokb.rs`), a shape only |
| `CellFragment.text` (`String`) | `SupplementCellText` (`article/files.rs`) |
| `pmc_oa::Supplement.url` (`Text`), `SupplementContent.url` (`Option<Text>`) | `SupplementFile.url: Option<SupplementUrl>`; `SupplementUrl` holds `Text`, schema format `uri` |
| `gene_discovery::Match` (`kind: MatchKind`, `text: Text`) | `GeneMatch { kind, text }` (`gene/model.rs`) |
| `VariantComponent.note` (`Option<Text>`) | `VariantComponentNote`, holds `Text` (`variant/predictor.rs`) |

Choices:
- `SupplementContent.url` has no `SupplementFile` beside it, so the address is a named value (`SupplementUrl`) that both `SupplementFile.url` and that field can hold.
- `SupplementFile` gains `url` at version 1, as the ticket's additive optional field: absent unless a reader matched the file to the archive's list, so every existing JSON is unchanged. Rust code that builds `SupplementFile` with a struct literal must add `url: None`.
- `GeneMatch.kind` keeps `MatchKind`'s refusal of an unknown kind (`gene.match_kind.unknown`), as core's `Match` does today. The kind says which of the record's values matched, which the reader decides; it is not a word the publisher states. A test covers the refusal.
- No other vocabulary is new. `jats::parts::Row.text` and `SourceRecord.url` need no BioData addition here (the audit offers a non-`pub` row and 1491 respectively).

Tests: `crates/biodata/tests/values_publisher_text.rs` (a round trip per value and record, verbatim and checked text, the unknown match kind, schema type and format), a schema-ID group in `schema_ids.rs`, and witnesses in `object_inputs.rs`.
