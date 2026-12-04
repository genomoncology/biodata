//! Pattern fragments for checked decimal storage bounds.
/// Positive canonical decimal text from one through `maximum`.
pub fn decimal(maximum: u64) -> String {
    let digits = maximum.to_string();
    let mut alternatives = vec![digits.clone()];
    if digits.len() > 1 {
        alternatives.push(format!("[1-9][0-9]{{0,{}}}", digits.len() - 2));
    }
    for (index, digit) in digits.bytes().enumerate() {
        let first = if index == 0 { b'1' } else { b'0' };
        if digit > first {
            alternatives.push(format!(
                "{}[{}-{}][0-9]{{{}}}",
                &digits[..index],
                char::from(first),
                char::from(digit - 1),
                digits.len() - index - 1
            ));
        }
    }
    format!("(?:{})", alternatives.join("|"))
}

/// Canonical positive decimal text with a minimum display width.
pub fn padded_decimal(maximum: u64, width: usize) -> String {
    let decimal = decimal(maximum);
    if width == 0 {
        return decimal;
    }
    format!(
        "(?=[0-9]{{{width},}}(?:[^0-9]|$))(?:(?=[0-9]{{{width}}}(?:[^0-9]|$))0*{decimal}|{decimal})"
    )
}

/// Decimal text that permits zero and any source-supplied leading zeros.
pub fn source_decimal(maximum: u64) -> String {
    format!("0*(?:0|{})", decimal(maximum))
}

/// Rust's Unicode White_Space alphabet, shared with trim and is_whitespace.
pub const WHITESPACE: &str =
    r"\x09-\x0d\x20\x85\xa0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000";

/// Keep a derived closed string vocabulary as an enum with aligned descriptions.
pub(crate) fn closed_choice(schema: &mut schemars::Schema) {
    let key = if schema.get("oneOf").is_some() {
        "oneOf"
    } else {
        "anyOf"
    };
    let Some(choices) = schema.get(key).and_then(|value| value.as_array()) else {
        return;
    };
    let mut values = Vec::with_capacity(choices.len());
    let mut descriptions = Vec::with_capacity(choices.len());
    for choice in choices {
        let Some(object) = choice.as_object() else {
            return;
        };
        let (Some(value), Some(description)) = (object.get("const"), object.get("description"))
        else {
            return;
        };
        if object.len() != 3
            || !value.is_string()
            || !description.is_string()
            || !object.get("type").is_some_and(|kind| kind == "string")
            || values.contains(value)
        {
            return;
        }
        values.push(value.clone());
        descriptions.push(description.clone());
    }
    if !values.is_empty() {
        schema.remove(key);
        schema.insert("type".into(), "string".into());
        schema.insert("enum".into(), values.into());
        schema.insert("x-enum-descriptions".into(), descriptions.into());
    }
}
