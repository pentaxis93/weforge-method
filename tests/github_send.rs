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
