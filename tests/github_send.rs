//! The sender, run as the socket runs it: one request on its standard input,
//! and after a push's line git's own protocol. `gh` is the test double and the project's check a script
//! that writes down what it was asked. No test reaches GitHub.
// The calls a test expects are written as lists, borrowed where one is asked for.
#![allow(clippy::useless_vec)]
mod support;

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use support::{Harness, SenderPlace, at_remote, stand_in, stand_in_script};
use weforge_method::github_send::{place_named, row};

/// A stand-in for the sender's token: it authenticates nowhere.
const TOKEN: &str = "ghs_not-a-real-token";
const NOW: &str = "2026-11-12T00:00:00Z";
const ID: u64 = 4242;
const REPOSITORY: &str = "octo-owner/scratch";
const PULLS: &str = "repos/octo-owner/scratch/pulls";
const HEAD: &str = "ba7adc9dad92e2bbcd3363d50afffc0aaff7ea9a";

struct Sender {
    h: Harness,
    home: PathBuf,
    token_file: PathBuf,
    /// What the check was asked, one file a part of each asking.
    asked: PathBuf,
    fixtures: PathBuf,
    answers: BTreeMap<String, Vec<Value>>,
    env: HashMap<String, String>,
}

/// What one run gave back.
struct Sent {
    status: i32,
    reply: Value,
    /// The answer's own text, and the journal's.
    answer: String,
    journal: String,
}

impl Sender {
    /// A sender with a current token and a check for repository [`ID`] that
    /// passes everything.
    fn new() -> Sender {
        let h = Harness::new();
        h.link("gh");
        let root = h.root.path().canonicalize().unwrap();
        let SenderPlace {
            home,
            dir,
            fixtures,
            env,
        } = SenderPlace::new(&h, &root, TOKEN);
        let asked = root.join("asked");
        fs::create_dir(&asked).unwrap();
        let sender = Sender {
            h,
            home,
            token_file: dir.join("token"),
            asked,
            fixtures,
            answers: BTreeMap::new(),
            env,
        };
        sender.check(ID, "exit 0");
        sender
    }

    fn check_file(&self, id: u64) -> PathBuf {
        self.home.join(format!("checks/{id}/check"))
    }

    /// Put in place for repository `id` a check that writes down what it was
    /// asked and then does `then`.
    fn check(&self, id: u64, then: &str) {
        let file = self.check_file(id);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let asked = self.asked.display();
        stand_in(
            &file,
            &format!(
                "n=$(ls '{asked}' | grep -c args)\n\
                 echo \"$*\" > '{asked}'/$n.args\n\
                 env | cut -d= -f1 > '{asked}'/$n.env\n\
                 echo \"$WEFORGE_REPOSITORY $WEFORGE_REPOSITORY_ID\" > '{asked}'/$n.repository\n\
                 case \"$*\" in *unread*) : ;; *) cat > '{asked}'/$n.input ;; esac\n\
                 {then}\n"
            ),
        );
    }

    /// What the check was asked, in turn: its arguments and its input.
    fn askings(&self) -> Vec<(String, Vec<u8>)> {
        (0..)
            .map_while(|n| {
                let args = fs::read_to_string(self.asked.join(format!("{n}.args"))).ok()?;
                let input = fs::read(self.asked.join(format!("{n}.input"))).unwrap_or_default();
                Some((args.trim_end().to_string(), input))
            })
            .collect()
    }

    fn answer(&mut self, args: &[&str], stdout: &str, stderr: &str, code: i64) {
        self.answers
            .entry(serde_json::to_string(&("gh", args)).unwrap())
            .or_default()
            .push(json!({"stdout": stdout, "stderr": stderr, "code": code}));
    }

    /// GitHub's answer to the question of `repository`'s number.
    fn number_of(&mut self, repository: &str, id: u64) {
        let path = format!("repos/{repository}");
        self.answer(
            &["api", "-X", "GET", &path],
            &json!({"id": id}).to_string(),
            "",
            0,
        );
    }

    /// The number, asked before the check and again before the send.
    fn numbered(&mut self) {
        self.number_of(REPOSITORY, ID);
        self.number_of(REPOSITORY, ID);
    }

    /// The sender's program, about to run with its answers in place.
    fn program(&self) -> Command {
        fs::write(
            &self.fixtures,
            serde_json::to_string(&self.answers).unwrap(),
        )
        .unwrap();
        let mut program = Command::new(env!("CARGO_BIN_EXE_weforge-github-send"));
        program.env_clear().envs(&self.env).stderr(Stdio::piped());
        program
    }

    fn send_bytes(&mut self, input: &[u8]) -> Sent {
        let mut child = self
            .program()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the sender ran");
        // It may answer before it has read everything.
        let _ = child.stdin.take().expect("piped").write_all(input);
        let output = child.wait_with_output().unwrap();
        let answer = String::from_utf8(output.stdout).unwrap();
        Sent {
            status: output.status.code().unwrap_or(-1),
            reply: serde_json::from_str(answer.trim_end()).unwrap_or(Value::Null),
            answer,
            journal: String::from_utf8(output.stderr).unwrap(),
        }
    }

    fn send(&mut self, request: &Value) -> Sent {
        self.send_bytes(format!("{request}\n").as_bytes())
    }

    /// The `gh` calls made, each its arguments.
    fn calls(&self) -> Vec<Vec<String>> {
        self.h
            .calls()
            .iter()
            .map(|call| serde_json::from_value(call["argv"].clone()).unwrap())
            .collect()
    }

    /// The calls made that are not a `GET`.
    fn writes(&self) -> Vec<Vec<String>> {
        self.calls()
            .into_iter()
            .filter(|args| args.get(2).map(String::as_str) != Some("GET"))
            .collect()
    }
}

fn call(method: &str, path: &str, fields: &[(&str, &str)]) -> Value {
    let fields: Vec<Value> = fields.iter().map(|(n, v)| json!([n, v])).collect();
    json!({"call": {"repository": REPOSITORY, "method": method, "path": path, "fields": fields}})
}

/// The arguments of `gh` for a call with `fields`, every one a string.
fn api_args(method: &str, path: &str, fields: &[(&str, &str)]) -> Vec<String> {
    let mut args: Vec<String> = ["api", "-X", method, path].map(String::from).to_vec();
    for (name, value) in fields {
        args.push("-f".into());
        args.push(format!("{name}={value}"));
    }
    args
}

const OPEN: [(&str, &str); 4] = [
    ("title", "A change"),
    ("head", "topic"),
    ("base", "main"),
    (
        "body",
        "Its words,\non two lines: @not-a-file, \"quoted\" and {owner}.",
    ),
];

fn open() -> Value {
    call("POST", PULLS, &OPEN)
}

/// A method, a path and its fields.
type Row<'a> = (&'a str, String, Vec<(&'a str, &'a str)>);

