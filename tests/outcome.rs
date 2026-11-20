//! An order's outcome: the one JSON object upstream reads from the file
//! `GC_ORDER_OUTCOME_FILE` names (`internal/orders/exec_outcome.go`).

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;

use serde_json::{Value, json};
use weforge_method::outcome::{Outcome, declare};

type Env = HashMap<OsString, OsString>;

fn env_with(file: &std::path::Path) -> Env {
    HashMap::from([(
        OsString::from("GC_ORDER_OUTCOME_FILE"),
        file.as_os_str().to_owned(),
    )])
}

fn read(file: &std::path::Path) -> Value {
    serde_json::from_str(&fs::read_to_string(file).expect("the outcome file was written"))
        .expect("the outcome file holds one JSON object")
}

#[test]
fn a_skip_writes_upstream_s_object() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("outcome.json");

    declare(&env_with(&file), Outcome::Skipped, "gc is down", &[]).unwrap();

    assert_eq!(
        read(&file),
        json!({"outcome": "skipped", "reason": "gc is down", "scopes": []})
    );
}

#[test]
fn a_partial_names_its_scopes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("outcome.json");
    let scopes = [
        ("owed".to_string(), "mail inbox timed out".to_string()),
        ("hands".to_string(), "session list failed".to_string()),
    ];

    declare(
        &env_with(&file),
        Outcome::Partial,
        "2 of 5 cases skipped",
        &scopes,
    )
    .unwrap();

    let written = read(&file);
    assert_eq!(written["outcome"], "partial");
    assert_eq!(written["reason"], "2 of 5 cases skipped");
    let listed = written["scopes"].as_array().expect("scopes is a list");
    assert_eq!(listed.len(), 2);
    assert_eq!(
        listed[0],
        json!({"scope": "owed", "reason": "mail inbox timed out"})
    );
    for scope in listed {
        // Upstream rejects any other field.
        let mut keys: Vec<&str> = scope
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, ["reason", "scope"]);
    }
}

#[test]
fn no_variable_writes_nothing() {
    // A run by hand has no outcome file: declaring is not an error and there is
    // nowhere to write, so the empty name must not be opened as a path either.
    assert!(declare(&Env::new(), Outcome::Skipped, "by hand", &[]).is_ok());
    let empty = HashMap::from([(OsString::from("GC_ORDER_OUTCOME_FILE"), OsString::new())]);
    assert!(declare(&empty, Outcome::Partial, "by hand", &[]).is_ok());
}
