//! Published schema for `UncertainSpan0`.
use schemars::{JsonSchema, Schema, SchemaGenerator};
impl JsonSchema for crate::UncertainSpan0 {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "UncertainSpan0".into()
    }
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let _ = generator.subschema_for::<crate::Bound>();
        schemars::json_schema!({
          "anyOf": [
            {
              "required": [
                "start"
              ]
            },
            {
              "required": [
                "end"
              ]
            }
          ],
          "description": "Zero-based interbase span retaining uncertain boundary ranges.",
          "properties": {
            "end": {
              "anyOf": [
                {
                  "$ref": "#/$defs/Bound"
                },
                {
                  "type": "null"
                }
              ],
              "description": "Range for the excluded end boundary in zero-based interbase coordinates, when known."
            },
            "end_approximate": {
              "description": "Whether the stated single-point end boundary is marked uncertain by the source.",
              "type": "boolean"
            },
            "start": {
              "anyOf": [
                {
                  "$ref": "#/$defs/Bound"
                },
                {
                  "type": "null"
                }
              ],
              "description": "Range for the included start boundary in zero-based interbase coordinates, when known."
            },
            "start_approximate": {
              "description": "Whether the stated single-point start boundary is marked uncertain by the source.",
              "type": "boolean"
            }
          },
          "type": "object"
        })
    }
}