/// Each row of the table, as a call of it.
fn rows() -> Vec<Row<'static>> {
    vec![
        ("POST", PULLS.to_string(), OPEN.to_vec()),
        (
            "POST",
            format!("repos/{REPOSITORY}/issues/7/comments"),
            vec![("body", "Review text")],
        ),
        (
            "PATCH",
            format!("{PULLS}/7"),
            vec![("title", "A change"), ("body", "Words.")],
        ),
        ("PATCH", format!("{PULLS}/7"), vec![("state", "closed")]),
        (
            "POST",
            format!("repos/{REPOSITORY}/issues"),
            vec![("title", "A request"), ("body", "What must change.")],
        ),
        (
            "PATCH",
            format!("repos/{REPOSITORY}/issues/7"),
            vec![("state", "closed"), ("state_reason", "completed")],
        ),
        (
            "PATCH",
            format!("repos/{REPOSITORY}/issues/7"),
            vec![("state", "closed"), ("state_reason", "not_planned")],
        ),
        (
            "PUT",
            format!("{PULLS}/7/merge"),
            vec![("merge_method", "rebase"), ("sha", HEAD)],
        ),
    ]
}

impl Sender {
    /// Answer the call of `args` with `stdout`.
    fn accepts(&mut self, args: &[String], stdout: &str) {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.answer(&args, stdout, "", 0);
    }
}

#[test]
fn a_call_is_checked_field_by_field_and_then_made() {
    let mut s = Sender::new();
    s.numbered();
    s.accepts(&api_args("POST", PULLS, &OPEN), "{\"number\": 7}");
    let sent = s.send(&open());
    assert_eq!(sent.status, 0, "{}", sent.journal);
    assert_eq!(
        sent.reply,
        json!({"status": 0, "stdout": "{\"number\": 7}", "stderr": ""}),
        "{}",
        sent.journal
    );
    assert!(sent.answer.ends_with('\n') && sent.answer.lines().count() == 1);
    // The check read every value, each as the bytes `gh` then got.
    let asked = s.askings();
    let expected: Vec<(String, Vec<u8>)> = OPEN
        .iter()
        .map(|(name, value)| (format!("text {name}"), value.as_bytes().to_vec()))
        .collect();
    assert_eq!(asked, expected);
    let calls = s.calls();
    assert_eq!(
        calls,
        [
            api_args("GET", &format!("repos/{REPOSITORY}"), &[]),
            api_args("GET", &format!("repos/{REPOSITORY}"), &[]),
            api_args("POST", PULLS, &OPEN),
        ]
    );
    for logged in s.h.calls() {
        assert_eq!(logged["auth"]["token_matches"], true, "{logged}");
    }
    assert_eq!(
        sent.journal,
        format!("weforge-github-send: repository {ID}, call, passed\n")
    );
}

#[test]
fn every_row_asks_the_check_at_least_once() {
    for (method, path, fields) in rows() {
        let mut s = Sender::new();
        s.numbered();
        s.accepts(&api_args(method, &path, &fields), "{}");
        let sent = s.send(&call(method, &path, &fields));
        assert_eq!(sent.reply["status"], 0, "{method} {path}: {}", sent.answer);
        assert_eq!(s.askings().len(), fields.len(), "{method} {path}");
        assert_eq!(s.writes(), [api_args(method, &path, &fields)]);
    }
}

#[test]
fn a_refused_text_makes_no_call_and_its_answer_names_the_field_alone() {
    let mut s = Sender::new();
    s.numbered();
    s.check(ID, "case \"$*\" in \"text head\") exit 1 ;; esac");
    let sent = s.send(&open());
    assert_eq!(
        sent.reply,
        json!({"refused": "outbound-check", "message": "the project's check refused head"})
    );
    // It stopped there.
    let asked: Vec<String> = s.askings().into_iter().map(|(args, _)| args).collect();
    assert_eq!(asked, ["text title", "text head"]);
    assert!(s.writes().is_empty());
    assert_eq!(
        sent.journal,
        format!("weforge-github-send: repository {ID}, call, refused\n")
    );
}

#[test]
fn a_check_that_is_not_executable_exits_2_dies_by_a_signal_or_outlives_its_time_sends_nothing() {
    for then in ["exit 2", "exit 77", "kill -TERM $$", "sleep 30"] {
        let mut s = Sender::new();
        s.numbered();
        s.env
            .insert("WEFORGE_OUTBOUND_CHECK_TIMEOUT".into(), "1".into());
        s.check(ID, then);
        let sent = s.send(&open());
        let error = sent.reply["error"].as_str().unwrap_or_default();
        assert!(error.contains("check"), "{then}: {}", sent.answer);
        assert!(s.writes().is_empty(), "{then}");
        assert!(sent.journal.ends_with("call, error\n"), "{}", sent.journal);
    }
    // There and not executable, and one that cannot be started.
    for (text, mode) in [("#!/bin/sh\nexit 0\n", 0o644), ("not a program", 0o755)] {
        let mut s = Sender::new();
        s.numbered();
        let file = s.check_file(ID);
        fs::remove_file(&file).unwrap();
        fs::write(&file, text).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
        let sent = s.send(&open());
        assert!(sent.reply["error"].is_string(), "{}", sent.answer);
        assert!(s.writes().is_empty(), "{mode:o}");
    }
    // A time that cannot be read is no time.
    let mut s = Sender::new();
    s.numbered();
    s.env
        .insert("WEFORGE_OUTBOUND_CHECK_TIMEOUT".into(), "soon".into());
    let sent = s.send(&open());
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    assert!(s.writes().is_empty());
}

#[test]
fn what_the_check_prints_reaches_neither_the_answer_nor_the_journal() {
    for code in [0, 1, 2] {
        let mut s = Sender::new();
        s.numbered();
        s.accepts(&api_args("POST", PULLS, &OPEN), "{}");
        s.check(
            ID,
            &format!("echo matched-word; echo matched-word >&2; exit {code}"),
        );
        let sent = s.send(&open());
        let expected = match code {
            0 => sent.reply["status"] == 0,
            1 => sent.reply["refused"] == "outbound-check",
            _ => sent.reply["error"].is_string(),
        };
        assert!(expected, "{code}: {}", sent.answer);
        assert!(!sent.answer.contains("matched-word"), "{}", sent.answer);
        assert!(!sent.journal.contains("matched-word"), "{}", sent.journal);
        assert_eq!(sent.journal.lines().count(), 1, "{}", sent.journal);
    }
}

