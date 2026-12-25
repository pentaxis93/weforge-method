//! The Mayor's proposal: its fields, their bounds, its rendering, and the UTC
//! times its deadlines are written in.

use std::collections::HashMap;
use std::ffi::OsString;

use regex::Regex;
use serde_json::{Value, json};
use weforge_method::channel::message::{
    Alert, Choice, CommandArgs, Invalid, Need, Proposal, Rendering, Window, input_schema,
    names_a_relative_day, render, render_reminder,
};
use weforge_method::clock::Utc;

fn tool_input() -> Value {
    json!({
        "slug": "mayor-channel",
        "position": "Part 1a is built; Part 1b waits on its merge.",
        "proposal": "Merge part 1a now.\nIt changes no public contract.",
        "options": [
            {"label": "Merge now", "tradeoff": "Unblocks 1b; the review stands."},
            {"label": "Wait a day", "tradeoff": "Costs a day; nothing else."},
        ],
        "reason": "The review found nothing open.",
    })
}

fn waiting_input() -> Value {
    json!({
        "slug": "mayor-channel",
        "position": "The deploy of metal-1 waits.",
        "proposal": "Restart metal-1 after the deploy.",
        "waits": true,
    })
}

fn refused(result: Result<Proposal, Invalid>) -> Invalid {
    result.expect_err("the input should be refused")
}

fn with(mut input: Value, key: &str, value: Value) -> Value {
    input[key] = value;
    input
}

fn without(mut input: Value, key: &str) -> Value {
    input.as_object_mut().unwrap().remove(key);
    input
}

fn command() -> CommandArgs {
    CommandArgs {
        slug: "mayor-channel".into(),
        position: "The drill.".into(),
        proposal: "Run the drill.".into(),
        options: vec![
            Choice {
                label: "Run".into(),
                tradeoff: "Proves the carrier.".into(),
            },
            Choice {
                label: "Skip".into(),
                tradeoff: "Proves nothing.".into(),
            },
        ],
        reason: Some("The drill is the proof.".into()),
        deadline_hours: None,
        deadline_minutes: None,
        deadline_reason: None,
        waits: false,
        needs: None,
        takes_minutes: None,
        cause: None,
        lapses_at: None,
        send_back: None,
    }
}

fn rendering(deadline: Option<Utc>, open: usize) -> Rendering {
    Rendering {
        deadline,
        open,
        due: None,
        liaison: true,
    }
}

/// The lines under the "How to answer:" heading.
fn answer(text: &str) -> &str {
    let (_, answer) = text.split_once("How to answer:\n").expect("an answer");
    answer
}

/// The answer asks for no terminal and no store command.
fn assert_no_command(text: &str) {
    for command in ["gc ", "bd ", "comment <id>", "attach"] {
        assert!(!text.contains(command), "{command} in\n{text}");
    }
}

fn deadline() -> Utc {
    Utc::parse("2026-11-10T18:00:00Z").unwrap()
}

// The proposal from the tool.

#[test]
fn a_valid_tool_input_parses_with_its_defaults_filled() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    assert_eq!(proposal.slug, "mayor-channel");
    assert_eq!(proposal.window, Window::Hours(72));
    assert!(!proposal.waits);
    assert_eq!(proposal.deadline_reason, None);
    assert_eq!(proposal.options.len(), 2);
    assert_eq!(proposal.options[0].label, "Merge now");
    assert_eq!(
        proposal.reason.as_deref(),
        Some("The review found nothing open.")
    );
}

#[test]
fn a_shortened_deadline_with_its_reason_parses() {
    let input = with(
        with(tool_input(), "deadline_hours", json!(48)),
        "deadline_reason",
        json!("1b waits on it"),
    );
    let proposal = Proposal::from_tool(&input).unwrap();
    assert_eq!(proposal.window, Window::Hours(48));
    assert_eq!(proposal.deadline_reason.as_deref(), Some("1b waits on it"));

    let default = with(tool_input(), "deadline_hours", json!(72));
    assert_eq!(
        Proposal::from_tool(&default).unwrap().window,
        Window::Hours(72)
    );
}

#[test]
fn a_proposal_round_trips_through_json() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    let text = serde_json::to_string(&proposal).unwrap();
    assert_eq!(serde_json::from_str::<Proposal>(&text).unwrap(), proposal);
}

#[test]
fn the_five_item_fields_are_taken_and_recorded_with_the_lapse_normalized() {
    let mut input = tool_input();
    input["needs"] = json!("word");
    input["takes_minutes"] = json!(5);
    input["cause"] = json!("decision");
    input["lapses_at"] = json!("2026-11-20T09:30:00.250Z");
    input["send_back"] = json!("The code on your phone: the city cannot read it.");

    let proposal = Proposal::from_tool(&input).unwrap();
    let record = serde_json::to_value(&proposal).unwrap();

    assert_eq!(record["needs"], json!("word"));
    assert_eq!(record["takes_minutes"], json!(5));
    assert_eq!(record["cause"], json!("decision"));
    assert_eq!(record["lapses_at"], json!("2026-11-20T09:30:00Z"));
    assert_eq!(record["send_back"], input["send_back"]);
    assert_eq!(
        serde_json::from_value::<Proposal>(record).unwrap(),
        Proposal {
            asked_hours: None,
            ..proposal
        }
    );
}

