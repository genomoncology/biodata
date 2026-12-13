//! Published schema for `Representation`.
use schemars::{JsonSchema, Schema, SchemaGenerator};
impl JsonSchema for crate::Representation {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Representation".into()
    }
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let _ = generator.subschema_for::<crate::Accession>();
        let _ = generator.subschema_for::<crate::Allele>();
        let _ = generator.subschema_for::<crate::Build>();
        let _ = generator.subschema_for::<crate::Expression>();
        let _ = generator.subschema_for::<crate::ExpressionSyntax>();
        let _ = generator.subschema_for::<crate::ReferenceAssembly>();
        let _ = generator.subschema_for::<crate::Sequence>();
        let _ = generator.subschema_for::<crate::SequenceLocation>();
        let _ = generator.subschema_for::<crate::Span0>();
        let _ = generator.subschema_for::<crate::Text>();
        let mut schema = schemars::json_schema!({
          "description": "One source's own expression, assembly and optional source-stated interbase allele; a build never disagrees with a GRCh37, GRCh38 or NCBI36 stated assembly.",
          "properties": {
            "allele": {
              "anyOf": [
                {
                  "$ref": "#/$defs/Allele"
                },
                {
                  "type": "null"
                }
              ],
              "description": "Source-supplied allele, without local normalization or equivalence inference."
            },
            "assembly": {
              "anyOf": [
                {
                  "$ref": "#/$defs/ReferenceAssembly"
                },
                {
                  "type": "null"
                }
              ],
              "description": "Assembly as the source names it, kept even when it is not a Build."
            },
            "build": {
              "anyOf": [
                {
                  "$ref": "#/$defs/Build"
                },
                {
                  "type": "null"
                }
              ],
              "description": "Build the caller placed this form on, omitted when absent; it matches a GRCh37 or GRCh38 stated assembly and is absent beside NCBI36."
            },
            "expression": {
              "$ref": "#/$defs/Expression",
              "description": "Published notation kept unchanged."
            },
            "source": {
              "$ref": "#/$defs/Text",
              "description": "Source asserting this form."
            }
          },
          "required": [
            "source",
            "expression"
          ],
          "type": "object"
        });
        schema.insert("not".into(), placement_conflict().to_value());
        schema
    }
}

/// A build that disagrees with a GRCh37, GRCh38 or NCBI36 assembly the source states.
fn placement_conflict() -> Schema {
    schemars::json_schema!({
      "description": "A build that disagrees with the known assembly the source states.",
      "anyOf": [
        {
          "properties": {
            "assembly": {
              "description": "Stated assembly other than GRCh37.",
              "enum": ["GRCh38", "NCBI36"]
            },
            "build": {
              "description": "Caller build GRCh37.",
              "const": "GRCh37"
            }
          },
          "required": ["build", "assembly"]
        },
        {
          "properties": {
            "assembly": {
              "description": "Stated assembly other than GRCh38.",
              "enum": ["GRCh37", "NCBI36"]
            },
            "build": {
              "description": "Caller build GRCh38.",
              "const": "GRCh38"
            }
          },
          "required": ["build", "assembly"]
        }
      ]
    })
}