#[test]
fn a_call_outside_the_table_is_an_error_before_any_check() {
    let one = format!("{PULLS}/7");
    let merge = format!("{PULLS}/7/merge");
    let other = "repos/octo-owner/other/pulls";
    // Each a method, a path and its fields.
    #[allow(clippy::type_complexity)]
    let cases: Vec<(&str, &str, Vec<(&str, &str)>)> = vec![
        ("GET", PULLS, vec![]),
        (
            "POST",
            "repos/octo-owner/scratch/issues/007/comments",
            vec![("body", "x")],
        ),
        (
            "POST",
            "repos/octo-owner/other/issues/7/comments",
            vec![("body", "x")],
        ),
        (
            "POST",
            "repos/octo-owner/scratch/issues/7/comments",
            vec![("body", "x"), ("title", "y")],
        ),
        (
            "PUT",
            "repos/octo-owner/scratch/contents/x",
            vec![("content", "eA=="), ("message", "x")],
        ),
        (
            "POST",
            "repos/octo-owner/scratch/git/blobs",
            vec![("content", "x")],
        ),
        (
            "POST",
            "repos/octo-owner/scratch/issues",
            vec![("title", "x")],
        ),
        (
            "PATCH",
            &one,
            vec![("title", "x"), ("body", "y"), ("base", "main")],
        ),
        ("PATCH", &one, vec![("title", "x")]),
        ("PATCH", &one, vec![("state", "open")]),
        ("PATCH", &one, vec![]),
        (
            "PUT",
            &merge,
            vec![
                ("merge_method", "rebase"),
                ("sha", HEAD),
                ("commit_message", "x"),
            ],
        ),
        (
            "PUT",
            &merge,
            vec![("merge_method", "force"), ("sha", HEAD)],
        ),
        (
            "PUT",
            &merge,
            vec![("merge_method", "merge"), ("sha", "ba7a")],
        ),
        (
            "POST",
            PULLS,
            vec![
                ("title", "x"),
                ("title", "y"),
                ("head", "topic"),
                ("base", "main"),
            ],
        ),
        (
            "PATCH",
            "repos/octo-owner/scratch/pulls/007",
            vec![("state", "closed")],
        ),
        (
            "PATCH",
            "repos/octo-owner/scratch/pulls/0",
            vec![("state", "closed")],
        ),
        ("POST", other, OPEN.to_vec()),
        ("POST", "repos/octo-owner/scratch/pulls?x=1", OPEN.to_vec()),
        ("post", PULLS, OPEN.to_vec()),
        (
            "PATCH",
            "repos/octo-owner/scratch/issues/7",
            vec![("state", "closed")],
        ),
        (
            "PATCH",
            "repos/octo-owner/scratch/issues/7",
            vec![("state", "closed"), ("state_reason", "duplicate")],
        ),
        (
            "PATCH",
            "repos/octo-owner/scratch/issues/7",
            vec![("state", "open"), ("state_reason", "completed")],
        ),
        (
            "PATCH",
            "repos/octo-owner/scratch/issues/007",
            vec![("state", "closed"), ("state_reason", "completed")],
        ),
        (
            "PATCH",
            "repos/octo-owner/other/issues/7",
            vec![("state", "closed"), ("state_reason", "completed")],
        ),
        (
            "POST",
            "repos/octo-owner/other/issues",
            vec![("title", "x"), ("body", "y")],
        ),
        (
            "PATCH",
            "repos/octo-owner/scratch/issues/7",
            vec![("title", "x"), ("body", "y")],
        ),
    ];
    for (method, path, fields) in cases {
        let mut s = Sender::new();
        s.numbered();
        let sent = s.send(&call(method, path, &fields));
        assert!(
            sent.reply["error"].is_string(),
            "{method} {path} {fields:?}: {}",
            sent.answer
        );
        assert!(s.askings().is_empty(), "{method} {path} {fields:?}");
        assert!(s.writes().is_empty(), "{method} {path} {fields:?}");
    }
}

#[test]
fn head_and_base_are_plain_branch_names() {
    let fields = |head: &str, base: &str| {
        [("title", "x"), ("head", head), ("base", base), ("body", "")]
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .to_vec()
    };
    let ok = |head: &str, base: &str| row(REPOSITORY, "POST", PULLS, &fields(head, base));
    assert_eq!(ok("topic/part-1", "main"), Ok(()));
    for bad in [
        "other:topic",
        "",
        "a b",
        "a..b",
        "-",
        ".hidden",
        "topic/",
        "topic\nmore",
    ] {
        let dash = bad == "-";
        // A dash alone is a name git allows.
        assert_eq!(ok(bad, "main").is_ok(), dash, "{bad:?}");
        assert_eq!(ok("topic", bad).is_ok(), dash, "{bad:?}");
    }
    assert_eq!(ok("other:topic", "main"), Err("the field head".into()));
}

#[test]
fn the_check_is_found_by_the_number_github_gives_whatever_the_name() {
    let mut s = Sender::new();
    let renamed = "octo-owner/renamed";
    s.number_of(renamed, ID);
    s.number_of(renamed, ID);
    let path = format!("repos/{renamed}/pulls/7");
    let fields = [("state", "closed")];
    s.accepts(&api_args("PATCH", &path, &fields), "{}");
    let sent = s.send(&json!({"call": {"repository": renamed,
        "method": "PATCH", "path": path, "fields": [["state", "closed"]]}}));
    assert_eq!(sent.reply["status"], 0, "{}", sent.answer);
    assert_eq!(
        fs::read_to_string(s.asked.join("0.repository")).unwrap(),
        format!("{renamed} {ID}\n")
    );
}

#[test]
fn a_repository_whose_number_has_no_check_sends_nothing() {
    let mut s = Sender::new();
    // The name once given to the checked repository now names another.
    s.number_of(REPOSITORY, ID + 1);
    s.number_of(REPOSITORY, ID + 1);
    let sent = s.send(&open());
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    assert!(s.askings().is_empty());
    assert!(s.writes().is_empty());
    assert_eq!(
        sent.journal,
        format!("weforge-github-send: repository {}, call, error\n", ID + 1)
    );
}

#[test]
fn a_name_github_does_not_answer_with_a_number_is_an_error() {
    for (stdout, stderr, code) in [
        ("{}", "", 0),
        ("{\"id\": \"4242\"}", "", 0),
        ("[]", "", 0),
        ("not JSON", "", 0),
        (
            "{\"message\": \"Not Found\"}",
            "gh: Not Found (HTTP 404)\n",
            1,
        ),
        ("", "gh: cannot reach GitHub\n", 1),
    ] {
        let mut s = Sender::new();
        let path = format!("repos/{REPOSITORY}");
        s.answer(&["api", "-X", "GET", &path], stdout, stderr, code);
        let sent = s.send(&open());
        assert!(sent.reply["error"].is_string(), "{stdout}: {}", sent.answer);
        assert!(s.askings().is_empty(), "{stdout}");
        assert!(s.writes().is_empty(), "{stdout}");
    }
}

#[test]
fn a_name_that_answers_another_number_after_the_check_sends_nothing() {
    let mut s = Sender::new();
    s.number_of(REPOSITORY, ID);
    s.number_of(REPOSITORY, ID + 1);
    let sent = s.send(&open());
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    assert_eq!(s.askings().len(), OPEN.len());
    assert!(s.writes().is_empty());
}