#[test]
fn an_item_field_that_breaks_its_rule_is_refused_naming_it() {
    for (field, value) in [
        ("needs", json!("sign-in")),
        ("needs", json!("")),
        ("needs", json!("hand")),
        ("takes_minutes", json!(0)),
        ("takes_minutes", json!(-5)),
        ("takes_minutes", json!(1.5)),
        ("takes_minutes", json!("5")),
        ("takes_minutes", json!(4_294_967_296_u64)),
        ("cause", json!("")),
        ("cause", json!("Decision")),
        ("cause", json!("sign_in")),
        ("cause", json!("-sign-in")),
        ("cause", json!("sign--in")),
        ("cause", json!("sign-in-")),
        ("cause", json!("sign in")),
        ("lapses_at", json!("2026-11-20")),
        ("lapses_at", json!("2026-11-20T09:30:00+01:00")),
        ("lapses_at", json!("soon")),
        ("send_back", json!("  ")),
        ("send_back", json!("The code.\nAnd the date.")),
    ] {
        let invalid = refused(Proposal::from_tool(&with(
            tool_input(),
            field,
            value.clone(),
        )));
        assert_eq!(invalid.field, field, "{value}");
    }
}

#[test]
fn a_hand_waits_and_a_word_may_wait_too() {
    for need in ["hand", "word"] {
        let input = with(waiting_input(), "needs", json!(need));
        let proposal = Proposal::from_tool(&input).unwrap();
        assert!(proposal.waits, "{need}");
        assert_eq!(serde_json::to_value(&proposal).unwrap()["needs"], need);
    }
    let cause = with(tool_input(), "cause", json!("2fa-sign-in"));
    assert_eq!(
        Proposal::from_tool(&cause).unwrap().cause.as_deref(),
        Some("2fa-sign-in")
    );
}

#[test]
fn a_need_that_is_not_given_is_read_from_waits_and_never_written() {
    for (input, need) in [(tool_input(), Need::Word), (waiting_input(), Need::Hand)] {
        let proposal = Proposal::from_tool(&input).unwrap();
        assert_eq!(proposal.need(), need);
        assert_eq!(proposal.needs, None);
    }
}

#[test]
fn the_command_takes_the_item_fields() {
    let mut args = command();
    args.needs = Some("word".into());
    args.takes_minutes = Some(3);
    args.cause = Some("decision".into());
    args.lapses_at = Some("2026-11-20T09:30:00Z".into());
    args.send_back = Some("The code.".into());

    let proposal = Proposal::from_command(&args).unwrap();

    assert_eq!(proposal.needs, Some(Need::Word));
    assert_eq!(proposal.takes_minutes, Some(3));
    assert_eq!(proposal.cause.as_deref(), Some("decision"));
    assert_eq!(
        proposal.lapses_at,
        Some(Utc::parse("2026-11-20T09:30:00Z").unwrap())
    );
    assert_eq!(proposal.send_back.as_deref(), Some("The code."));
}

/// A record as it was written before `needs`, of a clocked ask that waited
/// because the city set no `proposal_deadline`.
const UNCLOCKED: &str = r#"{"slug":"mayor-channel","position":"Part 1a is built; Part 1b waits on its merge.","proposal":"Merge part 1a now.\nIt changes no public contract.","options":[{"label":"Merge now","tradeoff":"Unblocks 1b; the review stands."},{"label":"Wait a day","tradeoff":"Costs a day; nothing else."}],"reason":"The review found nothing open.","window":"None","deadline_reason":null,"waits":true,"unclocked":true}"#;

