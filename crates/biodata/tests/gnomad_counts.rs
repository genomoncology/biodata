//! gnomAD records preserve stated counts independently of ratios and frequencies.
//! All examples are synthetic and released under the repository's MIT license.
#![cfg(feature = "schema")]

use biodata::{Constraint, GnomadCounts};
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

fn check_count<T: DeserializeOwned + Serialize + JsonSchema>(
    base: Value,
    field: &str,
    stated: Value,
    zero: Value,
    invalid: &[Value],
) -> Check {
    let schema = schemars::schema_for!(T).to_value();
    let validator = jsonschema::validator_for(&schema)?;
    let fields = base.as_object().ok_or("expected an object")?;
    let with_count = |count| {
        let mut object = fields.clone();
        object.insert(field.to_owned(), count);
        Value::Object(object)
    };
    for record in [base.clone(), with_count(stated), with_count(zero)] {
        let parsed: T = serde_json::from_value(record.clone())?;
        assert_eq!(serde_json::to_value(parsed)?, record, "preserve {field}");
        assert!(validator.is_valid(&record), "schema accepts {record}");
    }
    for count in invalid {
        let record = with_count(count.clone());
        assert!(
            serde_json::from_value::<T>(record.clone()).is_err(),
            "refuse {record}"
        );
        assert!(!validator.is_valid(&record), "schema refuses {record}");
    }
    Ok(())
}

#[test]
fn hemizygote_count_is_optional_and_unsigned() -> Check {
    check_count::<GnomadCounts>(
        json!({"data_type": "genomes"}),
        "hemizygote_count",
        json!(17),
        json!(0),
        &[json!(-1), json!(biodata::safe_integer::MAX + 1)],
    )
}

#[test]
fn observed_loss_of_function_count_is_optional_and_whole() -> Check {
    check_count::<Constraint>(
        json!({"transcript": "NM_000001", "version": "synthetic"}),
        "obs_lof",
        json!(3),
        json!(0),
        &[json!(-1), json!(0.5), json!(biodata::safe_integer::MAX + 1)],
    )
}

#[test]
fn expected_loss_of_function_count_is_optional_and_fractional() -> Check {
    check_count::<Constraint>(
        json!({"transcript": "NM_000001", "version": "synthetic"}),
        "exp_lof",
        json!(8.375),
        json!(0.0),
        &[json!(-0.25)],
    )
}

#[test]
fn expected_count_refuses_negative_and_nonfinite_inputs() {
    use biodata::{Error, ExpectedCount};

    assert_eq!(
        ExpectedCount::try_from(-0.25),
        Err(Error::CountNegative),
        "a finite negative count has its own refusal"
    );
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            ExpectedCount::try_from(value),
            Err(Error::NumberNonFinite),
            "only finite counts can reach JSON"
        );
    }
}
