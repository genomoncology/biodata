//! Read a stretch of positions strictly: a note beside it, or an unknown part of it, is refused.
use crate::{Build, Chromosome, GenomicInterval, Span0, Strand};
use serde::{Deserialize, Deserializer, de::Error};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fields {
    // Left out here, and refused with its own code by the target.
    #[serde(default, deserialize_with = "present")]
    build: Option<Build>,
    chromosome: Chromosome,
    #[serde(deserialize_with = "crate::serde_object::deserialize")]
    span: SpanFields,
    #[serde(default, deserialize_with = "present")]
    strand: Option<Strand>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpanFields {
    start: u32,
    end: u32,
}

// Read a field that is left out when it has no value, and refuse a null.
fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

pub(super) fn read<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<GenomicInterval, D::Error> {
    let fields: Fields = crate::serde_object::deserialize(deserializer)?;
    Ok(GenomicInterval {
        build: fields.build,
        chromosome: fields.chromosome,
        span: Span0::new(fields.span.start, fields.span.end).map_err(D::Error::custom)?,
        strand: fields.strand,
    })
}

#[cfg(feature = "schema")]
pub(super) fn schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    use schemars::JsonSchema;
    let mut span = Span0::json_schema(generator);
    span.insert("additionalProperties".into(), false.into());
    span.insert(
        "description".into(),
        "Zero-based half-open bounds that hold at least one position.".into(),
    );
    let mut build = generator.subschema_for::<Build>();
    build.insert(
        "description".into(),
        "The assembly the positions are counted on.".into(),
    );
    let mut chromosome = generator.subschema_for::<Chromosome>();
    chromosome.insert(
        "description".into(),
        "The primary chromosome that holds the positions.".into(),
    );
    let mut strand = generator.subschema_for::<Strand>();
    strand.insert(
        "description".into(),
        "The direction the source states, left out when it states none.".into(),
    );
    schemars::json_schema!({
        "type": "object",
        "properties": {
            "build": build,
            "chromosome": chromosome,
            "span": span,
            "strand": strand,
        },
        "required": ["build", "chromosome", "span"],
        "additionalProperties": false,
    })
}