#[test]
fn an_old_unclocked_record_reads_as_a_word_and_is_written_as_one() {
    let read: Proposal = serde_json::from_str(UNCLOCKED).unwrap();
    assert_eq!(read.needs, Some(Need::Word));
    assert_eq!(
        serde_json::to_string(&read).unwrap(),
        UNCLOCKED.replace(r#""unclocked":true"#, r#""needs":"word""#)
    );

    let explicit = UNCLOCKED.replace(r#""unclocked":true"#, r#""unclocked":true,"needs":"hand""#);
    let read: Proposal = serde_json::from_str(&explicit).unwrap();
    assert_eq!(read.needs, Some(Need::Hand));
}

#[test]
fn with_no_line_a_clocked_proposal_waits_for_a_word_as_an_old_one_did() {
    let held = Proposal::from_tool(&tool_input())
        .unwrap()
        .under(None)
        .unwrap();
    assert!(held.waits);
    assert_eq!(held.needs, Some(Need::Word));
    assert_eq!(held, serde_json::from_str::<Proposal>(UNCLOCKED).unwrap());

    for input in [
        waiting_input(),
        with(waiting_input(), "needs", json!("hand")),
        with(waiting_input(), "needs", json!("word")),
    ] {
        let proposal = Proposal::from_tool(&input).unwrap();
        assert_eq!(proposal.under(None).unwrap(), proposal);
    }
}

#[test]
fn a_waiting_word_waits_for_an_answer_and_a_hand_on_a_hand() {
    let text = |input: Value| {
        let proposal = Proposal::from_tool(&input).unwrap();
        (
            render(&proposal, &rendering(None, 1)),
            render_reminder(&proposal, &rendering(None, 1), 0),
        )
    };
    let (sent, reminded) = text(with(waiting_input(), "needs", json!("word")));
    assert!(sent.contains("waits for your answer"), "{sent}");
    assert!(
        reminded.contains("still waiting for your answer"),
        "{reminded}"
    );
    let (sent, reminded) = text(waiting_input());
    assert!(sent.contains("waits on your hand"), "{sent}");
    assert!(reminded.contains("still waiting on a hand"), "{reminded}");
}

#[test]
fn only_a_clocked_ask_is_matched_across_the_line() {
    let clocked = Proposal::from_tool(&tool_input()).unwrap();
    let forced = clocked.under(None).unwrap();
    let mut asked_to_wait = forced.clone();
    asked_to_wait.asked_hours = None;

    // The line put in: the record that waited only for want of it.
    assert!(clocked.is_across_the_line_from(&forced, true));
    // The line taken out: the record that was clocked.
    assert!(clocked.is_across_the_line_from(&clocked, false));
    // What is asked to wait is never a clocked record, which silence could
    // pass.
    assert!(!asked_to_wait.is_across_the_line_from(&clocked, true));
    assert!(!asked_to_wait.is_across_the_line_from(&clocked, false));
    // Under one setting, that is not across it.
    assert!(!clocked.is_across_the_line_from(&clocked, true));

    let mut changed = clocked.clone();
    changed.takes_minutes = Some(5);
    assert!(!changed.is_across_the_line_from(&forced, true));
}

#[test]
fn a_day_named_from_when_it_is_read_is_told() {
    for text in [
        "Merge today.",
        "Restart TONIGHT",
        "tomorrow's deploy",
        "Yesterday\u{2019}s run failed",
        "Sign in this morning",
        "Approve This\tAfternoon",
        "Read it this  evening's end",
        "Do it (today).",
        "Merge 1a\nbefore tomorrow",
    ] {
        assert!(names_a_relative_day(text), "{text:?}");
    }
    for text in [
        "Merge on 2026-11-20.",
        "The todays list",
        "A tonightly job",
        "Morning checks pass",
        "this mornings",
        "Keep this\nmorning report",
        "The today_count field",
        "",
    ] {
        assert!(!names_a_relative_day(text), "{text:?}");
    }
}

#[test]
fn the_input_takes_a_day_word_wherever_the_send_has_not_yet_judged_it() {
    // A recorded ask is found and sent again before a new one is judged, so
    // the input itself does not refuse.
    let input = with(tool_input(), "proposal", json!("Merge it today."));
    assert!(Proposal::from_tool(&input).is_ok());
}

#[test]
fn a_record_without_the_item_fields_keeps_its_bytes() {
    let ordinary = r#"{"slug":"mayor-channel","position":"Part 1a is built; Part 1b waits on its merge.","proposal":"Merge part 1a now.\nIt changes no public contract.","options":[{"label":"Merge now","tradeoff":"Unblocks 1b; the review stands."},{"label":"Wait a day","tradeoff":"Costs a day; nothing else."}],"reason":"The review found nothing open.","window":{"Hours":72},"deadline_reason":null,"waits":false}"#;
    let waiting = r#"{"slug":"mayor-channel","position":"The deploy of metal-1 waits.","proposal":"Restart metal-1 after the deploy.","options":[],"reason":null,"window":"None","deadline_reason":null,"waits":true}"#;

    for (input, recorded) in [(tool_input(), ordinary), (waiting_input(), waiting)] {
        let proposal = Proposal::from_tool(&input).unwrap();
        assert_eq!(serde_json::to_string(&proposal).unwrap(), recorded);

        let read: Proposal = serde_json::from_str(recorded).unwrap();
        assert_eq!(serde_json::to_string(&read).unwrap(), recorded);
    }
}

#[test]
fn one_option_is_refused_naming_options() {
    let input = with(
        tool_input(),
        "options",
        json!([{"label": "Only", "tradeoff": "Nothing to weigh."}]),
    );
    assert_eq!(refused(Proposal::from_tool(&input)).field, "options");
}

#[test]
fn a_missing_reason_is_refused_naming_reason() {
    let invalid = refused(Proposal::from_tool(&without(tool_input(), "reason")));
    assert_eq!(invalid.field, "reason");
    let blank = refused(Proposal::from_tool(&with(
        tool_input(),
        "reason",
        json!("  "),
    )));
    assert_eq!(blank.field, "reason");
}

#[test]
fn deadline_hours_under_24_or_over_the_city_s_deadline_is_refused() {
    let short = with(tool_input(), "deadline_hours", json!(23));
    let invalid = refused(Proposal::from_tool(&short));
    assert_eq!(invalid.field, "deadline_hours");
    assert!(invalid.rule.contains("24"), "{}", invalid.rule);
    let long = with(tool_input(), "deadline_hours", json!(73));
    let invalid = refused(
        Proposal::from_tool(&long)
            .unwrap()
            .under(Some(&line("72h"))),
    );
    assert_eq!(invalid.field, "deadline_hours");
    assert!(invalid.rule.contains("72h"), "{}", invalid.rule);
    let fractional = with(tool_input(), "deadline_hours", json!(48.5));
    assert_eq!(
        refused(Proposal::from_tool(&fractional)).field,
        "deadline_hours"
    );
}

#[test]
fn a_shortened_deadline_without_its_reason_is_refused() {
    let input = with(tool_input(), "deadline_hours", json!(48));
    let proposal = Proposal::from_tool(&input).unwrap();
    assert_eq!(
        refused(proposal.under(Some(&line("72h")))).field,
        "deadline_reason"
    );
    // Without the line there is no deadline to shorten, and nothing is refused.
    let waits = proposal.under(None).unwrap();
    assert!(waits.waits);
    assert_eq!(waits.window, Window::None);
}

#[test]
fn the_default_window_is_the_city_s_deadline() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    for (text, window) in [
        ("72h", Window::Hours(72)),
        ("7d", Window::Hours(168)),
        ("1500m", Window::Hours(25)),
        ("1530m", Window::Minutes(1530)),
    ] {
        assert_eq!(proposal.under(Some(&line(text))).unwrap().window, window);
    }
    // Under today's line the proposal is what it was, so it names the same
    // bead.
    assert_eq!(proposal.under(Some(&line("72h"))).unwrap(), proposal);
}

#[test]
fn an_unknown_field_is_refused_naming_it() {
    let input = with(tool_input(), "how_to_answer", json!("ring me"));
    assert_eq!(refused(Proposal::from_tool(&input)).field, "how_to_answer");
}

#[test]
fn a_slug_that_is_not_one_branch_component_is_refused() {
    for slug in [
        "a/b",
        "-lead",
        "",
        "has space",
        "a..b",
        ".hidden",
        "x.lock",
        "x.",
    ] {
        let input = with(tool_input(), "slug", json!(slug));
        assert_eq!(
            refused(Proposal::from_tool(&input)).field,
            "slug",
            "{slug:?}"
        );
    }
    for slug in ["mayor-channel", "v1.2_x", "A9"] {
        let input = with(tool_input(), "slug", json!(slug));
        assert!(Proposal::from_tool(&input).is_ok(), "{slug:?}");
    }
}

#[test]
fn an_option_without_a_label_or_trade_off_is_refused() {
    let input = with(
        tool_input(),
        "options",
        json!([{"label": "A", "tradeoff": "x"}, {"label": "B", "tradeoff": ""}]),
    );
    let invalid = refused(Proposal::from_tool(&input));
    assert_eq!(invalid.field, "options[1].tradeoff");
}

#[test]
fn wrongly_typed_fields_are_refused() {
    for (key, value) in [
        ("slug", json!(3)),
        ("proposal", json!(["x"])),
        ("waits", json!("yes")),
        ("options", json!("two")),
    ] {
        let input = with(tool_input(), key, value);
        assert_eq!(refused(Proposal::from_tool(&input)).field, key);
    }
    assert_eq!(
        refused(Proposal::from_tool(&json!("not an object"))).field,
        "arguments"
    );
}

#[test]
fn a_missing_required_field_is_refused() {
    for key in ["slug", "position", "proposal"] {
        let invalid = refused(Proposal::from_tool(&without(tool_input(), key)));
        assert_eq!(invalid.field, key);
    }
}

#[test]
fn a_proposal_that_waits_needs_no_options_or_reason() {
    let proposal = Proposal::from_tool(&waiting_input()).unwrap();
    assert!(proposal.waits);
    assert_eq!(proposal.window, Window::None);
    assert!(proposal.options.is_empty());
    assert_eq!(proposal.reason, None);
}

#[test]
fn a_proposal_that_waits_refuses_a_deadline() {
    let hours = with(waiting_input(), "deadline_hours", json!(72));
    assert_eq!(refused(Proposal::from_tool(&hours)).field, "deadline_hours");
    let reason = with(waiting_input(), "deadline_reason", json!("soon"));
    assert_eq!(
        refused(Proposal::from_tool(&reason)).field,
        "deadline_reason"
    );
}

#[test]
fn the_title_is_the_slug_and_the_proposals_first_line() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    assert_eq!(
        proposal.title(),
        "Proposal: mayor-channel: Merge part 1a now."
    );
}

