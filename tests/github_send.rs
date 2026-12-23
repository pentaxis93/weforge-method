//! The sender, run as the socket runs it: one request on its standard input,
//! one line back. `gh` is the test double and the project's check a script
//! that writes down what it was asked. No test reaches GitHub.
// The calls a test expects are written as lists, borrowed where one is asked for.
#![allow(clippy::useless_vec)]
mod support;

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use support::{Harness, stand_in};
use weforge_method::github_send::{Request, parse, place_named, row};

/// A stand-in for the sender's token: it authenticates nowhere.
const TOKEN: &str = "ghs_not-a-real-token";
const NOW: &str = "2026-11-12T00:00:00Z";
const EXPIRY: &str = "2026-11-12T01:00:00Z";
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
        let home = root.join("sender-home");
        let dir = root.join("sender-run");
        let asked = root.join("asked");
        for made in [&home, &dir, &asked] {
            fs::create_dir(made).unwrap();
        }
        let token_file = dir.join("token");
        fs::write(&token_file, format!("{TOKEN}\n{EXPIRY}\n")).unwrap();
        let file = root.join("github-send");
        fs::write(&file, format!("{}\n", dir.display())).unwrap();
        let fixtures = root.join("fixtures.json");
        let mut env = h.env();
        env.insert("STUB_LOG".into(), h.log.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixtures.display().to_string());
        env.insert("STUB_TOKEN".into(), TOKEN.into());
        env.insert("WEFORGE_GITHUB_SEND".into(), file.display().to_string());
        env.insert(
            "WEFORGE_GITHUB_SEND_HOME".into(),
            home.display().to_string(),
        );
        env.insert("WEFORGE_NOW".into(), NOW.into());
        let sender = Sender {
            h,
            home,
            token_file,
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

    fn send_bytes(&mut self, input: &[u8]) -> Sent {
        let answers: serde_json::Map<String, Value> = self
            .answers
            .iter()
            .map(|(key, list)| (key.clone(), Value::Array(list.clone())))
            .collect();
        fs::write(&self.fixtures, Value::Object(answers).to_string()).unwrap();
        let env: HashMap<OsString, OsString> =
            self.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
        let mut child = Command::new(env!("CARGO_BIN_EXE_weforge-github-send"))
            .env_clear()
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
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
    json!({"repository": REPOSITORY, "call": {"method": method, "path": path, "fields": fields}})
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
            "PATCH",
            format!("{PULLS}/7"),
            vec![("title", "A change"), ("body", "Words.")],
        ),
        ("PATCH", format!("{PULLS}/7"), vec![("state", "closed")]),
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
fn every_row_with_no_check_in_place_sends_nothing() {
    for (method, path, fields) in rows() {
        let mut s = Sender::new();
        s.numbered();
        fs::remove_dir_all(s.home.join("checks")).unwrap();
        let sent = s.send(&call(method, &path, &fields));
        assert!(sent.reply["error"].is_string(), "{}", sent.answer);
        assert!(s.writes().is_empty(), "{method} {path}");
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
fn a_refused_text_is_in_neither_the_answer_nor_the_journal() {
    let fields = [
        ("title", "a-made-up-word"),
        ("body", "another-made-up-word"),
    ];
    for code in [1, 2] {
        let mut s = Sender::new();
        s.numbered();
        s.check(ID, &format!("exit {code}"));
        let sent = s.send(&call("PATCH", &format!("{PULLS}/7"), &fields));
        assert_eq!(s.askings().len(), 1);
        for text in [&sent.answer, &sent.journal] {
            assert!(!text.is_empty());
            assert!(!text.contains("made-up"), "{text}");
        }
        assert!(s.writes().is_empty());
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
    let sent = s.send(&json!({"repository": renamed,
        "call": {"method": "PATCH", "path": path, "fields": [["state", "closed"]]}}));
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
        format!("{{\"repository\": \"{word}\"}}"),
        format!(
            "{{\"repository\": \"o/n\", \"push\": {{\"ref\": \"{word}\", \"new\": \"{HEAD}\", \"lease\": null}}}}"
        ),
        format!(
            "{{\"repository\": \"o/n\", \"push\": {{\"ref\": \"refs/heads/x\", \"new\": \"{word}\", \"lease\": null}}}}"
        ),
        format!(
            "{{\"repository\": \"o/n\", \"delete\": {{\"ref\": \"refs/heads/x\", \"lease\": \"{word}\"}}}}"
        ),
        format!(
            "{{\"repository\": \"o/n\", \"call\": {{\"method\": \"{word}\", \"path\": \"{word}\", \"fields\": [[\"{word}\", \"{word}\"]]}}}}"
        ),
        format!(
            "{{\"repository\": \"o/n\", \"call\": {{\"method\": 1, \"path\": \"{word}\", \"fields\": \"{word}\"}}}}"
        ),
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
fn a_request_with_two_operations_an_unknown_key_a_key_twice_or_too_long_a_line_is_an_error() {
    let push = json!({"ref": "refs/heads/x", "new": HEAD, "lease": null});
    let delete = json!({"ref": "refs/heads/x", "lease": HEAD});
    let good = |line: String| parse(&line).is_ok();
    let with = |key: &str, value: &Value| {
        let mut request = json!({"repository": REPOSITORY});
        request[key] = value.clone();
        request.to_string()
    };
    assert_eq!(
        parse(&with("push", &push)),
        Ok(Request::Push {
            repository: REPOSITORY.into(),
            r: "refs/heads/x".into(),
            new: HEAD.into(),
            lease: None,
        })
    );
    for (lease, expected) in [("", Some(None)), (HEAD, Some(Some(HEAD.to_string())))] {
        let push = json!({"ref": "refs/heads/x", "new": HEAD, "lease": lease});
        let Ok(Request::Push { lease, .. }) = parse(&with("push", &push)) else {
            panic!("a push");
        };
        assert_eq!(lease, expected);
    }
    assert!(good(with("delete", &delete)));
    assert!(good(open().to_string()));
    let mut two = json!({"repository": REPOSITORY, "push": push, "delete": delete});
    assert!(!good(two.to_string()));
    two["push"] = Value::Null;
    assert!(!good(two.to_string()));
    for line in [
        json!({"repository": REPOSITORY}).to_string(),
        json!({"push": push}).to_string(),
        json!([REPOSITORY, push]).to_string(),
        format!(
            "{{\"repository\": \"{REPOSITORY}\", \"repository\": \"o/n\", \"delete\": {delete}}}"
        ),
        format!("{{\"repository\": \"{REPOSITORY}\", \"delete\": {delete}, \"delete\": {delete}}}"),
        format!(
            "{{\"repository\": \"{REPOSITORY}\", \"delete\": {{\"ref\": \"refs/heads/x\", \"ref\": \"refs/heads/y\", \"lease\": \"{HEAD}\"}}}}"
        ),
        format!("{{\"repository\": \"{REPOSITORY}\", \"delete\": {delete}}} {{}}"),
        with(
            "delete",
            &json!({"ref": "refs/heads/x", "lease": HEAD, "force": true}),
        ),
        with("delete", &json!({"ref": "refs/heads/x", "lease": ""})),
        with("delete", &json!({"ref": "refs/heads/x", "lease": null})),
        with("delete", &json!({"ref": "refs/heads/x"})),
        with("push", &json!({"ref": "refs/heads/x", "new": HEAD})),
        with(
            "push",
            &json!({"ref": "refs/heads/x", "new": "", "lease": null}),
        ),
        with(
            "push",
            &json!({"ref": "heads/x", "new": HEAD, "lease": null}),
        ),
        with(
            "push",
            &json!({"ref": "refs/heads/x y", "new": HEAD, "lease": null}),
        ),
        with(
            "push",
            &json!({"ref": "refs/heads/x", "new": HEAD.to_uppercase(), "lease": null}),
        ),
        with(
            "call",
            &json!({"method": "POST", "path": PULLS, "fields": [["title"]]}),
        ),
        with(
            "call",
            &json!({"method": "POST", "path": PULLS, "fields": [["title", "a", "b"]]}),
        ),
        with(
            "call",
            &json!({"method": "POST", "path": PULLS, "fields": [["title", 1]]}),
        ),
        with("call", &json!({"method": "POST", "path": PULLS})),
    ] {
        assert!(!good(line.clone()), "{line}");
    }
    for repository in [
        "owner", "a/b/c", "../b", "a/..", "a/.", "/b", "a/", "a b/c", "a/b?x", "a/{repo}",
    ] {
        let line = json!({"repository": repository, "delete": delete}).to_string();
        assert!(!good(line), "{repository}");
    }
    // A line of over 1 MiB is read no further.
    let mut s = Sender::new();
    s.numbered();
    let body = "x".repeat(1 << 20);
    let sent = s.send(&call(
        "PATCH",
        &format!("{PULLS}/7"),
        &[("title", "x"), ("body", &body)],
    ));
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    assert!(s.calls().is_empty());
    // Nor is one that never ends.
    let sent = s.send_bytes(b"{\"repository\": \"o/n\"}");
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    assert_eq!(sent.status, 0);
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

// The pushes, over real git: a bare repository stands for GitHub.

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
if [ "$1" = -c ] && [ "$2" = "credential.helper=" ]; then
  shift {options}
  n=$#; i=0
  while [ $i -lt $n ]; do
    a=$1; shift
    [ "$a" = '{ADDRESS}' ] && a='{remote}'
    set -- "$@" "$a"; i=$((i+1))
  done
fi
if [ "$1" = fetch ] && mv '{orphan}' '{orphan}.taken' 2>/dev/null; then
  kill -KILL $PPID
  i=0
  while [ ! -e '{orphan}.release' ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done
  exit 0
fi
if [ -e '{unlisted}' ] && [ "$1 $2 $3" = "rev-list --objects --quiet" ]; then
  exit 128
fi
exec '{git}' "$@"
"#,
                unlisted = root.join("unlisted").display(),
                orphan = root.join("orphan").display(),
                options = OPTIONS.len(),
                reached = reached.display(),
                remote = remote.display(),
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

    fn quarantines(&self) -> Vec<String> {
        fs::read_dir(self.mirror().join("objects"))
            .map(|entries| {
                entries
                    .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
                    .filter(|name| name.starts_with("incoming-"))
                    .collect()
            })
            .unwrap_or_default()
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
cat > '{asked}'/$n.input
env | grep '^GIT_' > '{asked}'/$n.env
read -r old new ref < '{asked}'/$n.input
git rev-list --objects "$new" --not --glob='refs/github/*' 2>/dev/null > '{asked}'/$n.list
cut -d' ' -f1 '{asked}'/$n.list | git cat-file --batch 2>/dev/null > '{asked}'/$n.batch
git ls-tree -r "$new" 2>/dev/null > '{asked}'/$n.tree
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
        let input = objects.join("\n") + "\n";
        let out = self.git_output(
            &self.work,
            &["pack-objects", "--stdout", "-q"],
            input.as_bytes(),
        );
        assert!(out.status.success(), "{out:?}");
        out.stdout
    }

    /// Send the push of `new` to `r`, with `pack` after its line.
    fn push_pack(&mut self, r: &str, new: &str, lease: Option<&str>, pack: &[u8]) -> Sent {
        self.s.numbered();
        let request = json!({"repository": REPOSITORY,
            "push": {"ref": r, "new": new, "lease": lease}});
        let mut input = format!("{request}\n").into_bytes();
        input.extend_from_slice(pack);
        self.s.send_bytes(&input)
    }

    /// Send the push of `new` to `r` with its whole history, as the adapter
    /// does.
    fn push(&mut self, r: &str, new: &str, lease: Option<&str>) -> Sent {
        let pack = self.pack_of(&[new]);
        self.push_pack(r, new, lease, &pack)
    }

    fn delete(&mut self, r: &str, lease: &str) -> Sent {
        self.s.numbered();
        self.s
            .send(&json!({"repository": REPOSITORY, "delete": {"ref": r, "lease": lease}}))
    }
}

/// The exit status of the program that sent.
fn status(sent: &Sent) -> i64 {
    sent.reply["status"]
        .as_i64()
        .unwrap_or_else(|| panic!("nothing was sent: {}", sent.answer))
}

fn nothing_sent(p: &Pushes, sent: &Sent, r: &str) {
    assert!(sent.reply["error"].is_string(), "{}", sent.answer);
    assert_eq!(p.at(r), "", "{}", sent.answer);
    assert!(p.quarantines().is_empty(), "{:?}", p.quarantines());
}

#[test]
fn a_push_is_checked_in_quarantine_and_sent_from_it() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    let tree = p.git(&p.work, &["rev-parse", "HEAD^{tree}"]);
    let blob = p.git(&p.work, &["rev-parse", "HEAD:added"]);
    let sent = p.push("refs/heads/topic", &new, None);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    assert_eq!(p.read(0, "args"), "push\n");
    assert_eq!(
        p.read(0, "input"),
        format!("{ZEROS} {new} refs/heads/topic\n")
    );
    let list = p.read(0, "list");
    for object in [&new, &tree, &blob] {
        assert!(list.contains(object.as_str()), "{object}: {list}");
    }
    assert!(p.read(0, "batch").contains("added text"));
    assert_eq!(p.at("refs/heads/topic"), new);
    assert!(!p.mirrored(&new), "the mirror took the objects");
    assert!(p.quarantines().is_empty(), "{:?}", p.quarantines());
    assert_eq!(
        sent.journal,
        format!("weforge-github-send: repository {ID}, push, passed\n")
    );
    // A second push of the same ref names what GitHub holds there.
    let next = p.commit("next", "next");
    let sent = p.push("refs/heads/topic", &next, None);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    assert_eq!(
        p.read(1, "input"),
        format!("{new} {next} refs/heads/topic\n")
    );
    assert_eq!(p.at("refs/heads/topic"), next);
}

#[test]
fn a_refused_push_leaves_nothing_at_github_or_in_the_mirror() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    p.reads("exit 1");
    let sent = p.push("refs/heads/topic", &new, None);
    assert_eq!(
        sent.reply,
        json!({"refused": "outbound-check", "message": "the project's check refused the push"}),
        "{}",
        sent.answer
    );
    assert_eq!(p.at("refs/heads/topic"), "");
    assert!(!p.mirrored(&new));
    assert!(p.quarantines().is_empty());
    assert!(
        sent.journal.ends_with("push, refused\n"),
        "{}",
        sent.journal
    );
}

#[test]
fn the_check_can_read_a_file_that_a_later_commit_of_the_push_removed() {
    let mut p = Pushes::new();
    p.commit("gone", "text that was removed");
    p.git(&p.work, &["rm", "-q", "gone"]);
    p.git(&p.work, &["commit", "-q", "-m", "remove it"]);
    let new = p.head();
    let sent = p.push("refs/heads/topic", &new, None);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    assert!(p.read(0, "batch").contains("text that was removed"));
}

#[test]
fn the_check_can_read_both_names_of_two_files_alike() {
    let mut p = Pushes::new();
    fs::write(p.work.join("first-name"), "alike").unwrap();
    fs::write(p.work.join("second-name"), "alike").unwrap();
    p.git(&p.work, &["add", "first-name", "second-name"]);
    p.git(&p.work, &["commit", "-q", "-m", "two"]);
    let new = p.head();
    let sent = p.push("refs/heads/topic", &new, None);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    let tree = p.read(0, "tree");
    assert!(
        tree.contains("first-name") && tree.contains("second-name"),
        "{tree}"
    );
}

#[test]
fn what_github_holds_is_not_listed_as_new() {
    let mut p = Pushes::new();
    let base = p.head();
    let held = p.git(&p.work, &["rev-parse", "HEAD:base"]);
    let new = p.commit("added", "added text");
    let sent = p.push("refs/heads/topic", &new, None);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    let list = p.read(0, "list");
    assert!(list.contains(&new), "{list}");
    assert!(!list.contains(&base) && !list.contains(&held), "{list}");
}

#[test]
fn only_the_commit_the_check_was_given_is_pushed_though_the_pack_holds_more() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    p.git(&p.work, &["checkout", "-q", "-b", "other", "main~1"]);
    let other = p.commit("unasked", "nobody was asked about this");
    let pack = p.pack_of(&[&new, &other]);
    let sent = p.push_pack("refs/heads/topic", &new, None, &pack);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    assert_eq!(p.at("refs/heads/topic"), new);
    let there = p.git_output(&p.remote, &["cat-file", "-e", &other], b"");
    assert!(!there.status.success(), "GitHub got what was not asked");
}

#[test]
fn a_broken_pack_and_one_whose_commit_or_parent_neither_it_nor_the_mirror_holds_send_nothing() {
    let mut p = Pushes::new();
    let parent = p.commit("first", "first");
    let new = p.commit("second", "second");
    let whole = p.pack_of(&[&new]);
    let tree = p.git(&p.work, &["rev-parse", "HEAD^{tree}"]);
    let objects: Vec<String> = p
        .git(&p.work, &["ls-tree", "-r", "HEAD"])
        .lines()
        .filter_map(|line| line.split_whitespace().nth(2).map(String::from))
        .collect();
    let mut without_parent: Vec<&str> = objects.iter().map(String::as_str).collect();
    without_parent.extend([new.as_str(), tree.as_str()]);
    let cases = [
        ("nothing", Vec::new()),
        ("no pack", b"not a pack at all".to_vec()),
        ("cut short", whole[..whole.len() - 30].to_vec()),
        ("another commit's", p.pack_of(&["main~2"])),
        ("without its parent", p.pack_exactly(&without_parent)),
    ];
    assert_ne!(parent, new);
    for (name, pack) in cases {
        let sent = p.push_pack("refs/heads/topic", &new, None, &pack);
        assert!(sent.reply["error"].is_string(), "{name}: {}", sent.answer);
        assert_eq!(p.at("refs/heads/topic"), "", "{name}");
        assert!(p.quarantines().is_empty(), "{name}");
        assert!(p.s.askings().is_empty(), "{name}: the check was asked");
    }
}

#[test]
fn a_pack_that_leaves_out_what_the_mirror_holds_is_still_checked_whole() {
    let mut p = Pushes::new();
    // A branch GitHub held, which the mirror fetched, and which is gone.
    p.git(&p.work, &["checkout", "-q", "-b", "deleted"]);
    let held = p.commit("once-public", "once public");
    p.publish("refs/heads/deleted");
    p.git(&p.work, &["checkout", "-q", "-b", "topic", "main"]);
    let first = p.commit("first", "first");
    assert_eq!(status(&p.push("refs/heads/topic", &first, None)), 0);
    assert!(p.mirrored(&held));
    p.git(&p.remote, &["update-ref", "-d", "refs/heads/deleted"]);
    p.git(&p.work, &["checkout", "-q", "deleted"]);
    let new = p.commit("on-top", "on top");
    let exclude = format!("^{held}");
    let pack = p.pack_of(&[&new, &exclude]);
    let sent = p.push_pack("refs/heads/again", &new, None, &pack);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    // What GitHub holds no longer is new again, whoever sent it here.
    let list = p.read(1, "list");
    assert!(list.contains(&held), "{list}");
    assert!(p.read(1, "batch").contains("once public"));
    assert_eq!(p.at("refs/heads/again"), new);
}

#[test]
fn a_new_that_is_a_tag_a_tree_or_a_file_is_an_error() {
    let mut p = Pushes::new();
    let commit = p.commit("added", "added text");
    p.git(&p.work, &["tag", "-a", "-m", "a tag's words", "v1"]);
    let tag = p.git(&p.work, &["rev-parse", "v1"]);
    let tree = p.git(&p.work, &["rev-parse", "HEAD^{tree}"]);
    let blob = p.git(&p.work, &["rev-parse", "HEAD:added"]);
    assert_ne!(tag, commit);
    for new in [tag, tree, blob] {
        let pack = p.pack_of(&[&commit, &new]);
        let sent = p.push_pack("refs/heads/topic", &new, None, &pack);
        nothing_sent(&p, &sent, "refs/heads/topic");
        assert!(p.s.askings().is_empty(), "{new}");
    }
}

/// Pushing a tag is no part of the check's design, so a lightweight one is
/// refused as an annotated one is, and no tag GitHub holds is deleted.
#[test]
fn no_tag_is_pushed_or_deleted_though_the_check_would_pass_it() {
    let mut p = Pushes::new();
    let held = p.head();
    p.publish("refs/tags/held");
    let new = p.commit("added", "added text");
    let answer = json!({"error": "the sender pushes and deletes no tag"});
    for r in ["refs/tags/v1", "refs/tags/release/v1"] {
        let sent = p.push(r, &new, None);
        assert_eq!(sent.reply, answer, "{r}");
        assert_eq!(p.at(r), "", "{r}");
    }
    let sent = p.push("refs/tags/held", &new, Some(&held));
    assert_eq!(sent.reply, answer);
    let sent = p.delete("refs/tags/held", &held);
    assert_eq!(sent.reply, answer);
    assert_eq!(p.at("refs/tags/held"), held);
    assert!(p.s.askings().is_empty(), "the check was asked");
    assert!(!p.mirror().exists(), "a mirror was made");
    // A branch may be named like a tag's place.
    let sent = p.push("refs/heads/tags/v1", &new, None);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
}

#[test]
fn the_check_runs_with_git_dir_and_the_quarantine_s_variables() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    assert_eq!(status(&p.push("refs/heads/topic", &new, None)), 0);
    let env = p.read(0, "env");
    let value = |name: &str| {
        env.lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .unwrap_or_else(|| panic!("{name}: {env}"))
            .to_string()
    };
    let mirror = p.mirror().display().to_string();
    assert_eq!(value("GIT_DIR"), mirror);
    assert!(
        value("GIT_OBJECT_DIRECTORY").starts_with(&format!("{mirror}/objects/incoming-")),
        "{env}"
    );
    assert_eq!(
        value("GIT_ALTERNATE_OBJECT_DIRECTORIES"),
        format!("{mirror}/objects")
    );
}

#[test]
fn a_lease_on_absence_and_a_stale_lease_answer_as_git_does() {
    let mut p = Pushes::new();
    let base = p.head();
    let new = p.commit("added", "added text");
    let sent = p.push("refs/heads/topic", &new, Some(""));
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    // There now, so a lease on its absence is stale.
    p.git(&p.work, &["checkout", "-q", "-b", "other", &base]);
    let other = p.commit("other", "other");
    for lease in [Some(""), Some(base.as_str())] {
        let sent = p.push("refs/heads/topic", &other, lease);
        assert_ne!(status(&sent), 0, "{}", sent.answer);
        let stderr = sent.reply["stderr"].as_str().unwrap();
        assert!(stderr.contains("stale info"), "{stderr}");
        assert_eq!(p.at("refs/heads/topic"), new);
    }
    // Without a lease git refuses what is no descendant.
    let sent = p.push("refs/heads/topic", &other, None);
    assert_ne!(status(&sent), 0, "{}", sent.answer);
    let stderr = sent.reply["stderr"].as_str().unwrap();
    assert!(stderr.contains("rejected"), "{stderr}");
    // And with the lease that holds, it replaces.
    let sent = p.push("refs/heads/topic", &other, Some(&new));
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    assert_eq!(p.at("refs/heads/topic"), other);
}

#[test]
fn a_deletion_is_checked_by_its_ref_and_leased() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    p.publish("refs/heads/topic");
    p.reads("exit 1");
    let sent = p.delete("refs/heads/topic", &new);
    assert_eq!(
        sent.reply,
        json!({"refused": "outbound-check", "message": "the project's check refused the deletion"}),
        "{}",
        sent.answer
    );
    assert_eq!(p.at("refs/heads/topic"), new);
    p.reads("exit 0");
    let sent = p.delete("refs/heads/topic", &p.head().replace(&new[..4], "0000"));
    assert_ne!(status(&sent), 0, "{}", sent.answer);
    assert_eq!(p.at("refs/heads/topic"), new);
    let sent = p.delete("refs/heads/topic", &new);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    assert_eq!(p.at("refs/heads/topic"), "");
    let last = 2;
    assert_eq!(
        p.read(last, "input"),
        format!("{new} {ZEROS} refs/heads/topic\n")
    );
    assert!(p.quarantines().is_empty());
    assert!(
        sent.journal.ends_with("delete, passed\n"),
        "{}",
        sent.journal
    );
}

#[test]
fn a_quarantine_a_dead_run_left_is_removed_by_the_next() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    assert_eq!(status(&p.push("refs/heads/topic", &new, None)), 0);
    let left = p.mirror().join("objects/incoming-1/pack");
    fs::create_dir_all(&left).unwrap();
    fs::write(left.join("tmp_pack_x"), "half a pack").unwrap();
    let next = p.commit("next", "next");
    assert_eq!(status(&p.push("refs/heads/topic", &next, None)), 0);
    assert!(p.quarantines().is_empty(), "{:?}", p.quarantines());
}

