//! Published schema for `Span0`.
use schemars::{JsonSchema, Schema, SchemaGenerator};
impl JsonSchema for crate::Span0 {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Span0".into()
    }
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let _ = generator;
        schemars::json_schema!({
          "description": "A zero-based half-open span with ordered bounds; empty spans are valid.",
          "properties": {
            "end": {
              "description": "Zero-based interbase end offset, excluded from the span.",
              "format": "uint32",
              "maximum": u32::MAX,
              "minimum": 0,
              "type": "integer"
            },
            "start": {
              "description": "Zero-based interbase start offset, included in the span.",
              "format": "uint32",
              "maximum": u32::MAX,
              "minimum": 0,
              "type": "integer"
            }
          },
          "required": [
            "start",
            "end"
          ],
          "type": "object"
        })
    }
}