// The proposal from the command.

#[test]
fn the_command_takes_minutes_with_a_reason() {
    let mut args = command();
    args.deadline_minutes = Some(60);
    args.deadline_reason = Some("the drill".into());
    let proposal = Proposal::from_command(&args).unwrap();
    assert_eq!(proposal.window, Window::Minutes(60));
    assert_eq!(proposal.deadline_reason.as_deref(), Some("the drill"));
}

#[test]
fn the_command_refuses_minutes_without_a_reason_or_with_hours_or_waits() {
    let mut bare = command();
    bare.deadline_minutes = Some(60);
    assert_eq!(
        refused(Proposal::from_command(&bare)).field,
        "deadline_reason"
    );

    let mut both = command();
    both.deadline_minutes = Some(60);
    both.deadline_hours = Some(48);
    both.deadline_reason = Some("the drill".into());
    assert_eq!(
        refused(Proposal::from_command(&both)).field,
        "deadline_minutes"
    );

    let mut waits = command();
    waits.deadline_minutes = Some(60);
    waits.deadline_reason = Some("the drill".into());
    waits.waits = true;
    assert_eq!(
        refused(Proposal::from_command(&waits)).field,
        "deadline_minutes"
    );

    let mut zero = command();
    zero.deadline_minutes = Some(0);
    zero.deadline_reason = Some("the drill".into());
    assert_eq!(
        refused(Proposal::from_command(&zero)).field,
        "deadline_minutes"
    );
}