#[test]
fn the_locks_a_killed_run_left_in_the_mirror_stop_no_later_push() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    assert_eq!(status(&p.push("refs/heads/topic", &new, None)), 0);
    // What a run killed inside git's own writes leaves.
    for lock in [
        "config.lock",
        "packed-refs.lock",
        "refs/github/heads/topic.lock",
        "refs/github/heads/main.lock",
    ] {
        let lock = p.mirror().join(lock);
        fs::create_dir_all(lock.parent().unwrap()).unwrap();
        fs::write(lock, "").unwrap();
    }
    p.publish("refs/heads/main");
    let next = p.commit("next", "next");
    let sent = p.push("refs/heads/topic", &next, None);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
    assert_eq!(p.at("refs/heads/topic"), next);
}

/// A git that writes the mirror may outlive the sender that started it, and
/// holds the mirror's lock until it ends, so that no later sender takes its
/// lock files for a dead run's.
#[test]
fn a_git_that_outlives_its_sender_keeps_the_mirror_locked() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    assert_eq!(status(&p.push("refs/heads/topic", &new, None)), 0);
    let orphan = p.s.h.root.path().canonicalize().unwrap().join("orphan");
    fs::write(&orphan, "").unwrap();
    let next = p.commit("next", "next");
    let killed = p.push("refs/heads/topic", &next, None);
    assert_eq!(killed.answer, "", "the sender was not killed");
    // The orphan runs until it is released.
    let lock = fs::File::open(p.mirror().with_extension("lock")).unwrap();
    let held = lock.try_lock();
    fs::write(orphan.with_extension("release"), "").unwrap();
    assert!(
        matches!(held, Err(fs::TryLockError::WouldBlock)),
        "{held:?}"
    );
    lock.lock().unwrap();
    drop(lock);
    let sent = p.push("refs/heads/topic", &next, None);
    assert_eq!(status(&sent), 0, "{}", sent.answer);
}