#[test]
fn no_error_quotes_the_request() {
    let word = "a-made-up-word";
    let lines = [
        word.to_string(),
        format!("{{\"{word}\": 1}}"),
        json!({"push": {"repository": word}}).to_string(),
        json!({"push": {"repository": "o/n", word: word}}).to_string(),
        json!({"call": {"repository": "o/n", "method": word, "path": word,
            "fields": [[word, word]]}})
        .to_string(),
        json!({"call": {"repository": "o/n", "method": 1, "path": word, "fields": word}})
            .to_string(),
    ];
    for line in lines {
        let mut s = Sender::new();
        s.number_of("o/n", ID);
        let sent = s.send_bytes(format!("{line}\n").as_bytes());
        assert!(sent.reply["error"].is_string(), "{line}: {}", sent.answer);
        assert!(!sent.answer.contains(word), "{}", sent.answer);
        assert!(!sent.journal.contains(word), "{}", sent.journal);
    }
    // A field no row has is not named either.
    let mut s = Sender::new();
    s.numbered();
    let sent = s.send(&call("POST", PULLS, &[(word, word)]));
    assert!(!sent.answer.contains(word), "{}", sent.answer);
    assert!(!sent.journal.contains(word), "{}", sent.journal);
}

#[test]
fn a_check_that_leaves_its_input_unread_and_exits_0_passes() {
    // More than a pipe holds, so that writing it finds the check gone.
    let body = "x".repeat(100_000);
    let fields = [("title", "unread"), ("body", body.as_str())];
    let path = format!("{PULLS}/7");
    let mut s = Sender::new();
    s.numbered();
    s.accepts(&api_args("PATCH", &path, &fields), "{}");
    s.check(ID, "exit 0");
    // The stand-in leaves its input unread where its arguments say so.
    let file = support::stand_in_script(&s.check_file(ID));
    fs::write(&file, "exit 0\n").unwrap();
    let sent = s.send(&call("PATCH", &path, &fields));
    assert_eq!(sent.reply["status"], 0, "{}", sent.answer);
}

#[test]
fn the_check_gets_the_sender_s_environment_and_no_token() {
    let mut s = Sender::new();
    s.numbered();
    s.accepts(&api_args("POST", PULLS, &OPEN), "{}");
    s.env
        .insert("GH_TOKEN".into(), "a-token-of-the-unit-s".into());
    s.env.insert("SSH_AUTH_SOCK".into(), "/nowhere".into());
    let sent = s.send(&open());
    assert_eq!(sent.reply["status"], 0, "{}", sent.answer);
    let names = fs::read_to_string(s.asked.join("0.env")).unwrap();
    let names: Vec<&str> = names.lines().collect();
    for name in [
        "PATH",
        "HOME",
        "GIT_CONFIG_GLOBAL",
        "GH_CONFIG_DIR",
        "WEFORGE_REPOSITORY",
        "WEFORGE_REPOSITORY_ID",
    ] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }
    for name in [
        "GH_TOKEN",
        "SSH_AUTH_SOCK",
        "WEFORGE_GITHUB_SEND",
        "WEFORGE_GITHUB_SEND_HOME",
    ] {
        assert!(!names.contains(&name), "{name}: {names:?}");
    }
}

#[test]
fn a_missing_or_expired_token_is_an_error_naming_the_minter() {
    for text in [
        None,
        Some("".to_string()),
        Some(format!("{TOKEN}\n{NOW}\n")),
    ] {
        let mut s = Sender::new();
        s.numbered();
        fs::remove_file(&s.token_file).unwrap();
        if let Some(text) = &text {
            fs::write(&s.token_file, text).unwrap();
        }
        let sent = s.send(&open());
        let error = sent.reply["error"].as_str().unwrap_or_default();
        assert!(error.contains("weforge-github-token"), "{}", sent.answer);
        assert!(!sent.answer.contains(TOKEN), "{}", sent.answer);
        assert!(s.calls().is_empty());
    }
    // And a machine that names no sender.
    let mut s = Sender::new();
    s.env.insert(
        "WEFORGE_GITHUB_SEND".into(),
        s.home.join("absent").display().to_string(),
    );
    let sent = s.send(&open());
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    assert!(s.calls().is_empty());
}

#[test]
fn a_malformed_request_or_too_long_a_line_is_an_error_before_github_is_asked() {
    let push = json!({"repository": REPOSITORY});
    let call = |fields: Value| {
        json!({"call": {"repository": REPOSITORY, "method": "POST", "path": PULLS,
            "fields": fields}})
        .to_string()
    };
    let mut lines = vec![
        "{}".to_string(),
        json!([REPOSITORY, push]).to_string(),
        json!({ "merge": push }).to_string(),
        json!({"push": push, "call": push}).to_string(),
        format!("{{\"push\": {push}, \"push\": {push}}}"),
        format!("{{\"push\": {push}}} {{}}"),
        r#"{"push": {"repository": "a/b", "repository": "c/d"}}"#.to_string(),
        json!({"push": {}}).to_string(),
        json!({"push": {"repository": REPOSITORY, "force": true}}).to_string(),
        call(json!([["title"]])),
        call(json!([["title", "a", "b"]])),
        call(json!([["title", 1]])),
        json!({"call": {"repository": REPOSITORY, "method": "POST", "path": PULLS}}).to_string(),
    ];
    for repository in [
        "owner", "a/b/c", "../b", "a/..", "a/.", "/b", "a/", "a b/c", "a/b?x", "a/{repo}",
    ] {
        lines.push(json!({"push": {"repository": repository}}).to_string());
    }
    let mut s = Sender::new();
    for line in lines {
        let sent = s.send_bytes(format!("{line}\n").as_bytes());
        assert!(sent.reply["error"].is_string(), "{line}: {}", sent.answer);
        assert!(s.calls().is_empty(), "{line}");
    }
    // A line of over 1 MiB is read no further.
    let body = "x".repeat(1 << 20);
    let long = call(json!([["title", "x"], ["body", body]]));
    let sent = s.send_bytes(format!("{long}\n").as_bytes());
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    // Nor is one that never ends.
    let sent = s.send_bytes(b"{}");
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    assert_eq!(sent.status, 0);
    assert!(s.calls().is_empty());
}

#[test]
fn as_the_sender_s_account_a_place_named_by_the_environment_is_refused() {
    let env = |name: &str| HashMap::from([(OsString::from(name), OsString::from("/elsewhere"))]);
    for name in ["WEFORGE_GITHUB_SEND", "WEFORGE_GITHUB_SEND_HOME"] {
        assert_eq!(
            place_named(Some("weforge-github-send"), &env(name)),
            Some(name)
        );
        assert_eq!(place_named(None, &env(name)), Some(name));
        assert_eq!(place_named(Some("someone"), &env(name)), None);
    }
}

// The pushes, over real git: a bare repository stands for GitHub. The session's
// end is this file's own, which sends what an honest git would not.

/// The address the sender's git reaches.
const ADDRESS: &str = "https://github.com/octo-owner/scratch.git";
const ZEROS: &str = "0000000000000000000000000000000000000000";