#[test]
fn the_command_keeps_the_tools_bounds_for_hours() {
    let mut args = command();
    args.deadline_hours = Some(12);
    args.deadline_reason = Some("soon".into());
    assert_eq!(
        refused(Proposal::from_command(&args)).field,
        "deadline_hours"
    );

    let mut single = command();
    single.options.truncate(1);
    assert_eq!(refused(Proposal::from_command(&single)).field, "options");

    let mut reasonless = command();
    reasonless.reason = None;
    assert_eq!(refused(Proposal::from_command(&reasonless)).field, "reason");

    assert_eq!(
        Proposal::from_command(&command()).unwrap().window,
        Window::Hours(72)
    );
}

// The schema.

#[test]
fn the_schema_is_the_tools_input() {
    let schema = input_schema();
    assert_eq!(schema["type"], "object");
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(schema["required"], json!(["slug", "position", "proposal"]));

    let properties = schema["properties"].as_object().unwrap();
    let mut names: Vec<&str> = properties.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "cause",
            "deadline_hours",
            "deadline_reason",
            "lapses_at",
            "needs",
            "options",
            "position",
            "proposal",
            "reason",
            "send_back",
            "slug",
            "takes_minutes",
            "waits"
        ]
    );
    assert_eq!(properties["needs"]["enum"], json!(["word", "hand"]));
    assert_eq!(properties["takes_minutes"]["minimum"], 1);
    let cause = Regex::new(properties["cause"]["pattern"].as_str().unwrap()).unwrap();
    assert!(cause.is_match("sign-in-2"));
    assert!(!cause.is_match("sign--in"));

    let hours = &properties["deadline_hours"];
    assert_eq!(hours["minimum"], 24);
    assert!(
        hours.get("maximum").is_none(),
        "the city's line is the most"
    );
    assert!(
        hours.get("default").is_none(),
        "the city's line is the default"
    );

    let described = |name: &str| {
        properties[name]["description"]
            .as_str()
            .unwrap()
            .to_lowercase()
    };
    assert!(described("options").contains("first option is the proposal"));
    assert!(described("options").contains("default"));
    assert!(described("deadline_reason").contains("required when the deadline is shortened"));
    assert!(described("waits").contains("outside the city"));
    assert!(described("waits").contains("restarting the host the city runs on"));
    assert!(described("waits").contains("never passes by silence"));
}

#[test]
fn what_the_schema_accepts_the_parser_accepts() {
    let schema = input_schema();
    let properties = schema["properties"].as_object().unwrap();
    for key in tool_input().as_object().unwrap().keys() {
        assert!(properties.contains_key(key), "{key}");
    }
}

// The rendering.

#[test]
fn the_first_line_is_the_preview_with_the_deadline_and_the_count() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    let text = render(&proposal, &rendering(Some(deadline()), 3));
    assert_eq!(
        text.lines().next().unwrap(),
        "[mayor-channel] Merge part 1a now. (a word by 2026-11-10 18:00 UTC | 3 open)"
    );
}

#[test]
fn a_long_proposal_is_shortened_to_the_preview_limit_keeping_the_tail() {
    let long = with(tool_input(), "proposal", json!("x".repeat(500)));
    let proposal = Proposal::from_tool(&long).unwrap();
    let text = render(&proposal, &rendering(Some(deadline()), 12));
    let first = text.lines().next().unwrap();
    assert!(first.chars().count() < 141, "{}", first.chars().count());
    assert!(first.contains('…'));
    assert!(
        first.ends_with("(a word by 2026-11-10 18:00 UTC | 12 open)"),
        "{first}"
    );
    assert!(first.starts_with("[mayor-channel] x"));

    // Characters, not bytes.
    let wide = with(tool_input(), "proposal", json!("é".repeat(500)));
    let proposal = Proposal::from_tool(&wide).unwrap();
    let first = render(&proposal, &rendering(Some(deadline()), 1));
    let first = first.lines().next().unwrap().to_string();
    assert!(first.chars().count() <= 140);
    assert!(first.ends_with("| 1 open)"));
}

