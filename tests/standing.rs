//! liaison-agent: the rule of a standing session, written once for the pack's
//! programs. A program reads the rows of a `gc session list --json` it has
//! already read and asks whether a standing session of a name runs.

use serde_json::{Value, json};
use weforge_method::clock::Utc;
use weforge_method::standing::{Activity, NAMES, Owed, running};

/// `standing::owed` for a session with no nudge on record.
fn owed(session: &Value, inbox: &Value, now: Utc) -> Result<Option<Owed>, String> {
    weforge_method::standing::owed(session, inbox, &Activity::default(), now)
}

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

/// The Mayor's row last active at `last_active`, a nudge last delivered at
/// `delivered`.
fn nudged_mayor(last_active: &str, delivered: Option<&str>) -> Value {
    let mut row = mayor_active(last_active);
    row["last_nudge_delivered_at"] = json!(delivered);
    row
}

/// Whether a mail of 11:20 is owed at 12:00 by a Mayor seen active at 11:00 and
/// then, as its row says, at `session`'s time.
fn owed_after(activity: &Activity, session: &Value) -> bool {
    let inbox = json!({"messages": [mail("m1", "wake", "2026-11-07T11:20:00Z", false)]});
    weforge_method::standing::owed(session, &inbox, activity, at("2026-11-07T12:00:00Z"))
        .unwrap()
        .is_some()
}

fn seen_at_eleven() -> Activity {
    let mut activity = Activity::default();
    activity.see(&mayor_active("2026-11-07T11:00:00Z"));
    activity
}

#[test]
fn activity_is_an_echo_up_to_five_seconds_past_the_sweeps_nudge() {
    let mut activity = seen_at_eleven();
    activity.nudging(at("2026-11-07T11:30:00Z"), at("2026-11-07T11:31:00Z"));
    activity.nudged(at("2026-11-07T11:30:12Z"));
    for (last_active, echo) in [
        ("2026-11-07T11:29:59Z", false),
        ("2026-11-07T11:30:00Z", true),
        ("2026-11-07T11:30:17Z", true),
        ("2026-11-07T11:30:18Z", false),
    ] {
        let session = mayor_active(last_active);
        assert_eq!(owed_after(&activity, &session), echo, "{last_active}");
    }
}

#[test]
fn activity_is_an_echo_from_a_minute_before_a_delivery_gc_records() {
    let activity = seen_at_eleven();
    for (last_active, echo) in [
        ("2026-11-07T11:28:59Z", false),
        ("2026-11-07T11:29:00Z", true),
        ("2026-11-07T11:30:05Z", true),
        ("2026-11-07T11:30:06Z", false),
    ] {
        let session = nudged_mayor(last_active, Some("2026-11-07T11:30:00Z"));
        assert_eq!(owed_after(&activity, &session), echo, "{last_active}");
    }
}

#[test]
fn an_echo_no_older_than_half_a_minute_may_be_a_turn() {
    for (time, echo) in [
        ("2026-11-07T11:59:30Z", false),
        ("2026-11-07T11:59:29Z", true),
    ] {
        let mut activity = seen_at_eleven();
        activity.nudging(at(time), at(time));
        assert_eq!(owed_after(&activity, &mayor_active(time)), echo, "{time}");
    }
}

#[test]
fn a_row_with_no_activity_does_not_replace_the_sessions_own() {
    // Gas City lists its zero time where it could not read the pane.
    let mut activity = seen_at_eleven();
    for last_active in [json!("0001-01-01T00:00:00Z"), Value::Null] {
        activity.see(&json!({"alias": "mayor", "last_active": last_active}));
    }
    assert_eq!(activity, seen_at_eleven());
}

#[test]
fn an_echo_is_not_seen_as_activity_of_the_sessions_own() {
    let mut activity = seen_at_eleven();
    activity.nudging(at("2026-11-07T11:30:00Z"), at("2026-11-07T11:30:00Z"));
    activity.see(&mayor_active("2026-11-07T11:30:02Z"));
    assert_eq!(activity, {
        let mut kept = seen_at_eleven();
        kept.nudging(at("2026-11-07T11:30:00Z"), at("2026-11-07T11:30:00Z"));
        kept
    });
}

#[test]
fn a_session_that_never_had_activity_keeps_that_as_its_own() {
    let mut activity = Activity::default();
    activity.see(&mayor_active("0001-01-01T00:00:00Z"));
    activity.nudging(at("2026-11-07T11:30:00Z"), at("2026-11-07T11:30:00Z"));
    assert!(owed_after(&activity, &mayor_active("2026-11-07T11:30:02Z")));
}

#[test]
fn the_latest_eight_nudges_are_kept() {
    let mut activity = seen_at_eleven();
    for minute in 30..39 {
        let time = at(&format!("2026-11-07T11:{minute}:00Z"));
        activity.nudging(time, time);
    }
    assert!(!owed_after(
        &activity,
        &mayor_active("2026-11-07T11:30:00Z")
    ));
    assert!(owed_after(&activity, &mayor_active("2026-11-07T11:31:00Z")));
}