/// What precedes the verb of each of the sender's git calls that reaches
/// GitHub.
const OPTIONS: [&str; 16] = [
    "-c",
    "credential.helper=",
    "-c",
    "credential.helper=!gh auth git-credential",
    "-c",
    "core.askPass=",
    "-c",
    "protocol.allow=never",
    "-c",
    "protocol.https.allow=always",
    "-c",
    "http.extraHeader=",
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "http.followRedirects=false",
];

fn real_git() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("git"))
        .find(|git| git.is_file())
        .expect("git on PATH")
}

struct Pushes {
    s: Sender,
    remote: PathBuf,
    work: PathBuf,
    /// The git calls that named GitHub, two files each.
    reached: PathBuf,
}

impl Pushes {
    /// `main` on GitHub holds one commit, which the work tree made, and the
    /// check writes down what it can read and passes.
    fn new() -> Pushes {
        let s = Sender::new();
        let root = s.h.root.path().canonicalize().unwrap();
        let remote = root.join("remote.git");
        let work = root.join("work");
        let reached = root.join("reached");
        for dir in [&remote, &work, &reached] {
            fs::create_dir(dir).unwrap();
        }
        stand_in(
            &s.h.bin.join("git"),
            &format!(
                r#"case "$*" in *github.com*)
  n=$(ls '{reached}' | grep -c args)
  printf '%s\n' "$@" > '{reached}'/$n.args
  printf '%s' "$GH_TOKEN" > '{reached}'/$n.token ;;
esac
{at_remote}exec '{git}' "$@"
"#,
                at_remote = at_remote(OPTIONS.len(), ADDRESS, &remote, &s.h.bin),
                reached = reached.display(),
                git = real_git().display(),
            ),
        );
        let p = Pushes {
            s,
            remote,
            work,
            reached,
        };
        p.git(&p.remote, &["init", "-q", "--bare", "-b", "main"]);
        p.git(&p.work, &["init", "-q", "-b", "main"]);
        p.commit("base", "base");
        p.publish("refs/heads/main");
        p.reads("exit 0");
        p
    }