#[test]
fn a_slug_too_long_for_the_preview_is_still_cut_to_the_limit() {
    let slug = "s".repeat(200);
    let proposal = Proposal::from_tool(&with(tool_input(), "slug", json!(slug))).unwrap();
    let text = render(&proposal, &rendering(Some(deadline()), 1));
    assert_eq!(text.lines().next().unwrap().chars().count(), 140);
}

#[test]
fn what_a_hand_needs_and_what_silence_does_stand_ahead_of_the_body() {
    let mut input = with(waiting_input(), "needs", json!("hand"));
    input["takes_minutes"] = json!(5);
    input["lapses_at"] = json!("2026-11-20T12:00:00Z");
    let proposal = Proposal::from_tool(&input).unwrap();

    let text = render(&proposal, &rendering(None, 1));

    // Under the preview and ahead of the body.
    let (_, below) = text.split_once('\n').unwrap();
    let (first_screen, _) = below.split_once("Proposal:\n").expect("the body");
    let first_screen = first_screen.to_lowercase();
    for said in [
        "your hand",
        "5 minutes",
        "never passes",
        "2026-11-20 12:00 utc",
    ] {
        assert!(
            first_screen.contains(said),
            "{said} ahead of the body in\n{text}"
        );
    }
}

#[test]
fn every_heading_is_present_and_the_first_option_is_marked_proposed() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    let text = render(&proposal, &rendering(Some(deadline()), 1));
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "Proposal:",
        "Position:",
        "Options:",
        "Why this default:",
        "Deadline:",
        "How to answer:",
    ] {
        assert!(lines.contains(&heading), "{heading} in\n{text}");
    }
    assert!(text.contains("Merge now (proposed)"), "{text}");
    assert!(!text.contains("Wait a day (proposed)"));
    assert!(text.contains("It changes no public contract."));
    assert!(text.contains("The review found nothing open."));
}

#[test]
fn the_deadline_section_says_when_and_that_silence_is_consent() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    let text = render(&proposal, &rendering(Some(deadline()), 1));
    assert!(text.contains("2026-11-10 18:00 UTC"));
    assert!(text.to_lowercase().contains("silence by then is consent"));
    assert!(!text.contains("Shortened"));

    let shortened = with(
        with(tool_input(), "deadline_hours", json!(30)),
        "deadline_reason",
        json!("1b waits on it"),
    );
    let proposal = Proposal::from_tool(&shortened).unwrap();
    let text = render(&proposal, &rendering(Some(deadline()), 1));
    assert!(text.contains("1b waits on it"));
}

#[test]
fn a_clocked_proposal_without_the_line_says_its_silence_is_only_suspended() {
    let proposal = Proposal::from_tool(&tool_input())
        .unwrap()
        .under(None)
        .unwrap();
    let text = render(&proposal, &rendering(Some(deadline()), 1));
    assert!(!text.contains("never passes"), "{text}");
    assert!(!text.contains("consent"), "{text}");
    assert!(
        text.contains("while this city sets no proposal_deadline"),
        "{text}"
    );
    assert!(text.contains("2026-11-10 18:00 UTC"), "{text}");
    // The watchdog passes on a run, and not over an answer that waits.
    assert!(!text.contains("at once"), "{text}");
    assert!(
        text.contains("unless an answer waits for the Mayor"),
        "{text}"
    );
    // Recorded with no line, it has no deadline to come back.
    let text = render(&proposal, &rendering(None, 1));
    assert!(text.contains("never passes by silence"), "{text}");
}

#[test]
fn a_waiting_proposal_says_it_waits_and_has_no_deadline() {
    let proposal = Proposal::from_tool(&waiting_input()).unwrap();
    let text = render(&proposal, &rendering(None, 2));
    assert_eq!(
        text.lines().next().unwrap(),
        "[mayor-channel] Restart metal-1 after the deploy. (waits on your hand | 2 open)"
    );
    assert!(text.contains("never passes by silence"));
    assert!(!text.contains("consent"));
    assert!(!text.contains(" UTC"), "{text}");
    let lines: Vec<&str> = text.lines().collect();
    assert!(!lines.contains(&"Options:"));
    assert!(!lines.contains(&"Why this default:"));
    assert!(lines.contains(&"Deadline:"));
    assert!(lines.contains(&"How to answer:"));
}

#[test]
fn a_word_is_answered_in_a_few_words_to_the_liaison_or_else_the_mayor() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    for (liaison, to, not) in [(true, "liaison", "Mayor"), (false, "Mayor", "liaison")] {
        let text = render(
            &proposal,
            &Rendering {
                liaison,
                ..rendering(Some(deadline()), 1)
            },
        );
        let answer = answer(&text);
        assert!(answer.contains(to), "{text}");
        assert!(!answer.contains(not), "{text}");
        assert!(
            answer.contains("Yes, an option number, no, or later"),
            "{text}"
        );
        assert_no_command(&text);
    }
}