/// The mirror's lock is for the programs that write it: what a check leaves
/// running holds no repository locked.
#[test]
fn the_check_is_not_handed_the_mirror_s_lock() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    let listed = p.s.asked.join("descriptors");
    p.reads(&format!("ls -l /proc/$$/fd > '{}'", listed.display()));
    assert_eq!(status(&p.push("refs/heads/topic", &new, None)), 0);
    let listed = fs::read_to_string(listed).unwrap();
    assert!(listed.contains("->"), "{listed}");
    assert!(!listed.contains(&format!("{ID}.lock")), "{listed}");
}

/// Git takes a branch's full name for a tag GitHub advertises under it, where
/// it holds one, so neither a push nor a deletion of that name is made.
#[test]
fn a_branch_name_github_advertises_as_a_tag_is_neither_pushed_nor_deleted() {
    let mut p = Pushes::new();
    let held = p.head();
    let tag = "refs/tags/refs/heads/topic";
    p.publish(tag);
    let new = p.commit("added", "added text");
    let answer = json!({"error": "the sender pushes and deletes no tag"});
    for lease in [None, Some(held.as_str())] {
        let sent = p.push("refs/heads/topic", &new, lease);
        assert_eq!(sent.reply, answer, "{}", sent.answer);
    }
    let sent = p.delete("refs/heads/topic", &held);
    assert_eq!(sent.reply, answer, "{}", sent.answer);
    assert_eq!(p.at(tag), held);
    assert_eq!(p.at("refs/heads/topic"), "");
    assert!(p.s.askings().is_empty(), "the check was asked");
    assert!(p.quarantines().is_empty(), "{:?}", p.quarantines());
}