    fn git(&self, dir: &std::path::Path, args: &[&str]) -> String {
        let out = self.git_output(dir, args, b"");
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn git_output(
        &self,
        dir: &std::path::Path,
        args: &[&str],
        input: &[u8],
    ) -> std::process::Output {
        let mut child = Command::new(real_git())
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(args)
            .env("HOME", self.s.h.root.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("git runs");
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().expect("git runs")
    }

    /// A commit in the work tree that adds `name` holding `text`.
    fn commit(&self, name: &str, text: &str) -> String {
        fs::write(self.work.join(name), text).unwrap();
        self.git(&self.work, &["add", name]);
        self.git(&self.work, &["commit", "-q", "-m", name]);
        self.head()
    }

    fn head(&self) -> String {
        self.git(&self.work, &["rev-parse", "HEAD"])
    }

    /// Put the work tree's head at `r` on GitHub.
    fn publish(&self, r: &str) {
        let remote = self.remote.to_str().unwrap();
        self.git(&self.work, &["push", "-q", remote, &format!("+HEAD:{r}")]);
    }

    /// What GitHub holds at `r`, empty where it holds nothing.
    fn at(&self, r: &str) -> String {
        self.git(&self.remote, &["for-each-ref", "--format=%(objectname)", r])
    }

    fn mirror(&self) -> PathBuf {
        self.s.home.join(format!("mirror/{ID}.git"))
    }

    /// Whether the mirror's own objects hold `name`.
    fn mirrored(&self, name: &str) -> bool {
        self.git_output(&self.mirror(), &["cat-file", "-e", name], b"")
            .status
            .success()
    }

    /// Put in place a check that writes down what it is asked and what it can
    /// read of it, and then does `then`.
    fn reads(&self, then: &str) {
        let asked = self.s.asked.display();
        stand_in(
            &self.s.check_file(ID),
            &format!(
                r#"n=$(ls '{asked}' | grep -c args)
echo "$*" > '{asked}'/$n.args
env > '{asked}'/$n.env
cat > '{asked}'/$n.input
read -r old new ref < '{asked}'/$n.input
git rev-list --objects "$new" --not --all 2>/dev/null > '{asked}'/$n.list
cut -d' ' -f1 '{asked}'/$n.list | git cat-file --batch 2>/dev/null > '{asked}'/$n.batch
{then}
"#
            ),
        );
    }

    /// What the check's `n`th asking wrote down as `part`.
    fn read(&self, n: usize, part: &str) -> String {
        String::from_utf8_lossy(
            &fs::read(self.s.asked.join(format!("{n}.{part}"))).unwrap_or_default(),
        )
        .into_owned()
    }

    /// The pack git makes of `revs`, one a line.
    fn pack_of(&self, revs: &[&str]) -> Vec<u8> {
        let input = revs.join("\n") + "\n";
        let out = self.git_output(
            &self.work,
            &["pack-objects", "--revs", "--stdout", "-q"],
            input.as_bytes(),
        );
        assert!(out.status.success(), "{out:?}");
        out.stdout
    }

    /// A pack of exactly `objects`.
    fn pack_exactly(&self, objects: &[&str]) -> Vec<u8> {
        let input = objects
            .iter()
            .fold(String::new(), |all, one| all + one + "\n");
        let out = self.git_output(
            &self.work,
            &["pack-objects", "--stdout", "-q"],
            input.as_bytes(),
        );
        assert!(out.status.success(), "{out:?}");
        out.stdout
    }

    /// Push as a session's git does, but with nothing checked on the way:
    /// `commands` are the packets before the flush, and `pack` what follows.
    fn say(&mut self, commands: &[String], pack: &[u8]) -> Sent {
        self.s.numbered();
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        let input = OwnedFd::from(theirs);
        let output = input.try_clone().unwrap();
        let child = self
            .s
            .program()
            .stdin(input)
            .stdout(output)
            .spawn()
            .unwrap();
        let line = json!({"push": {"repository": REPOSITORY}});
        ours.write_all(format!("{line}\n").as_bytes()).unwrap();
        // The refs it advertises, to their flush, or its error.
        let mut answer = Vec::new();
        loop {
            let mut size = [0; 4];
            if ours.read_exact(&mut size).is_err() {
                break;
            }
            let size = usize::from_str_radix(std::str::from_utf8(&size).unwrap(), 16).unwrap();
            if size == 0 {
                let mut said = String::new();
                for command in commands {
                    said += &format!("{:04x}{command}", command.len() + 4);
                }
                let _ = ours.write_all(format!("{said}0000").as_bytes());
                let _ = ours.write_all(pack);
                let _ = ours.shutdown(std::net::Shutdown::Write);
                answer.clear();
                let _ = ours.read_to_end(&mut answer);
                answer = heard(&answer);
                break;
            }
            answer.resize(size - 4, 0);
            ours.read_exact(&mut answer).unwrap();
        }
        let output = child.wait_with_output().unwrap();
        Sent {
            status: output.status.code().unwrap_or(-1),
            reply: Value::Null,
            answer: String::from_utf8_lossy(&answer).into_owned(),
            journal: String::from_utf8(output.stderr).unwrap(),
        }
    }

    /// Push `new` to `r` with `pack`, saying that `r` holds `old`.
    fn push_pack(&mut self, r: &str, old: &str, new: &str, pack: &[u8]) -> Sent {
        self.say(&[update(old, new, r)], pack)
    }

    /// Push `new` to `r` with its whole history.
    fn push(&mut self, r: &str, new: &str) -> Sent {
        let old = Some(self.at(r)).filter(|old| !old.is_empty());
        let pack = self.pack_of(&[new]);
        self.push_pack(r, &old.unwrap_or(ZEROS.into()), new, &pack)
    }

    fn delete(&mut self, r: &str, old: &str) -> Sent {
        self.push_pack(r, old, ZEROS, b"")
    }

    /// The journal's one line for a push of `verdict`.
    fn journal(verdict: &str) -> String {
        format!("weforge-github-send: repository {ID}, push, {verdict}\n")
    }
}

/// What the packets of an answer hold: git's report and then what the far end
/// said, which comes in as many packets as it was written in.
fn heard(mut packets: &[u8]) -> Vec<u8> {
    let (mut report, mut said) = (Vec::new(), Vec::new());
    while let Some((size, rest)) = packets.split_at_checked(4) {
        let size = usize::from_str_radix(std::str::from_utf8(size).unwrap(), 16).unwrap();
        let (packet, rest) = rest.split_at(size.saturating_sub(4));
        match packet.split_first() {
            Some((1, text)) => report.extend(text),
            Some((_, text)) => said.extend(text),
            None => {}
        }
        packets = rest;
    }
    report.append(&mut said);
    report
}

/// One update's packet, with what a session's git asks of the answer.
fn update(old: &str, new: &str, r: &str) -> String {
    format!("{old} {new} {r}\0 report-status side-band-64k")
}

/// That git told the session that `r` was written.
fn sent(sent: &Sent, r: &str) {
    assert!(
        sent.answer.contains(&format!("ok {r}\n")),
        "{}",
        sent.answer
    );
    assert_eq!(sent.journal, Pushes::journal("passed"));
}

/// That `r` stands at GitHub as it did, at `held`, and what the answer says.
fn not_sent(sent: &Sent, p: &Pushes, r: &str, held: &str, says: &str) {
    assert!(
        !sent.answer.contains(&format!("ok {r}\n")),
        "{}",
        sent.answer
    );
    assert!(sent.answer.contains(says), "{says}: {}", sent.answer);
    assert_eq!(p.at(r), held, "{}", sent.answer);
}

const TOPIC: &str = "refs/heads/topic";

#[test]
fn a_push_is_checked_in_quarantine_and_sent() {
    let mut p = Pushes::new();
    let base = p.head();
    let held = p.git(&p.work, &["rev-parse", "HEAD:base"]);
    p.commit("gone", "text that was removed");
    p.git(&p.work, &["rm", "-q", "gone"]);
    let new = p.commit("added", "added text");
    let tree = p.git(&p.work, &["rev-parse", "HEAD^{tree}"]);
    let blob = p.git(&p.work, &["rev-parse", "HEAD:added"]);
    sent(&p.push(TOPIC, &new), TOPIC);
    assert_eq!(p.read(0, "args"), "push\n");
    assert_eq!(p.read(0, "input"), format!("{ZEROS} {new} {TOPIC}\n"));
    let list = p.read(0, "list");
    for object in [&new, &tree, &blob] {
        assert!(list.contains(object.as_str()), "{object}: {list}");
    }
    // What GitHub holds is not listed as new, and what a later commit of the
    // push removed is.
    assert!(!list.contains(&base) && !list.contains(&held), "{list}");
    assert!(p.read(0, "batch").contains("added text"));
    assert!(p.read(0, "batch").contains("text that was removed"));
    assert!(!p.read(0, "env").contains("GH_TOKEN"));
    assert_eq!(p.at(TOPIC), new);
    // A second push of the same ref names what GitHub holds there.
    let next = p.commit("next", "next");
    sent(&p.push(TOPIC, &next), TOPIC);
    assert_eq!(p.read(1, "input"), format!("{new} {next} {TOPIC}\n"));
    assert_eq!(p.at(TOPIC), next);
}

#[test]
fn a_refused_push_leaves_nothing_and_nobody_is_told_what_the_check_said() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    p.reads("echo matched-word; echo matched-word >&2; exit 1");
    let refused = p.push(TOPIC, &new);
    let says = "outbound-check: the project's check refused the push\n";
    not_sent(&refused, &p, TOPIC, "", says);
    assert!(
        !refused.answer.contains("matched-word"),
        "{}",
        refused.answer
    );
    assert_eq!(refused.journal, Pushes::journal("refused"));
    assert!(!p.mirrored(&new));
}

#[test]
fn only_what_the_check_was_given_is_pushed_and_what_else_came_is_new_when_it_is() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    p.git(&p.work, &["checkout", "-q", "-b", "other", "main~1"]);
    let other = p.commit("unasked", "nobody was asked about this");
    let pack = p.pack_of(&[&new, &other]);
    sent(&p.push_pack(TOPIC, ZEROS, &new, &pack), TOPIC);
    let there = p.git_output(&p.remote, &["cat-file", "-e", &other], b"");
    assert!(!there.status.success(), "GitHub got what was not asked");
    // The mirror may hold it now, and the check is asked about it all the same.
    let r = "refs/heads/other";
    let none = p.pack_exactly(&[]);
    sent(&p.push_pack(r, ZEROS, &other, &none), r);
    assert!(p.read(1, "batch").contains("nobody was asked about this"));
}

#[test]
fn a_pack_without_what_is_pushed_or_its_history_is_not_put_to_the_check() {
    let mut p = Pushes::new();
    p.commit("first", "first");
    let new = p.commit("second", "second");
    let whole = p.pack_of(&[&new]);
    let tree = p.git(&p.work, &["rev-parse", "HEAD^{tree}"]);
    let files = p.git(&p.work, &["ls-tree", "-r", "--object-only", "HEAD"]);
    let mut without_parent: Vec<&str> = files.lines().collect();
    without_parent.extend([new.as_str(), tree.as_str()]);
    let without_parent = p.pack_exactly(&without_parent);
    let plain = vec![update(ZEROS, &new, TOPIC)];
    // Git takes it from a session that says its history is cut there.
    let shallow = vec![format!("shallow {new}"), plain[0].clone()];
    let cases = [
        ("nothing", &plain, Vec::new()),
        ("no pack", &plain, b"not a pack at all".to_vec()),
        ("cut short", &plain, whole[..whole.len() - 30].to_vec()),
        ("another commit's", &plain, p.pack_of(&["main~2"])),
        ("without its parent", &plain, without_parent.clone()),
        ("shallow", &shallow, without_parent),
    ];
    for (name, commands, pack) in cases {
        let answered = p.say(commands, &pack);
        not_sent(&answered, &p, TOPIC, "", "");
        assert!(p.s.askings().is_empty(), "{name}: the check was asked");
    }
    // Nor is a commit git finds malformed.
    let text = format!("tree {tree}\n\nno author\n");
    let hash = [
        "hash-object",
        "-t",
        "commit",
        "-w",
        "--stdin",
        "--literally",
    ];
    let made = p.git_output(&p.work, &hash, text.as_bytes()).stdout;
    let new = String::from_utf8(made).unwrap().trim().to_string();
    let pack = p.pack_of(&[&new]);
    let answered = p.push_pack(TOPIC, ZEROS, &new, &pack);
    not_sent(&answered, &p, TOPIC, "", "unpacker error");
    assert!(p.s.askings().is_empty(), "the check was asked");
}