#[test]
fn a_hand_is_told_what_to_send_back_only_where_the_item_says() {
    let paste = "The code on your phone: the city cannot read it.";
    let proposal = Proposal::from_tool(&with(waiting_input(), "send_back", json!(paste))).unwrap();
    let text = render(&proposal, &rendering(None, 1));
    assert!(answer(&text).contains(paste), "{text}");
    assert!(answer(&text).contains("liaison"), "{text}");
    assert!(!text.contains("option number"), "{text}");
    assert_no_command(&text);

    let proposal = Proposal::from_tool(&waiting_input()).unwrap();
    let text = render(&proposal, &rendering(None, 1));
    assert!(answer(&text).contains("Nothing to send back"), "{text}");
    assert_no_command(&text);
}

#[test]
fn the_preview_names_the_need_where_it_waits() {
    let word = with(waiting_input(), "needs", json!("word"));
    let text = render(&Proposal::from_tool(&word).unwrap(), &rendering(None, 1));
    let first = text.lines().next().unwrap();
    assert!(first.contains("a word"), "{first}");
    assert!(first.contains("waits for your answer"), "{first}");
}

#[test]
fn a_due_date_that_was_moved_is_the_lapse_that_is_shown() {
    let input = with(tool_input(), "lapses_at", json!("2026-11-20T12:00:00Z"));
    let proposal = Proposal::from_tool(&input).unwrap();
    let text = render(
        &proposal,
        &Rendering {
            due: Some(Utc::parse("2026-11-25T08:00:00Z").unwrap()),
            ..rendering(Some(deadline()), 1)
        },
    );
    assert!(text.contains("2026-11-25 08:00 UTC"), "{text}");
    assert!(!text.contains("2026-11-20 12:00 UTC"), "{text}");
}

#[test]
fn a_reminder_says_the_time_left_in_minutes_under_two_hours() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    let text = render_reminder(&proposal, &rendering(Some(deadline()), 2), 1200);
    assert_eq!(
        text.lines().next().unwrap(),
        "[mayor-channel] 20 minutes left: Merge part 1a now. (a word by 2026-11-10 18:00 UTC | 2 open)"
    );
    let text = render_reminder(&proposal, &rendering(Some(deadline()), 2), 7199);
    assert!(text.lines().next().unwrap().contains("120 minutes left"));
    let text = render_reminder(&proposal, &rendering(Some(deadline()), 2), 60);
    assert!(text.lines().next().unwrap().contains("1 minute left"));
}

#[test]
fn a_reminder_says_the_time_left_in_hours_from_two_hours() {
    let proposal = Proposal::from_tool(&tool_input()).unwrap();
    let text = render_reminder(&proposal, &rendering(Some(deadline()), 1), 47 * 3600);
    assert!(
        text.lines().next().unwrap().contains("47 hours left"),
        "{text}"
    );
    let text = render_reminder(&proposal, &rendering(Some(deadline()), 1), 2 * 3600);
    assert!(text.lines().next().unwrap().contains("2 hours left"));
    // The body is the same message.
    let body = render(&proposal, &rendering(Some(deadline()), 1));
    assert_eq!(
        text.lines().skip(1).collect::<Vec<_>>(),
        body.lines().skip(1).collect::<Vec<_>>()
    );
}

#[test]
fn a_reminder_of_a_waiting_proposal_says_it_still_waits() {
    let proposal = Proposal::from_tool(&waiting_input()).unwrap();
    let text = render_reminder(&proposal, &rendering(None, 1), 0);
    assert_eq!(
        text.lines().next().unwrap(),
        "[mayor-channel] still waiting on a hand: Restart metal-1 after the deploy."
    );
}

#[test]
fn no_rendering_carries_a_bead_id() {
    let bead_id = Regex::new(r"\b(?:wf|wc|wm|wi)-[a-z0-9]+\b").unwrap();
    for input in [tool_input(), waiting_input()] {
        let proposal = Proposal::from_tool(&input).unwrap();
        let texts = [
            render(&proposal, &rendering(Some(deadline()), 1)),
            render_reminder(&proposal, &rendering(Some(deadline()), 1), 3600),
        ];
        for text in texts {
            assert!(!bead_id.is_match(&text), "{text}");
        }
    }
}

// The clock.

fn env(pairs: &[(&str, &str)]) -> HashMap<OsString, OsString> {
    pairs
        .iter()
        .map(|(key, value)| (OsString::from(key), OsString::from(value)))
        .collect()
}

#[test]
fn a_time_round_trips() {
    let time = Utc::parse("2026-11-07T18:00:00Z").unwrap();
    assert_eq!(time.0, 1_794_074_400);
    assert_eq!(time.to_string(), "2026-11-07T18:00:00Z");
    assert_eq!(Utc::parse("1970-01-01T00:00:00Z").unwrap(), Utc(0));
    assert_eq!(Utc(0).to_string(), "1970-01-01T00:00:00Z");
}

