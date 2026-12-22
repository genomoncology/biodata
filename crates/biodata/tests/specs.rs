//! Every table row in the pages under `specs/` holds, as people read it.
#![allow(
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "the test reads pages and fails by panicking"
)]

#[path = "support/cases.rs"]
mod cases;
use serde_json::{Value, json};

const HEADINGS: [&str; 4] = ["Name", "Answer", "Written back as", "Says"];
/// How a page names the items of a list.
const ITEMS: [&str; 4] = ["first", "second", "third", "fourth"];
const NONE: &str = "—";

struct Row {
    at: String,
    read: bool,
    parts: Vec<(String, String)>,
    json: Value,
}

#[test]
fn every_page_says_what_the_code_does() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let mut pages = 0;
    for file in std::fs::read_dir(root).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            let name = path.file_name().unwrap().to_str().unwrap();
            page(
                &format!("specs/{name}"),
                &std::fs::read_to_string(&path).unwrap(),
            );
            pages += 1;
        }
    }
    assert!(pages > 0, "specs/ has no page");
}

fn page(name: &str, text: &str) {
    let lines: Vec<_> = (1..).zip(text.lines()).collect();
    let mut tables = 0;
    for table in lines.split(|(_, line)| !line.contains('|')) {
        let Some((number, heading)) = table.first() else {
            continue;
        };
        let at = format!("{name}:{number}");
        assert_eq!(cells(heading, &at), HEADINGS, "unknown heading at {at}");
        let rule = table.get(1).map(|(_, line)| *line);
        assert_eq!(rule, Some("|---|---|---|---|"), "under the heading at {at}");
        assert!(table.len() > 2, "no row under the heading at {at}");
        let rows: Vec<Row> = table[2..]
            .iter()
            .map(|(number, line)| row(line, &format!("{name}:{number}")))
            .collect();
        for row in rows.iter().filter(|row| row.read) {
            says(row, &rows);
        }
        tables += 1;
    }
    assert!(tables > 0, "{name}:1 has no table on the page");
}

fn cells<'a>(line: &'a str, at: &str) -> Vec<&'a str> {
    let inner = line
        .strip_prefix('|')
        .and_then(|line| line.strip_suffix('|'))
        .unwrap_or_else(|| panic!("a table line starts and ends with | at {at}"));
    let cells: Vec<_> = inner.split('|').map(str::trim).collect();
    assert_eq!(cells.len(), HEADINGS.len(), "cells at {at}");
    assert!(!cells.contains(&""), "empty cell at {at}");
    cells
}

fn code<'a>(text: &'a str, at: &str) -> &'a str {
    text.strip_prefix('`')
        .and_then(|text| text.strip_suffix('`'))
        .filter(|text| !text.is_empty() && !text.contains('`'))
        .unwrap_or_else(|| panic!("{text} needs one pair of backticks at {at}"))
}

/// Checks a row's name, answer and spelling, and a refusal's code and place.
fn row(line: &str, at: &str) -> Row {
    let cells = cells(line, at);
    let input = code(cells[0], at);
    let at = format!("{at} `{input}`");
    let parts: Vec<(String, String)> = cells[3]
        .split("<br>")
        .map(|part| {
            let (path, value) = code(part, &at)
                .split_once(" = ")
                .unwrap_or_else(|| panic!("{part} needs a part, ` = ` and a value at {at}"));
            (path.to_owned(), value.to_owned())
        })
        .collect();
    let outcome = match cells[1] {
        "read" => "parsed",
        "not supported" => "unsupported",
        "not valid" => "invalid",
        other => panic!("unknown answer {other:?} at {at}"),
    };
    let read = outcome == "parsed";
    let expected = if read {
        json!({"input": input, "outcome": outcome, "render": code(cells[2], &at)})
    } else {
        assert_eq!(cells[2], NONE, "a refused name isn't written back at {at}");
        let [(first, reason), (second, place)] = parts.as_slice() else {
            panic!("a refused name says its code and at, and no more, at {at}");
        };
        assert_eq!([first, second], ["code", "at"], "{at}");
        json!({"input": input, "outcome": outcome, "code": reason, "span": span(input, place, &at)})
    };
    let json = cases::check(&expected, biodata::alteration::parse, &at);
    Row {
        at,
        read,
        parts,
        json: json["value"].clone(),
    }
}

fn span(input: &str, place: &str, at: &str) -> [usize; 2] {
    if place == "the end" {
        return [input.len(); 2];
    }
    let place = if place == "a space" { " " } else { place };
    let found: Vec<_> = input.match_indices(place).collect();
    assert_eq!(found.len(), 1, "{place:?} must be in the name once at {at}");
    [found[0].0, found[0].0 + place.len()]
}

/// Checks each stated part. A part that is `not given` must be given in another
/// row of the table, so a misspelled part can't pass.
fn says(row: &Row, table: &[Row]) {
    let at = &row.at;
    for (path, expected) in &row.parts {
        let found = find(&row.json, path);
        if expected == "not given" {
            assert!(found.is_empty(), "{path} is given at {at}");
            assert!(
                table
                    .iter()
                    .any(|other| !find(&other.json, path).is_empty()),
                "no row of this table gives {path}, so check its spelling at {at}"
            );
            continue;
        }
        let values: Vec<String> = found
            .iter()
            .filter(|value| !value.is_object() && !value.is_array())
            .map(|value| value.as_str().map_or(value.to_string(), str::to_owned))
            .collect();
        assert_eq!(values, [expected.as_str()], "{path} at {at}");
    }
}

/// Every value whose path ends with the given one.
fn find<'a>(value: &'a Value, path: &str) -> Vec<&'a Value> {
    fn walk<'a>(value: &'a Value, here: &str, path: &str, found: &mut Vec<&'a Value>) {
        if here.ends_with(&format!(".{path}")) && !value.is_null() {
            found.push(value);
        }
        match value {
            Value::Object(parts) => {
                for (key, part) in parts {
                    walk(part, &format!("{here}.{key}"), path, found);
                }
            }
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    walk(item, &format!("{here}.{}", ITEMS[index]), path, found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    walk(value, "", path, &mut found);
    found
}