#[test]
fn a_tag_and_what_is_no_commit_are_not_pushed_though_the_check_would_pass_them() {
    let mut p = Pushes::new();
    let held = p.head();
    p.publish("refs/tags/held");
    let commit = p.commit("added", "added text");
    p.git(&p.work, &["tag", "-a", "-m", "a tag's words", "v1"]);
    for name in ["v1", "HEAD^{tree}", "HEAD:added"] {
        let new = p.git(&p.work, &["rev-parse", name]);
        let pack = p.pack_of(&[&commit, &new]);
        let answered = p.push_pack(TOPIC, ZEROS, &new, &pack);
        not_sent(
            &answered,
            &p,
            TOPIC,
            "",
            "weforge-github-send: what is pushed is no commit",
        );
        assert_eq!(answered.journal, Pushes::journal("error"));
    }
    let says = "weforge-github-send: the sender pushes and deletes no tag";
    for r in ["refs/tags/v1", "refs/tags/release/v1"] {
        not_sent(&p.push(r, &commit), &p, r, "", says);
    }
    let r = "refs/tags/held";
    not_sent(&p.push(r, &commit), &p, r, &held, says);
    not_sent(&p.delete(r, &held), &p, r, &held, says);
    assert!(p.s.askings().is_empty(), "the check was asked");
    // A branch may be named like a tag's place.
    let r = "refs/heads/tags/v1";
    sent(&p.push(r, &commit), r);
}

/// The check may read `<old>`, which is the session's word until GitHub holds
/// the ref to it.
#[test]
fn a_push_that_says_the_ref_holds_what_it_does_not_is_not_sent() {
    let mut p = Pushes::new();
    let base = p.head();
    let new = p.commit("added", "added text");
    sent(&p.push(TOPIC, &new), TOPIC);
    p.git(&p.work, &["checkout", "-q", "-b", "other", &base]);
    let other = p.commit("other", "other");
    let pack = p.pack_of(&[&other]);
    for old in [ZEROS, &base, &other] {
        let answered = p.push_pack(TOPIC, old, &other, &pack);
        not_sent(&answered, &p, TOPIC, &new, "stale info");
        not_sent(&p.delete(TOPIC, old), &p, TOPIC, &new, "");
    }
    // One that says what it holds replaces it.
    sent(&p.push_pack(TOPIC, &new, &other, &pack), TOPIC);
    assert_eq!(p.at(TOPIC), other);
}

#[test]
fn a_deletion_is_put_to_the_check() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    p.publish(TOPIC);
    p.reads("exit 1");
    let refused = p.delete(TOPIC, &new);
    not_sent(&refused, &p, TOPIC, &new, "outbound-check: ");
    p.reads("exit 0");
    sent(&p.delete(TOPIC, &new), TOPIC);
    assert_eq!(p.at(TOPIC), "");
    assert_eq!(p.read(1, "input"), format!("{new} {ZEROS} {TOPIC}\n"));
}

#[test]
fn a_push_of_two_refs_is_not_put_to_the_check() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    let commands = [
        update(ZEROS, &new, TOPIC),
        format!("{ZEROS} {new} refs/heads/second"),
    ];
    let pack = p.pack_of(&[&new]);
    let answered = p.say(&commands, &pack);
    not_sent(&answered, &p, TOPIC, "", "writes one ref");
    assert_eq!(p.at("refs/heads/second"), "");
    assert!(p.s.askings().is_empty(), "the check was asked");
}

/// Git shows another object under a commit's name where `refs/replace` says so.
#[test]
fn no_ref_github_holds_changes_what_the_check_reads() {
    let mut p = Pushes::new();
    let base = p.head();
    let new = p.commit("added", "added text");
    let r = format!("refs/replace/{new}");
    p.git(&p.work, &["checkout", "-q", &base]);
    p.publish(&r);
    sent(&p.push(TOPIC, &new), TOPIC);
    assert!(p.read(0, "batch").contains("added text"));
}

#[test]
fn a_mirror_that_a_killed_run_broke_is_made_again() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    sent(&p.push(TOPIC, &new), TOPIC);
    for broken in ["refs/namespaces/github/refs/heads/topic.lock", "HEAD"] {
        fs::write(p.mirror().join(broken), "").unwrap();
        let next = p.commit(&broken.replace('/', "-"), "next");
        p.publish("refs/heads/main");
        p.git(&p.work, &["commit", "-q", "--allow-empty", "-m", "on"]);
        assert_ne!(p.head(), next);
        p.git(&p.remote, &["update-ref", TOPIC, "main"]);
        let head = p.head();
        sent(&p.push(TOPIC, &head), TOPIC);
        assert_eq!(p.at(TOPIC), head);
    }
}

/// Whether git's temporary files are in the mirror.
fn leavings(p: &Pushes) -> bool {
    fs::read_dir(p.mirror().join("objects"))
        .unwrap()
        .any(|entry| {
            let name = entry.unwrap().file_name();
            name.to_string_lossy().starts_with("tmp_")
        })
}

/// The parent of the check's parent, the hook, is git's receiver, and its
/// parent the sender.
const RECEIVER: &str = "receiver=$(cut -d' ' -f4 /proc/$PPID/stat)";

#[test]
fn what_a_killed_run_took_in_is_gone_at_the_next_start() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    p.reads(&format!("{RECEIVER}; kill -KILL $receiver $PPID"));
    let answered = p.push(TOPIC, &new);
    not_sent(&answered, &p, TOPIC, "", "");
    assert!(leavings(&p), "the kill left nothing to clear");
    // The check outlived the others by a moment.
    let lock = |id: &str| {
        let file = fs::File::create(p.s.home.join(format!("mirror/{id}.lock"))).unwrap();
        file.lock().unwrap();
        file
    };
    drop(lock(&ID.to_string()));
    // Another repository's mirror, which no run holds, and one that a run does.
    drop(lock("77"));
    let held = lock("78");
    let [free, held_pack] = ["77", "78"].map(|id| {
        let pack = p.s.home.join(format!("mirror/{id}.git/objects/pack"));
        fs::create_dir_all(&pack).unwrap();
        fs::write(pack.join("pack-whole.pack"), "").unwrap();
        fs::write(pack.join("pack-whole.keep"), "").unwrap();
        fs::write(pack.join("tmp_pack_cut"), "").unwrap();
        pack
    });

    // The next start is for a call, which takes no mirror.
    p.s.numbered();
    p.s.send(&call("GET", "nowhere", &[]));

    assert!(!leavings(&p));
    assert!(!free.join("tmp_pack_cut").exists());
    assert!(!free.join("pack-whole.keep").exists());
    assert!(free.join("pack-whole.pack").exists());
    assert!(held_pack.join("tmp_pack_cut").exists(), "a run holds it");
    drop(held);
}

