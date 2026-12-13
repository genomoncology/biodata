//! Transcript references serialize as one string in a transcript accession form.
use schemars::{JsonSchema, Schema, SchemaGenerator};
use std::borrow::Cow;

/// The transcript forms the reader accepts; chromosome, genomic, gene and protein
/// accessions are refused.
const TRANSCRIPT_PATTERN: &str = "^(?:(?:N[MR]|X[MR])_(?:[0-9]{6}|(?!000)[0-9]{9})(?:\\.(?:65535|[1-9][0-9]{0,3}|[1-5][0-9]{4}|6[0-4][0-9]{3}|65[0-4][0-9]{2}|655[0-2][0-9]{1}|6553[0-4][0-9]{0}))?|ENST[0-9]{11}(?:\\.(?:65535|[1-9][0-9]{0,3}|[1-5][0-9]{4}|6[0-4][0-9]{3}|65[0-4][0-9]{2}|655[0-2][0-9]{1}|6553[0-4][0-9]{0}))?|LRG_0*(?:0|(?:4294967295|[1-9][0-9]{0,8}|[1-3][0-9]{9}|4[0-1][0-9]{8}|42[0-8][0-9]{7}|429[0-3][0-9]{6}|4294[0-8][0-9]{5}|42949[0-5][0-9]{4}|429496[0-6][0-9]{3}|4294967[0-1][0-9]{2}|42949672[0-8][0-9]{1}|429496729[0-4][0-9]{0}))t0*(?:0|(?:65535|[1-9][0-9]{0,3}|[1-5][0-9]{4}|6[0-4][0-9]{3}|65[0-4][0-9]{2}|655[0-2][0-9]{1}|6553[0-4][0-9]{0})))$";

fn schema() -> Schema {
    schemars::json_schema!({
        "description": "A RefSeq (NM_, NR_, XM_, XR_) or Ensembl (ENST) transcript with or without its version, or an LRG transcript, which has no version.",
        "type": "string",
        "pattern": TRANSCRIPT_PATTERN
    })
}

impl JsonSchema for crate::TranscriptReference {
    fn schema_name() -> Cow<'static, str> {
        "TranscriptReference".into()
    }
    fn schema_id() -> Cow<'static, str> {
        std::any::type_name::<Self>().into()
    }
    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        schema()
    }
}

impl JsonSchema for crate::TranscriptId {
    fn schema_name() -> Cow<'static, str> {
        "TranscriptId".into()
    }
    fn schema_id() -> Cow<'static, str> {
        std::any::type_name::<Self>().into()
    }
    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        schema()
    }
}
