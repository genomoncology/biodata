//! Every published integer crosses JSON without loss: exact decimal digits travel as text,
//! and every other 64-bit integer stays within JavaScript's safe range in schema and Serde.
#![cfg(feature = "schema")]
#![expect(
    clippy::disallowed_methods,
    reason = "the guard reads the source tree to find 64-bit fields that skip the shared bound"
)]
use biodata::alteration::Decimal;
use biodata::safe_integer::{MAX, REFUSAL};
use biodata::{GnomadCounts, ScientificPValue, SourceIdentifier, Text};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::num::NonZeroU64;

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

fn assert_refused<T: Serialize + DeserializeOwned>(value: &T, wire: Value) {
    let read_error = serde_json::from_value::<T>(wire.clone())
        .err()
        .map(|error| error.to_string());
    assert!(
        read_error
            .as_deref()
            .is_some_and(|text| text.contains(REFUSAL)),
        "{wire} is refused with {REFUSAL} on read: {read_error:?}"
    );
    let write_error = serde_json::to_value(value).map_err(|error| error.to_string());
    assert_eq!(write_error, Err(REFUSAL.to_owned()), "{wire} on write");
}

fn assert_round_trip<T: Serialize + DeserializeOwned>(value: &T, wire: Value) -> Check {
    assert_eq!(
        serde_json::to_value(value)?,
        wire,
        "writing a safe value preserves its wire representation"
    );
    assert_eq!(
        serde_json::to_value(serde_json::from_value::<T>(wire.clone())?)?,
        wire,
        "reading and rewriting a safe value preserves its wire representation"
    );
    Ok(())
}

#[test]
fn optional_counts_use_the_same_safe_range_on_read_and_write() -> Check {
    let empty = json!({"data_type": "exomes"});
    let mut counts = serde_json::from_value::<GnomadCounts>(empty.clone())?;
    assert_round_trip(&counts, empty.clone())?;

    for field in ["ac", "an", "homozygote_count"] {
        let set_count = |counts: &mut GnomadCounts, count| match field {
            "ac" => counts.ac = count,
            "an" => counts.an = count,
            _ => counts.homozygote_count = count,
        };
        for count in [0, MAX] {
            set_count(&mut counts, Some(count));
            let mut wire = empty.clone();
            wire[field] = json!(count);
            assert_round_trip(&counts, wire)?;
        }
        set_count(&mut counts, Some(MAX + 1));
        let mut wire = empty.clone();
        wire[field] = json!(MAX + 1);
        assert_refused(&counts, wire);
        set_count(&mut counts, None);
    }
    Ok(())
}

#[test]
fn identifiers_use_the_same_safe_range_on_read_and_write() -> Check {
    let namespace = Text::new("unknown")?;
    let signed_max = i64::try_from(MAX)?;
    for id in [-signed_max, signed_max] {
        assert_round_trip(
            &SourceIdentifier::new(namespace.clone(), id),
            json!({"namespace": "unknown", "id": id}),
        )?;
    }
    for id in [-signed_max - 1, signed_max + 1] {
        assert_refused(
            &SourceIdentifier::new(namespace.clone(), id),
            json!({"namespace": "unknown", "id": id}),
        );
    }
    assert_round_trip(
        &SourceIdentifier::new(namespace.clone(), MAX),
        json!({"namespace": "unknown", "id": MAX}),
    )?;
    assert_refused(
        &SourceIdentifier::new(namespace.clone(), MAX + 1),
        json!({"namespace": "unknown", "id": MAX + 1}),
    );

    assert_round_trip(
        &SourceIdentifier::new(namespace.clone(), NonZeroU64::try_from(MAX)?),
        json!({"namespace": "unknown", "id": MAX}),
    )?;
    assert_refused(
        &SourceIdentifier::new(namespace.clone(), NonZeroU64::try_from(MAX + 1)?),
        json!({"namespace": "unknown", "id": MAX + 1}),
    );

    assert_round_trip(
        &SourceIdentifier::new(namespace.clone(), Box::<[u64]>::from([0, MAX])),
        json!({"namespace": "unknown", "id": [0, MAX]}),
    )?;
    assert_refused(
        &SourceIdentifier::new(namespace.clone(), Box::<[u64]>::from([0, MAX + 1])),
        json!({"namespace": "unknown", "id": [0, MAX + 1]}),
    );

    assert_round_trip(
        &SourceIdentifier::new(namespace, Text::new("9007199254740993")?),
        json!({"namespace": "unknown", "id": "9007199254740993"}),
    )
}

#[test]
fn scientific_p_value_exponents_use_the_same_safe_range_on_read_and_write() -> Check {
    let limit = -i64::try_from(MAX)?;
    let over = limit - 1;
    let valid = format!("1e{limit}").parse::<ScientificPValue>()?;
    assert_round_trip(&valid, json!({"mantissa": "1", "exponent": limit}))?;
    let invalid = format!("1e{over}").parse::<ScientificPValue>()?;
    assert_refused(&invalid, json!({"mantissa": "1", "exponent": over}));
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
            let attributes = lines.iter().take(index).rev().take_while(|line| {
                let line = line.trim();
                [
                    "#[",
                    "///",
                    "feature",
                    "serde(",
                    "schemars(",
                    "deserialize_with",
                    "serialize_with",
                    ")",
                ]
                .iter()
                .any(|start| line.starts_with(start))
            });
            let guarded = [
                "crate::safe_integer::deserialize",
                "crate::safe_integer::serialize",
            ]
            .iter()
            .all(|guard| attributes.clone().any(|line| line.contains(guard)));
            if !guarded {
                found.push(format!("{}:{}", path.display(), index + 1));
            }
        }
    }
    Ok(())
}

#[test]
fn every_wide_record_field_uses_the_shared_bound_in_both_directions() -> Check {
    let mut found = Vec::new();
    unguarded(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    )?;
    assert!(
        found.is_empty(),
        "64-bit fields missing a read or write bound: {found:?}"
    );
    Ok(())
}
