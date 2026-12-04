//! Published schema for `Allele`.
use schemars::{JsonSchema, Schema, SchemaGenerator};
impl JsonSchema for crate::Allele {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Allele".into()
    }
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let _ = generator.subschema_for::<crate::Accession>();
        let _ = generator.subschema_for::<crate::Sequence>();
        let _ = generator.subschema_for::<crate::SequenceLocation>();
        let _ = generator.subschema_for::<crate::Span0>();
        schemars::json_schema!({
          "description": "Source-stated interbase replacement; equality never claims normalized equivalence.",
          "properties": {
            "alternate": {
              "description": "Replacement bases as an IUPAC string, empty for a deletion.",
              "$ref": "#/$defs/Sequence"
            },
            "location": {
              "description": "Reference sequence accession and zero-based half-open span of the replacement.",
              "$ref": "#/$defs/SequenceLocation"
            },
            "reference": {
              "description": "Reference bases as an IUPAC string, empty for an insertion.",
              "$ref": "#/$defs/Sequence"
            }
          },
          "required": [
            "location",
            "reference",
            "alternate"
          ],
          "type": "object"
        })
    }
}
