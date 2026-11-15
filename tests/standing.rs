//! liaison-agent: the rule of a standing session, written once for the pack's
//! programs. A program reads the rows of a `gc session list --json` it has
//! already read and asks whether a standing session of a name runs.

use serde_json::{Value, json};
use weforge_method::standing::{NAMES, running};

fn row(alias: &str, template: &str, closed: bool, state: &str) -> Value {
    json!({"alias": alias, "template": template, "closed": closed, "state": state})
}

#[test]
fn the_standing_sessions_are_the_mayor_and_the_liaison() {
    assert_eq!(NAMES, ["mayor", "liaison"]);
}

#[test]
fn a_row_by_alias_or_template_s_last_element_is_running() {
    let by_alias = [row("mayor", "", false, "active")];
    assert_eq!(running(&by_alias, "mayor"), Some(&by_alias[0]));

    let by_template = [row("", "weforge.liaison", false, "awake")];
    assert_eq!(running(&by_template, "liaison"), Some(&by_template[0]));

    let by_bare_template = [row("", "mayor", false, "active")];
    assert_eq!(
        running(&by_bare_template, "mayor"),
        Some(&by_bare_template[0])
    );

    // Only the template's last dot-separated element names the session.
    let by_middle = [row("", "liaison.helper", false, "active")];
    assert_eq!(running(&by_middle, "liaison"), None);

    // A row for another name is not this name's.
    let other = [row("hand", "weforge.hand", false, "active")];
    assert_eq!(running(&other, "mayor"), None);
    assert_eq!(running(&other, "liaison"), None);

    // The first running row among several is the one answered.
    let several = [
        row("mayor", "", true, "active"),
        row("mayor", "", false, "asleep"),
        row("mayor", "", false, "active"),
    ];
    assert_eq!(running(&several, "mayor"), Some(&several[2]));
}

#[test]
fn a_closed_or_asleep_row_is_not_running() {
    for (closed, state) in [
        (true, "active"),
        (true, "awake"),
        (false, "asleep"),
        (false, "closed"),
        (false, "creating"),
        (false, ""),
    ] {
        let rows = [row("mayor", "mayor", closed, state)];
        assert_eq!(running(&rows, "mayor"), None, "closed {closed}, {state}");
    }
    // A row with no state, or a state that is not text, is not running.
    let rows = [
        json!({"alias": "mayor"}),
        json!({"alias": "mayor", "state": 1}),
    ];
    assert_eq!(running(&rows, "mayor"), None);
    assert_eq!(running(&[], "mayor"), None);
}
