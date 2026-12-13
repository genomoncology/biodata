//! Every published integer crosses JSON without loss: exact decimal digits travel as text,
//! and every other 64-bit integer stays within JavaScript's safe range in schema and reader.
#![cfg(feature = "schema")]
#![expect(
    clippy::disallowed_methods,
    reason = "the guard reads the source tree to find 64-bit fields that skip the shared reader"
)]
use biodata::alteration::Decimal;
use biodata::safe_integer::{MAX, REFUSAL};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

fn decimal_wire(digits: u64, scale: u8) -> Result<String, serde_json::Error> {
    serde_json::to_string(&Decimal { digits, scale })
}

#[test]
fn decimal_digits_cross_json_as_exact_text() -> Check {
    for (digits, scale, wire) in [
        (
            9_007_199_254_740_992,
            0,
            r#"{"digits":"9007199254740992","scale":0}"#,
        ),
        (
            9_007_199_254_740_993,
            0,
            r#"{"digits":"9007199254740993","scale":0}"#,
        ),
        (
            u64::MAX,
            0,
            r#"{"digits":"18446744073709551615","scale":0}"#,
        ),
        (0, 0, r#"{"digits":"0","scale":0}"#),
        (49_999, 3, r#"{"digits":"49999","scale":3}"#),
    ] {
        assert_eq!(
            decimal_wire(digits, scale)?,
            wire,
            "{digits} keeps every digit"
        );
    }
    let schema = schemars::schema_for!(Decimal).to_value();
    let validator = jsonschema::validator_for(&schema)?;
    for digits in ["0", "49999", "9007199254740993", "18446744073709551615"] {
        let wire = json!({"digits": digits, "scale": 0});
        assert!(
            validator.is_valid(&wire),
            "{digits} is bounded decimal text"
        );
    }
    for digits in [json!("18446744073709551616"), json!("01"), json!(5)] {
        let wire = json!({"digits": digits, "scale": 0});
        assert!(!validator.is_valid(&wire), "{digits} is refused");
    }
    let over = "PD-L1 Expression (CPS = 18446744073709551616)";
    assert!(
        !matches!(
            biodata::alteration::parse(over).outcome,
            biodata::Outcome::Parsed(_)
        ),
        "a value over the storage limit is refused"
    );
    Ok(())
}

fn refused<T: serde::de::DeserializeOwned>(wire: Value) {
    let error = serde_json::from_value::<T>(wire.clone())
        .err()
        .map(|error| error.to_string());
    assert!(
        error.as_deref().is_some_and(|text| text.contains(REFUSAL)),
        "{wire} is refused with {REFUSAL}: {error:?}"
    );
}

#[test]
fn readers_refuse_an_integer_beyond_the_safe_range() -> Check {
    let max = MAX;
    let over = MAX + 1;
    let negative_max = -i64::try_from(MAX)?;
    let negative_over = negative_max - 1;
    serde_json::from_value::<biodata::GnomadCounts>(
        json!({"data_type": "exomes", "ac": max, "an": max}),
    )?;
    refused::<biodata::GnomadCounts>(json!({"data_type": "exomes", "ac": over}));
    serde_json::from_value::<biodata::Identifier<i64>>(
        json!({"namespace": "unknown", "id": negative_max}),
    )?;
    refused::<biodata::Identifier<i64>>(json!({"namespace": "unknown", "id": negative_over}));
    refused::<biodata::Identifier<u64>>(json!({"namespace": "unknown", "id": over}));
    refused::<biodata::Identifier<std::num::NonZeroU64>>(
        json!({"namespace": "unknown", "id": over}),
    );
    serde_json::from_value::<biodata::Identifier<biodata::Text>>(
        json!({"namespace": "unknown", "id": "text stays text"}),
    )?;
    refused::<biodata::ScientificPValue>(json!({"mantissa": "1", "exponent": negative_over}));
    Ok(())
}

fn integer_nodes<'a>(node: &'a Value, found: &mut Vec<&'a serde_json::Map<String, Value>>) {
    match node {
        Value::Object(map) => {
            if matches!(
                map.get("format").and_then(Value::as_str),
                Some("uint64" | "int64")
            ) {
                found.push(map);
            }
            map.values().for_each(|child| integer_nodes(child, found));
        }
        Value::Array(items) => items.iter().for_each(|child| integer_nodes(child, found)),
        _ => {}
    }
}

#[test]
fn every_published_wide_integer_states_the_safe_bound() -> Check {
    let limit = serde_json::Number::from(MAX);
    let mut count = 0;
    for (id, document) in biodata::schema::published() {
        let schema: Value = serde_json::from_str(document)?;
        let mut found = Vec::new();
        integer_nodes(&schema, &mut found);
        for node in found {
            count += 1;
            let maximum = node.get("maximum").and_then(Value::as_f64);
            assert!(
                maximum.is_some_and(|maximum| maximum <= limit.as_f64().unwrap_or(0.0)),
                "{id}: a wide integer states the safe maximum"
            );
            if node.get("format").and_then(Value::as_str) == Some("int64") {
                let minimum = node.get("minimum").and_then(Value::as_f64);
                assert!(
                    minimum.is_some_and(|minimum| minimum >= -limit.as_f64().unwrap_or(0.0)),
                    "{id}: a signed wide integer states the safe minimum"
                );
            }
        }
    }
    assert!(count > 0, "published schemas hold wide integers");
    Ok(())
}

// Files whose 64-bit integers never cross JSON as numbers: accession and COSMIC numbers are
// written as text, peptide and HGVS arithmetic is internal, and decimal digits are text.
const INTERNAL: [&str; 5] = [
    "value.rs",
    "peptide.rs",
    "nucleotide.rs",
    "identifier.rs",
    "marker.rs",
];
const WIDE: [&str; 4] = ["u64", "i64", "NonZeroU64", "std::num::NonZeroU64"];

fn wide_field(line: &str) -> bool {
    let line = line.trim().strip_prefix("pub ").unwrap_or(line.trim());
    let Some((name, kind)) = line.split_once(": ") else {
        return false;
    };
    let Some(kind) = kind.strip_suffix(',') else {
        return false;
    };
    let inner = kind
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
        .or_else(|| {
            kind.strip_prefix("Box<[")
                .and_then(|rest| rest.strip_suffix("]>"))
        })
        .unwrap_or(kind);
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && WIDE.contains(&inner)
}

fn unguarded(folder: &std::path::Path, found: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            if !path.ends_with("schema_compat") {
                unguarded(&path, found)?;
            }
            continue;
        }
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if !name.ends_with(".rs") || INTERNAL.contains(&name) {
            continue;
        }
        let source = std::fs::read_to_string(&path)?;
        let lines: Vec<&str> = source.lines().collect();
        let mut parameters = false;
        for (index, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.contains("fn ") && trimmed.ends_with('(') {
                parameters = true;
            } else if parameters && trimmed.starts_with(')') {
                parameters = false;
            }
            if parameters || !wide_field(line) {
                continue;
            }
            let guarded = lines
                .iter()
                .take(index)
                .rev()
                .take_while(|line| {
                    let line = line.trim();
                    ["#[", "///", "feature", "serde(", "schemars(", ")]"]
                        .iter()
                        .any(|start| line.starts_with(start))
                })
                .any(|line| line.contains("crate::safe_integer::deserialize"));
            if !guarded {
                found.push(format!("{}:{}", path.display(), index + 1));
            }
        }
    }
    Ok(())
}

#[test]
fn every_wide_record_field_reads_through_the_shared_bound() -> Check {
    let mut found = Vec::new();
    unguarded(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    )?;
    assert!(
        found.is_empty(),
        "64-bit fields read without the bound: {found:?}"
    );
    Ok(())
}