#[test]
fn fractional_seconds_are_truncated() {
    let time = Utc::parse("2026-11-07T17:57:41.802Z").unwrap();
    assert_eq!(time.to_string(), "2026-11-07T17:57:41Z");
    assert_eq!(
        Utc::parse("2026-11-07T17:57:41.9Z").unwrap(),
        Utc::parse("2026-11-07T17:57:41Z").unwrap()
    );
}

#[test]
fn seconds_are_added_across_a_month_and_a_leap_day() {
    let time = Utc::parse("2028-02-28T23:30:00Z").unwrap().plus(3600);
    assert_eq!(time.to_string(), "2028-02-29T00:30:00Z");
    assert_eq!(time.plus(24 * 3600).to_string(), "2028-03-01T00:30:00Z");
    let end = Utc::parse("2026-11-30T23:59:59Z").unwrap().plus(1);
    assert_eq!(end.to_string(), "2026-12-01T00:00:00Z");
    let year = Utc::parse("2026-12-31T23:59:59Z").unwrap().plus(1);
    assert_eq!(year.to_string(), "2027-01-01T00:00:00Z");
}

#[test]
fn the_difference_of_two_times_is_signed_seconds() {
    let early = Utc::parse("2026-11-07T18:00:00Z").unwrap();
    let late = early.plus(90);
    assert_eq!(late.since(early), 90);
    assert_eq!(early.since(late), -90);
}

#[test]
fn the_calendar_round_trips_and_only_moves_forward_from_1970_to_2100() {
    // Every 12 hours and 7 minutes: parse(display(t)) == t, and the written
    // time never goes backward (its digits sort as the times do).
    let mut previous = String::new();
    let mut time = Utc(0);
    let end = Utc::parse("2100-01-01T00:00:00Z").unwrap();
    while time < end {
        let text = time.to_string();
        assert_eq!(Utc::parse(&text).unwrap(), time, "{text}");
        assert!(text > previous, "{text} after {previous}");
        previous = text;
        time = time.plus(12 * 3600 + 7 * 60);
    }
    assert_eq!(
        Utc::parse("2000-02-29T12:00:00Z").unwrap().to_string(),
        "2000-02-29T12:00:00Z"
    );
}

#[test]
fn impossible_and_malformed_times_are_refused() {
    for text in [
        "",
        "2026-11-07",
        "2026-11-07T18:00:00",
        "2026-11-07 18:00:00Z",
        "2026-13-07T18:00:00Z",
        "2026-00-07T18:00:00Z",
        "2026-11-31T18:00:00Z",
        "2027-02-29T18:00:00Z",
        "1900-02-29T00:00:00Z",
        "2026-11-07T24:00:00Z",
        "2026-11-07T18:60:00Z",
        "2026-11-07T18:00:60Z",
        "2026-11-07T18:00:00.Z",
        "2026-11-07T18:00:00+00:00",
        "2026-11-07T18:00:00Zjunk",
        "1969-12-31T23:59:59Z",
        "26-11-07T18:00:00Z",
    ] {
        assert!(Utc::parse(text).is_err(), "{text:?}");
    }
}

#[test]
fn now_honours_weforge_now() {
    let fixed = env(&[("WEFORGE_NOW", "2026-11-07T18:00:00Z")]);
    assert_eq!(
        Utc::now(&fixed).unwrap().to_string(),
        "2026-11-07T18:00:00Z"
    );
    assert_eq!(
        weforge_method::clock::now(&fixed).unwrap().to_string(),
        "2026-11-07T18:00:00Z"
    );
}

#[test]
fn an_unparsable_weforge_now_is_an_error_never_the_real_clock() {
    let bad = env(&[("WEFORGE_NOW", "yesterday")]);
    let error = Utc::now(&bad).unwrap_err();
    assert!(error.to_string().contains("WEFORGE_NOW"), "{error}");
}

#[test]
fn now_without_weforge_now_is_the_system_clock() {
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let now = Utc::now(&env(&[])).unwrap();
    assert!(now.0 >= before && now.0 <= before + 5, "{now}");
}

/// A `proposal_deadline` as the settings file reads it.
fn line(text: &str) -> weforge_method::settings::Span {
    let city = tempfile::TempDir::new().unwrap();
    std::fs::write(
        city.path().join("weforge.toml"),
        format!("[autonomy]\nproposal_deadline = \"{text}\"\n"),
    )
    .unwrap();
    weforge_method::settings::load(city.path())
        .unwrap()
        .autonomy
        .proposal_deadline
        .unwrap()
}

#[test]
fn an_alert_with_no_proposal_is_refused_when_it_names_a_relative_day() {
    let invalid = Alert::from_tool(&json!({"line": "Sign in before tonight."})).unwrap_err();
    assert_eq!(invalid.field, "line");
    assert!(invalid.rule.contains("UTC date"), "{invalid}");
    // With a bead the text carries the proposal, whose ask was judged when it
    // was made.
    let line = json!({"line": "Made today.", "bead": "wf-1"});
    assert!(Alert::from_tool(&line).is_ok());
}
