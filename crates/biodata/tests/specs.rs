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
use biodata::{Vocabulary, VocabularyTerm};
use serde_json::{Value, json};

const NAMES: &[&str] = &["Name", "Answer", "Written back as", "Says"];
const TERMS: &[&str] = &["Term", "Above it", "Apart from"];
const QUESTIONS: &[&str] = &["Question", "Answer"];
const REFUSED: &[&str] = &["Refused with", "Row at fault"];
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
    let mut terms = Vec::new();
    // Where a vocabulary stands that no table has asked about yet.
    let mut unused: Option<String> = None;
    for table in lines.split(|(_, line)| !line.contains('|')) {
        let Some((number, heading)) = table.first() else {
            continue;
        };
        let at = format!("{name}:{number}");
        let heading = cells(heading, &at);
        let rule = table.get(1).map(|(_, line)| (*line).to_owned());
        let dashes = format!("|{}", "---|".repeat(heading.len()));
        assert_eq!(rule, Some(dashes), "under the heading at {at}");
        assert!(table.len() > 2, "no row under the heading at {at}");
        let rows: Vec<_> = table[2..]
            .iter()
            .map(|(number, line)| {
                let at = format!("{name}:{number}");
                let cells = cells(line, &at);
                assert_eq!(cells.len(), heading.len(), "cells at {at}");
                (cells, at)
            })
            .collect();
        match heading.as_slice() {
            NAMES => names(&rows),
            TERMS => {
                assert_eq!(unused, None, "no table asks about this vocabulary");
                terms = rows.iter().map(|(cells, at)| term(cells, at)).collect();
                unused = Some(at);
            }
            QUESTIONS => {
                questions(&terms, &rows, &at);
                unused = None;
            }
            REFUSED => {
                refused(&terms, &rows, &at);
                unused = None;
            }
            _ => panic!("unknown heading at {at}"),
        }
        tables += 1;
    }
    assert_eq!(unused, None, "no table asks about this vocabulary");
    assert!(tables > 0, "{name}:1 has no table on the page");
}

fn cells<'a>(line: &'a str, at: &str) -> Vec<&'a str> {
    let inner = line
        .strip_prefix('|')
        .and_then(|line| line.strip_suffix('|'))
        .unwrap_or_else(|| panic!("a table line starts and ends with | at {at}"));
    let cells: Vec<_> = inner.split('|').map(str::trim).collect();
    assert!(!cells.contains(&""), "empty cell at {at}");
    cells
}

/// A row's cells, and where the row is.
type Cells<'a> = (Vec<&'a str>, String);

fn term(cells: &[&str], at: &str) -> VocabularyTerm {
    let list = |cell: &str, none| match cell {
        cell if cell == none => [].into(),
        cell => cell.split(", ").map(|id| code(id, at).into()).collect(),
    };
    let mut term = VocabularyTerm::new(match cells[0] {
        "no name" => "".into(),
        id => code(id, at).into(),
    });
    term.parents = list(cells[1], "nothing");
    term.apart = list(cells[2], "nobody has said");
    term
}

fn questions(terms: &[VocabularyTerm], rows: &[Cells], at: &str) {
    let vocabulary = Vocabulary::new(terms)
        .unwrap_or_else(|refusal| panic!("the vocabulary before {at} is refused: {refusal}"));
    for (cells, at) in rows {
        let (question, page) = (cells[0], cells[1]);
        let code = answer(&vocabulary, question, at);
        assert!(
            page == code,
            "{question} The page says {page}, and the code says {code}, at {at}"
        );
    }
}

/// The code's answer, in the page's words.
fn answer(vocabulary: &Vocabulary, question: &str, at: &str) -> String {
    let pieces: Vec<_> = question.split('`').collect();
    let words: Vec<_> = pieces.iter().step_by(2).copied().collect();
    let ids: Vec<_> = pieces.iter().skip(1).step_by(2).copied().collect();
    let unknown = |id: &&&str| !vocabulary.knows(id);
    let said = |answer| match answer {
        Some(true) => "yes",
        Some(false) => "no",
        None if ids.iter().any(|id| unknown(&id)) => "unknown term",
        None => "nobody has said",
    };
    let list = |found: Vec<&str>| {
        let coded: Vec<_> = found.iter().map(|id| format!("`{id}`")).collect();
        let mut text = if coded.is_empty() {
            "nothing".to_owned()
        } else {
            coded.join(", ")
        };
        for id in ids.iter().filter(unknown) {
            text += &format!("; `{id}` is unknown");
        }
        text
    };
    match (words.join("_").as_str(), ids.as_slice()) {
        ("Is _ known?", [id]) => said(Some(vocabulary.knows(id))).to_owned(),
        ("Is _ a kind of _?", [id, wider]) => said(vocabulary.is_a(id, wider)).to_owned(),
        ("The rule asks for _. Is _ apart?", [asked, has]) => {
            said(vocabulary.apart(asked, has)).to_owned()
        }
        ("What is above _?" | "What is above _ and _?", _) => list(vocabulary.above(&ids)),
        ("What is under _?" | "What is under _ and _?", _) => list(vocabulary.under(&ids)),
        _ => panic!("unknown question {question:?} at {at}"),
    }
}

fn refused(terms: &[VocabularyTerm], rows: &[Cells], at: &str) {
    let [(cells, _)] = rows else {
        panic!("a refused vocabulary has one row at {at}");
    };
    let refusal = Vocabulary::new(terms)
        .err()
        .unwrap_or_else(|| panic!("the page says {}, and the code takes it, at {at}", cells[0]));
    let id = match &*terms[refusal.position].id {
        "" => "no name".to_owned(),
        id => format!("`{id}`"),
    };
    let code = [
        format!("`{}`", refusal.code.code()),
        format!("{}, {id}", refusal.position + 1),
    ];
    assert!(
        cells[..] == code,
        "the page says {cells:?}, and the code says {code:?}, at {at}"
    );
}

/// Checks a table of alteration names.
fn names(rows: &[Cells]) {
    let rows: Vec<Row> = rows.iter().map(|(cells, at)| row(cells, at)).collect();
    for row in rows.iter().filter(|row| row.read) {
        says(row, &rows);
    }
}

fn code<'a>(text: &'a str, at: &str) -> &'a str {
    text.strip_prefix('`')
        .and_then(|text| text.strip_suffix('`'))
        .filter(|text| !text.is_empty() && !text.contains('`'))
        .unwrap_or_else(|| panic!("{text} needs one pair of backticks at {at}"))
}

/// Checks a row's name, answer and spelling, and a refusal's code and place.
fn row(cells: &[&str], at: &str) -> Row {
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
