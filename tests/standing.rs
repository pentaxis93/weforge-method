//! liaison-agent: the rule of a standing session, written once for the pack's
//! programs. A program reads the rows of a `gc session list --json` it has
//! already read and asks whether a standing session of a name runs.

use serde_json::{Value, json};
use weforge_method::clock::Utc;
use weforge_method::standing::{NAMES, owed, running};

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

fn at(text: &str) -> Utc {
    Utc::parse(text).unwrap()
}

fn mail(id: &str, from: &str, created_at: &str, read: bool) -> Value {
    json!({"id": id, "from": from, "created_at": created_at, "read": read})
}

fn mayor_active(last_active: &str) -> Value {
    json!({"alias": "mayor", "template": "mayor", "closed": false, "state": "active", "last_active": last_active})
}

#[test]
fn mail_before_the_last_activity_is_not_owed() {
    // The Mayor was active after the mail came, so the mail was shown at that
    // turn's prompts: unread, and no sign of a stuck session.
    let session = mayor_active("2026-11-07T11:50:00Z");
    let inbox = json!({"messages": [mail("m1", "wake", "2026-11-07T11:40:00Z", false)]});
    assert_eq!(
        owed(&session, &inbox, at("2026-11-07T12:00:00Z")).unwrap(),
        None
    );
}

#[test]
fn mail_from_the_session_itself_is_not_owed() {
    let session = mayor_active("2026-11-07T11:00:00Z");
    let inbox = json!({"messages": [mail("m1", "mayor", "2026-11-07T11:40:00Z", false)]});
    assert_eq!(
        owed(&session, &inbox, at("2026-11-07T12:00:00Z")).unwrap(),
        None
    );
}

#[test]
fn read_mail_is_not_owed_and_a_null_inbox_is_empty() {
    let session = mayor_active("2026-11-07T11:00:00Z");
    let read = json!({"messages": [mail("m1", "wake", "2026-11-07T11:40:00Z", true)]});
    assert_eq!(
        owed(&session, &read, at("2026-11-07T12:00:00Z")).unwrap(),
        None
    );
    let empty = json!({"messages": null});
    assert_eq!(
        owed(&session, &empty, at("2026-11-07T12:00:00Z")).unwrap(),
        None
    );
}

#[test]
fn the_oldest_owed_mail_s_age_is_given() {
    let session = mayor_active("2026-11-07T11:00:00Z");
    let inbox = json!({"messages": [
        mail("newer", "wake", "2026-11-07T11:50:00Z", false),
        mail("older", "liaison", "2026-11-07T11:30:00Z", false),
        mail("before", "wake", "2026-11-07T10:00:00Z", false),
    ]});
    let owed = owed(&session, &inbox, at("2026-11-07T12:00:00Z"))
        .unwrap()
        .expect("two mails are owed");
    assert_eq!(owed.oldest_id, "older");
    assert_eq!(owed.age, 30 * 60);
    assert_eq!(owed.ids, ["newer", "older"]);
}

#[test]
fn a_session_with_no_recorded_activity_owes_every_unread_mail() {
    // Gas City's zero time and a missing field both mean no activity.
    for last_active in [json!("0001-01-01T00:00:00Z"), Value::Null] {
        let session = json!({"alias": "mayor", "state": "active", "last_active": last_active});
        let inbox = json!({"messages": [mail("m1", "wake", "2026-11-07T11:00:00Z", false)]});
        let owed = owed(&session, &inbox, at("2026-11-07T12:00:00Z"))
            .unwrap()
            .expect("owed");
        assert_eq!(owed.age, 60 * 60);
    }
}

#[test]
fn an_inbox_or_mail_that_cannot_be_read_is_an_error() {
    let session = mayor_active("2026-11-07T11:00:00Z");
    let now = at("2026-11-07T12:00:00Z");
    assert!(owed(&session, &json!({}), now).is_err());
    assert!(owed(&session, &json!({"messages": "none"}), now).is_err());
    let undated = json!({"messages": [{"id": "m1", "from": "wake", "read": false}]});
    assert!(owed(&session, &undated, now).is_err());
}