#[test]
fn a_failed_check_sends_nothing_and_removes_the_quarantine() {
    for then in ["exit 2", "kill -KILL $$", "sleep 30"] {
        let mut p = Pushes::new();
        p.s.env
            .insert("WEFORGE_OUTBOUND_CHECK_TIMEOUT".into(), "2".into());
        let new = p.commit("added", "added text");
        p.reads(then);
        let sent = p.push("refs/heads/topic", &new, None);
        nothing_sent(&p, &sent, "refs/heads/topic");
    }
}

#[test]
fn a_push_whose_new_objects_git_cannot_list_is_not_put_to_the_check() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    fs::write(p.s.h.root.path().join("unlisted"), "").unwrap();
    let sent = p.push("refs/heads/topic", &new, None);
    nothing_sent(&p, &sent, "refs/heads/topic");
    assert!(p.s.askings().is_empty(), "the check was asked");
}

#[test]
fn a_refused_ref_s_name_is_not_in_the_journal() {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    p.reads("exit 1");
    for (kind, sent) in [
        ("push", p.push("refs/heads/a-made-up-word", &new, None)),
        ("delete", p.delete("refs/heads/a-made-up-word", &new)),
    ] {
        assert_eq!(sent.reply["refused"], "outbound-check", "{}", sent.answer);
        assert!(!sent.journal.contains("made-up"), "{}", sent.journal);
        assert!(!sent.answer.contains("made-up"), "{}", sent.answer);
        assert!(sent.journal.contains(kind), "{}", sent.journal);
    }
}

#[test]
fn every_git_call_that_reaches_github_carries_decision_9_s_options_no_redirect_and_the_sender_s_token()
 {
    let mut p = Pushes::new();
    let new = p.commit("added", "added text");
    assert_eq!(status(&p.push("refs/heads/topic", &new, None)), 0);
    assert_eq!(status(&p.delete("refs/heads/topic", &new)), 0);
    let calls: Vec<(Vec<String>, String)> = (0..)
        .map_while(|n| {
            let args = fs::read_to_string(p.reached.join(format!("{n}.args"))).ok()?;
            let token = fs::read_to_string(p.reached.join(format!("{n}.token"))).ok()?;
            Some((args.lines().map(String::from).collect(), token))
        })
        .collect();
    let verbs: Vec<&str> = calls
        .iter()
        .map(|(args, _)| args[OPTIONS.len()].as_str())
        .collect();
    assert_eq!(verbs, ["fetch", "push", "fetch", "push"]);
    for (args, token) in &calls {
        assert_eq!(args[..OPTIONS.len()], OPTIONS, "{args:?}");
        assert_eq!(token, TOKEN);
    }
}