#[test]
fn a_mirror_is_held_until_the_last_program_of_a_killed_run_is_gone() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    let [killed, go] = ["killed", "go"].map(|name| p.s.h.root.path().join(name));
    p.reads(&format!(
        "{RECEIVER}; sender=$(cut -d' ' -f4 /proc/$receiver/stat); kill -KILL $sender
while grep -q ') [^Z] ' /proc/$sender/stat; do sleep 0.01; done; echo > '{}'
while [ ! -e '{}' ]; do sleep 0.05; done; exit 1",
        killed.display(),
        go.display()
    ));
    let mirror = p.mirror();
    std::thread::scope(|scope| {
        let push = scope.spawn(|| p.push(TOPIC, &new));
        while !killed.exists() {
            assert!(!push.is_finished(), "the check was not asked");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let lock = fs::File::open(mirror.with_extension("lock")).unwrap();
        let free = lock.try_lock().is_ok();
        fs::write(&go, "").unwrap();
        assert!(!free, "the receiver still runs");
        assert_ne!(push.join().unwrap().status, 0);
        lock.lock().unwrap();
    });
}

/// A push that waits for the mirror while the run that holds it is killed.
#[test]
fn what_a_killed_run_took_in_is_gone_for_the_push_that_waited() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    sent(&p.push(TOPIC, &new), TOPIC);
    let next = p.commit("next", "next text");
    let mirror = p.mirror();
    let lock = fs::File::open(mirror.with_extension("lock")).unwrap();
    lock.lock().unwrap();
    // The sender's lock is a second open of the file, and its wait is listed.
    let waits = || {
        let locks = fs::read_to_string("/proc/locks").unwrap();
        let inode = format!(
            ":{} ",
            std::os::unix::fs::MetadataExt::ino(&lock.metadata().unwrap())
        );
        locks
            .lines()
            .any(|line| line.contains("->") && line.contains(&inode))
    };
    std::thread::scope(|scope| {
        let push = scope.spawn(|| p.push(TOPIC, &next));
        while !waits() {
            assert!(!push.is_finished(), "it did not wait");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        fs::create_dir(mirror.join("objects/tmp_objdir-incoming-killed")).unwrap();
        lock.unlock().unwrap();
        sent(&push.join().unwrap(), TOPIC);
    });
    assert!(!leavings(&p));
}

#[test]
fn a_push_over_the_size_limit_is_refused_with_its_reason_and_leaves_nothing() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    // The sender's own limit, made small.
    let git = p.s.h.bin.join("git");
    let script = fs::read_to_string(stand_in_script(&git)).unwrap();
    let small = r#"n=$#; i=0
while [ $i -lt $n ]; do
  a=$1; shift
  [ "$a" = receive.maxInputSize=2g ] && a=receive.maxInputSize=64
  set -- "$@" "$a"; i=$((i+1))
done
"#;
    stand_in(&git, &format!("{small}{script}"));
    let answered = p.push(TOPIC, &new);
    let says = "pack exceeds maximum allowed size";
    not_sent(&answered, &p, TOPIC, "", says);
    assert!(p.s.askings().is_empty(), "the check was asked");
    assert!(!leavings(&p));
}

#[test]
fn pushes_at_the_same_time_all_arrive() {
    let p = Pushes::new();
    let new = p.commit("added", "added text");
    let root = p.s.h.root.path();
    let names = ["one", "two", "three", "four"];
    // Each with answers of its own, since the double takes them from a file.
    let mut pushes: Vec<Pushes> = names
        .iter()
        .map(|name| {
            let mut s = Sender {
                h: Harness::new(),
                home: p.s.home.clone(),
                token_file: p.s.token_file.clone(),
                asked: p.s.asked.clone(),
                fixtures: root.join(format!("{name}.json")),
                answers: BTreeMap::new(),
                env: p.s.env.clone(),
            };
            let fixtures = s.fixtures.display().to_string();
            s.env.insert("STUB_FIXTURE".into(), fixtures);
            let [remote, work, reached] = [&p.remote, &p.work, &p.reached].map(PathBuf::clone);
            Pushes {
                s,
                remote,
                work,
                reached,
            }
        })
        .collect();
    std::thread::scope(|scope| {
        for (push, name) in pushes.iter_mut().zip(names) {
            let (r, new) = (format!("refs/heads/{name}"), &new);
            scope.spawn(move || sent(&push.push(&r, new), &r));
        }
    });
    for name in names {
        assert_eq!(p.at(&format!("refs/heads/{name}")), new);
    }
}

#[test]
fn a_failed_check_sends_nothing() {
    for then in ["exit 2", "kill -KILL $$", "sleep 30"] {
        let mut p = Pushes::new();
        p.s.env
            .insert("WEFORGE_OUTBOUND_CHECK_TIMEOUT".into(), "2".into());
        let new = p.commit("added", "added text");
        p.reads(then);
        let answered = p.push(TOPIC, &new);
        let says = "weforge-github-send: the project's check failed on the push: ";
        not_sent(&answered, &p, TOPIC, "", says);
        assert_eq!(answered.journal, Pushes::journal("error"));
    }
}

#[test]
fn a_push_without_a_check_is_answered_as_git_reads_an_error() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    fs::remove_file(p.s.check_file(ID)).unwrap();
    let answered = p.push(TOPIC, &new);
    not_sent(&answered, &p, TOPIC, "", "ERR there is no check");
    assert_eq!(answered.journal, Pushes::journal("error"));
}

#[test]
fn every_git_call_that_reaches_github_carries_decision_9_s_options_no_redirect_and_the_sender_s_token()
 {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    sent(&p.push(TOPIC, &new), TOPIC);
    let calls: Vec<(Vec<String>, String)> = (0..)
        .map_while(|n| {
            let args = fs::read_to_string(p.reached.join(format!("{n}.args"))).ok()?;
            let token = fs::read_to_string(p.reached.join(format!("{n}.token"))).ok()?;
            Some((args.lines().map(String::from).collect(), token))
        })
        .collect();
    let fetch = ["-c", "maintenance.autoDetach=false", "fetch"];
    assert_eq!(calls[0].0[OPTIONS.len()..][..3], fetch);
    assert_eq!(calls[1].0[OPTIONS.len()], "push");
    assert_eq!(calls.len(), 2);
    for (args, token) in &calls {
        assert_eq!(args[..OPTIONS.len()], OPTIONS, "{args:?}");
        assert_eq!(token, TOKEN);
    }
}
