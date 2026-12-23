//! The minter, against the test double standing in for `gh` and the host's
//! `openssl`, with a key the test makes and throws away.
mod support;

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use support::Harness;
use weforge_method::clock::Utc;
use weforge_method::github_token::{
    PERMISSIONS, READ_PERMISSIONS, curl_config, jwt, mint_body, place_named, within,
};
use weforge_method::process::{Output, run};

/// A stand-in for an installation's token: it authenticates nowhere.
const TOKEN: &str = "ghs_not-a-real-token";
/// The stand-in for the token that reads alone.
const READ_TOKEN: &str = "ghs_not-a-real-reading-token";
const NOW: &str = "2026-11-12T00:00:00Z";
const EXPIRY: &str = "2026-11-12T01:00:00Z";

fn openssl(args: &[&str]) -> std::process::Output {
    let output = Command::new("openssl")
        .args(args)
        .output()
        .expect("openssl on PATH");
    assert!(output.status.success(), "openssl {args:?}: {output:?}");
    output
}

struct Minter {
    h: Harness,
    home: PathBuf,
    key: PathBuf,
    token_file: PathBuf,
    env: HashMap<String, String>,
}

impl Minter {
    /// A minter's home with a key and the settings of an installed App.
    fn new() -> Minter {
        let h = Harness::new();
        h.link("curl");
        h.link("gh");
        let root = h.root.path().canonicalize().unwrap();
        let home = root.join("minter");
        fs::create_dir_all(home.join("key")).unwrap();
        fs::create_dir_all(home.join("public")).unwrap();
        let key = home.join("key/app-key.pem");
        openssl(&["genrsa", "-out", key.to_str().unwrap(), "2048"]);
        fs::set_permissions(&key, fs::Permissions::from_mode(0o400)).unwrap();
        fs::create_dir(root.join("run")).unwrap();
        let mut env = h.env();
        env.insert("STUB_LOG".into(), h.log.display().to_string());
        env.insert(
            "STUB_FIXTURE".into(),
            root.join("fixtures.json").display().to_string(),
        );
        env.insert("WEFORGE_GITHUB_HOME".into(), home.display().to_string());
        env.insert("WEFORGE_NOW".into(), NOW.into());
        let mut minter = Minter {
            token_file: root.join("run/token"),
            h,
            home,
            key,
            env,
        };
        minter.settings(Some(880001));
        minter.answers(&[]);
        // The double logs the request `curl` read with the JWT taken out, so
        // that the log shows the very JWT was in it and holds none.
        let expected = jwt(
            "Iv23liSCRATCH",
            &minter.key,
            Utc::parse(NOW).unwrap(),
            &minter.own_env(),
        )
        .unwrap();
        minter.env.insert("STUB_SECRET_STDIN".into(), "1".into());
        minter.env.insert("STUB_SECRETS".into(), expected);
        minter
    }

    fn settings(&self, installation_id: Option<u64>) {
        let installation = installation_id
            .map(|id| format!("installation_id = {id}\n"))
            .unwrap_or_default();
        fs::write(
            self.home.join("public/github.toml"),
            format!(
                "client_id = \"Iv23liSCRATCH\"\n{installation}slug = \"a-weforge\"\n\
                 bot_login = \"a-weforge[bot]\"\nowner_id = 770001\nowner_login = \"a\"\n\
                 key_path = \"{}\"\ntoken_file = \"{}\"\n",
                self.key.display(),
                self.token_file.display()
            ),
        )
        .unwrap();
    }

    /// The answers of the mint's `curl`, in turn: its exit status, what it
    /// wrote and its errors.
    fn answers(&self, answers: &[(i64, &str, &str)]) {
        let answers: Vec<Value> = answers
            .iter()
            .map(|(code, stdout, stderr)| json!({"code": code, "stdout": stdout, "stderr": stderr}))
            .collect();
        let mut fixture = serde_json::Map::new();
        fixture.insert(
            serde_json::to_string(&("curl", ["-q", "--config", "-"])).unwrap(),
            json!(answers),
        );
        fs::write(
            self.env["STUB_FIXTURE"].as_str(),
            Value::Object(fixture).to_string(),
        )
        .unwrap();
    }

    fn grants(&self, token: &str) {
        let answer = json!({"token": token, "expires_at": EXPIRY});
        self.answers(&[(0, &format!("{answer}\n201"), "")]);
    }

    fn run(&self) -> Output {
        let env: HashMap<OsString, OsString> =
            self.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
        let all: Vec<i32> = (1..=255).collect();
        run(
            env!("CARGO_BIN_EXE_weforge-github-token").as_ref(),
            &[],
            &self.home,
            &env,
            &all,
        )
        .expect("the minter ran")
    }

    fn own_env(&self) -> HashMap<OsString, OsString> {
        self.env.iter().map(|(k, v)| (k.into(), v.into())).collect()
    }

    /// Neither the key, a JWT nor a token is in what was printed or in any
    /// argument of any call.
    fn assert_no_secret(&self, output: &Output) {
        let key = fs::read_to_string(&self.key).unwrap_or_default();
        let key_line = key.lines().nth(1).unwrap_or("-----BEGIN").to_string();
        let mut texts = vec![output.stdout.clone(), output.stderr.clone()];
        for call in self.h.calls() {
            texts.push(call["argv"].to_string());
        }
        for text in texts {
            // A JWT's header begins `eyJ`.
            for secret in [TOKEN, "eyJ", "PRIVATE KEY", key_line.as_str()] {
                assert!(!text.contains(secret), "a secret in {text}");
            }
        }
    }
}

fn base64url_decode(text: &str) -> Vec<u8> {
    let mut bits = 0u32;
    let mut held = 0;
    let mut out = Vec::new();
    for c in text.bytes() {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            other => panic!("not base64url: {other}"),
        };
        bits = (bits << 6) | u32::from(value);
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((bits >> held) as u8);
        }
    }
    out
}

#[test]
fn the_jwt_carries_its_three_claims_and_is_signed_by_the_key() {
    let m = Minter::new();
    let now = Utc::parse(NOW).unwrap();
    let token = jwt("Iv23liSCRATCH", &m.key, now, &m.own_env()).unwrap();
    let parts: Vec<&str> = token.split('.').collect();
    assert_eq!(parts.len(), 3);
    let read = |part: &str| -> Value { serde_json::from_slice(&base64url_decode(part)).unwrap() };
    assert_eq!(read(parts[0]), json!({"alg": "RS256", "typ": "JWT"}));
    assert_eq!(
        read(parts[1]),
        json!({"iat": now.0 - 60, "exp": now.0 + 540, "iss": "Iv23liSCRATCH"})
    );
    // Verified with the key's public half.
    let dir = m.h.root.path();
    let (public, signature, input) = (dir.join("public.pem"), dir.join("sig"), dir.join("input"));
    let path = |p: &Path| p.to_str().unwrap().to_string();
    openssl(&[
        "rsa",
        "-in",
        &path(&m.key),
        "-pubout",
        "-out",
        &path(&public),
    ]);
    fs::write(&signature, base64url_decode(parts[2])).unwrap();
    fs::write(&input, format!("{}.{}", parts[0], parts[1])).unwrap();
    openssl(&[
        "dgst",
        "-sha256",
        "-verify",
        &path(&public),
        "-signature",
        &path(&signature),
        &path(&input),
    ]);
}

#[test]
fn the_token_is_asked_for_with_the_app_s_permissions_and_no_more() {
    let expected = json!({"permissions": {
        "contents": "write", "pull_requests": "write", "issues": "write",
        "workflows": "write", "actions": "read", "statuses": "read",
        "checks": "read", "metadata": "read", "repository_creation": "write",
    }});
    let body: Value = serde_json::from_str(&mint_body(&PERMISSIONS)).unwrap();
    assert_eq!(body, expected);
    assert!(
        !PERMISSIONS
            .iter()
            .any(|(name, _)| *name == "administration")
    );

    let m = Minter::new();
    m.grants(TOKEN);
    let output = m.run();
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, format!("{EXPIRY}\n"));
    let calls = m.h.calls();
    assert_eq!(calls.len(), 1);
    // The whole request, the JWT among it, is on standard input.
    assert_eq!(calls[0]["tool"], "curl");
    assert_eq!(calls[0]["argv"], json!(["-q", "--config", "-"]));
    assert_eq!(
        calls[0]["stdin"],
        curl_config(
            "POST",
            "app/installations/880001/access_tokens",
            Some("<secret>"),
            Some(&mint_body(&PERMISSIONS)),
        )
    );
    let request = calls[0]["stdin"].as_str().unwrap();
    for line in [
        "url = \"https://api.github.com/app/installations/880001/access_tokens\"",
        "request = \"POST\"",
        "header = \"Authorization: Bearer <secret>\"",
    ] {
        assert!(
            request.lines().any(|found| found == line),
            "{line}: {request}"
        );
    }
    // No token of any kind reached the child's environment.
    assert_eq!(calls[0]["auth"]["others"], json!([]));
    assert_eq!(calls[0]["auth"]["token_matches"], false);
    m.assert_no_secret(&output);
}

#[test]
fn the_token_file_is_replaced_whole_and_the_old_one_stands_when_refused() {
    let m = Minter::new();
    m.grants("ghs_first");
    assert_eq!(m.run().status, 0);
    assert_eq!(
        fs::read_to_string(&m.token_file).unwrap(),
        format!("ghs_first\n{EXPIRY}\n")
    );
    let first = fs::metadata(&m.token_file).unwrap();
    assert_eq!(first.permissions().mode() & 0o777, 0o440);

    m.grants(TOKEN);
    assert_eq!(m.run().status, 0);
    let second = fs::metadata(&m.token_file).unwrap();
    assert_eq!(second.permissions().mode() & 0o777, 0o440);
    // Replaced by a rename, not rewritten.
    assert_ne!(first.ino(), second.ino());

    let body = json!({"message": "Bad credentials"});
    m.answers(&[(0, &format!("{body}\n401"), "")]);
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(
        output.stderr.contains("Bad credentials"),
        "{}",
        output.stderr
    );
    assert!(output.stdout.is_empty());
    assert_eq!(
        fs::read_to_string(&m.token_file).unwrap(),
        format!("{TOKEN}\n{EXPIRY}\n")
    );
    assert_eq!(
        fs::read_dir(m.token_file.parent().unwrap())
            .unwrap()
            .count(),
        1
    );
    m.assert_no_secret(&output);
}

#[test]
fn a_missing_or_unreadable_key_and_a_refusal_print_no_secret() {
    let m = Minter::new();
    let key = fs::read(&m.key).unwrap();
    fs::remove_file(&m.key).unwrap();
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(output.stderr.contains("app-key.pem"), "{}", output.stderr);
    assert!(m.h.calls().is_empty());
    m.assert_no_secret(&output);

    fs::write(&m.key, &key).unwrap();
    fs::set_permissions(&m.key, fs::Permissions::from_mode(0o000)).unwrap();
    // The superuser reads a file of any mode.
    if fs::read(&m.key).is_err() {
        let output = m.run();
        assert_eq!(output.status, 1);
        assert!(m.h.calls().is_empty());
        m.assert_no_secret(&output);
    }

    let m = Minter::new();
    // `curl` failing without an answer of GitHub's.
    m.answers(&[(7, "\n000", "curl: (7) cannot reach GitHub\n")]);
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(output.stderr.contains("cannot reach GitHub"));
    assert!(!m.token_file.exists());
    m.assert_no_secret(&output);
}

#[test]
fn no_installation_is_no_write_and_no_alarm() {
    let m = Minter::new();
    m.settings(None);
    for _ in 0..2 {
        let output = m.run();
        assert_eq!(output.status, 0, "{}", output.stderr);
        assert!(output.stdout.contains("the registration is not finished"));
        assert!(!m.token_file.exists());
        assert!(m.h.calls().is_empty());
        // And with no settings at all.
        let _ = fs::remove_file(m.home.join("public/github.toml"));
    }
}

#[test]
fn malformed_settings_are_an_alarm() {
    let m = Minter::new();
    fs::write(m.home.join("public/github.toml"), "client_id = ").unwrap();
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(output.stderr.contains("github.toml"), "{}", output.stderr);
}

/// An `openssl` that stops at the key has read none of its input, which is no
/// error of the pipe's to report. The input here is larger than a pipe holds,
/// so that writing it always finds the program gone. The stand-in needs no
/// `openssl` of the host's.
#[test]
fn an_openssl_that_reads_nothing_is_said_of_the_key() {
    let dir = tempfile::tempdir().unwrap();
    let openssl = dir.path().join("openssl");
    support::stand_in(&openssl, "#!/bin/sh\nexit 1\n");
    let key = dir.path().join("app-key.pem");
    fs::write(&key, "not a key").unwrap();
    let env = HashMap::from([(OsString::from("PATH"), dir.path().into())]);
    let error = jwt(&"x".repeat(1 << 20), &key, Utc::parse(NOW).unwrap(), &env).unwrap_err();
    assert_eq!(
        error,
        format!("openssl could not sign with the key {}", key.display())
    );
}

/// GitHub's answer to a token call: `token`, with `permissions` as its grants.
fn granted(token: &str, permissions: &Value) -> String {
    let answer = json!({"token": token, "expires_at": EXPIRY, "permissions": permissions});
    format!("{answer}\n201")
}

fn grants_of(asked: &[(&str, &str)]) -> Value {
    Value::Object(
        asked
            .iter()
            .map(|(name, level)| (name.to_string(), json!(level)))
            .collect(),
    )
}

fn read_answer() -> String {
    granted(READ_TOKEN, &grants_of(&READ_PERMISSIONS))
}

fn write_answer() -> String {
    granted(TOKEN, &grants_of(&PERMISSIONS))
}

impl Minter {
    /// A minter on a machine with a sender, and the sender's directory.
    fn with_sender() -> (Minter, PathBuf) {
        let mut m = Minter::new();
        let dir = m
            .token_file
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("send");
        fs::create_dir(&dir).unwrap();
        m.names_sender(&format!("{}\n", dir.display()));
        (m, dir)
    }

    /// Write the file that says this machine has a sender.
    fn names_sender(&mut self, text: &str) {
        let file = self.home.parent().unwrap().join("github-send");
        fs::write(&file, text).unwrap();
        self.env
            .insert("WEFORGE_GITHUB_SEND".into(), file.display().to_string());
    }

    fn both(&self) {
        self.answers(&[(0, &read_answer(), ""), (0, &write_answer(), "")]);
    }

    /// Leave a token that writes where the sessions read, as a machine that
    /// had no sender would have.
    fn old_token(&self) {
        fs::write(&self.token_file, format!("ghs_old\n{EXPIRY}\n")).unwrap();
        fs::set_permissions(&self.token_file, fs::Permissions::from_mode(0o440)).unwrap();
    }

    fn mark(&self) -> PathBuf {
        self.home.join("key/sender-required")
    }

    fn asked(&self) -> Vec<Value> {
        self.h
            .calls()
            .iter()
            .map(|call| {
                let request = call["stdin"].as_str().unwrap();
                let data = request
                    .lines()
                    .find_map(|line| line.strip_prefix("data = \""))
                    .and_then(|line| line.strip_suffix('"'))
                    .expect("a body");
                let body: Value = serde_json::from_str(&data.replace("\\\"", "\"")).unwrap();
                body["permissions"].clone()
            })
            .collect()
    }
}

fn mode(file: &Path) -> u32 {
    fs::metadata(file).unwrap().permissions().mode() & 0o777
}

#[test]
fn with_a_sender_the_sessions_token_is_asked_for_read_alone() {
    let (m, _) = Minter::with_sender();
    m.both();
    let output = m.run();
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, format!("{EXPIRY}\n"));
    assert_eq!(
        m.asked(),
        [grants_of(&READ_PERMISSIONS), grants_of(&PERMISSIONS)]
    );
    assert!(READ_PERMISSIONS.iter().all(|(_, level)| *level == "read"));
    assert_eq!(
        fs::read_to_string(&m.token_file).unwrap(),
        format!("{READ_TOKEN}\n{EXPIRY}\n")
    );
    assert_eq!(mode(&m.token_file), 0o440);
    // One JWT for both.
    let requests: Vec<String> =
        m.h.calls()
            .iter()
            .map(|call| {
                call["stdin"]
                    .as_str()
                    .unwrap()
                    .lines()
                    .find(|line| line.starts_with("header = \"Authorization"))
                    .unwrap()
                    .to_string()
            })
            .collect();
    assert_eq!(requests, ["header = \"Authorization: Bearer <secret>\""; 2]);
    m.assert_no_secret(&output);
}

#[test]
fn with_a_sender_its_token_is_asked_for_with_the_app_s_permissions_and_is_0440() {
    let (m, dir) = Minter::with_sender();
    m.both();
    let output = m.run();
    assert_eq!(output.status, 0, "{}", output.stderr);
    let file = dir.join("token");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        format!("{TOKEN}\n{EXPIRY}\n")
    );
    assert_eq!(mode(&file), 0o440);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    m.assert_no_secret(&output);
}

#[test]
fn an_answer_that_grants_a_write_or_names_no_permissions_is_not_given_to_the_sessions() {
    let mut wider = grants_of(&READ_PERMISSIONS);
    wider["contents"] = json!("write");
    let mut extra = grants_of(&READ_PERMISSIONS);
    extra["workflows"] = json!("read");
    let mut unknown = grants_of(&READ_PERMISSIONS);
    unknown["metadata"] = json!("owner");
    for permissions in [
        wider,
        extra,
        unknown,
        json!({}),
        json!([]),
        Value::Null,
        json!("read"),
    ] {
        let (m, dir) = Minter::with_sender();
        m.old_token();
        m.answers(&[
            (0, &granted(TOKEN, &permissions), ""),
            (0, &write_answer(), ""),
        ]);
        let output = m.run();
        assert_eq!(output.status, 1, "{permissions}");
        assert!(output.stdout.is_empty());
        assert!(!m.token_file.exists(), "{permissions}");
        assert!(!dir.join("token").exists(), "{permissions}");
        assert!(!m.mark().exists());
        assert_eq!(m.h.calls().len(), 1);
        m.assert_no_secret(&output);
    }
    // And the rule itself.
    let grants = |permissions: Value| json!({"permissions": permissions});
    assert!(within(
        &grants(json!({"contents": "read"})),
        &READ_PERMISSIONS
    ));
    assert!(within(&grants(json!({"contents": "read"})), &PERMISSIONS));
    assert!(within(&grants(grants_of(&PERMISSIONS)), &PERMISSIONS));
    assert!(!within(
        &grants(json!({"contents": "write"})),
        &READ_PERMISSIONS
    ));
    assert!(!within(&grants(json!({"contents": "admin"})), &PERMISSIONS));
    assert!(!within(
        &grants(json!({"administration": "read"})),
        &PERMISSIONS
    ));
    assert!(!within(&json!({}), &PERMISSIONS));
}

#[test]
fn a_run_that_fails_at_the_signing_the_call_the_answer_or_the_write_leaves_the_sessions_no_file() {
    // The signing.
    let (m, _) = Minter::with_sender();
    m.old_token();
    fs::remove_file(&m.key).unwrap();
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(!m.token_file.exists());

    // The call, and its answer's reading.
    for answer in [
        (7, "\n000", "curl: (7) cannot reach GitHub\n"),
        (0, "not JSON\n201", ""),
        (0, "{}\n201", ""),
        (0, "", ""),
    ] {
        let (m, _) = Minter::with_sender();
        m.old_token();
        m.answers(&[answer]);
        let output = m.run();
        assert_eq!(output.status, 1, "{answer:?}");
        assert!(!m.token_file.exists(), "{answer:?}");
        m.assert_no_secret(&output);
    }

    // The write: a name whose file beside it is too long to be made.
    let (mut m, _) = Minter::with_sender();
    m.token_file = m.token_file.with_file_name("t".repeat(253));
    m.settings(Some(880001));
    m.old_token();
    m.both();
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(
        output.stderr.contains("the token file"),
        "{}",
        output.stderr
    );
    assert!(!m.token_file.exists());
    assert_eq!(m.h.calls().len(), 1);

    // A registration not finished mints nothing, and leaves nothing either.
    let (m, _) = Minter::with_sender();
    m.old_token();
    m.settings(None);
    let output = m.run();
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert!(!m.token_file.exists());
    assert!(m.h.calls().is_empty());
}

#[test]
fn the_sender_s_token_is_not_written_where_its_answer_grants_what_was_not_asked() {
    let mut wider = grants_of(&PERMISSIONS);
    wider["administration"] = json!("write");
    let mut higher = grants_of(&PERMISSIONS);
    higher["checks"] = json!("write");
    for permissions in [wider, higher, json!({})] {
        let (m, dir) = Minter::with_sender();
        fs::write(dir.join("token"), "ghs_before\n").unwrap();
        m.answers(&[
            (0, &read_answer(), ""),
            (0, &granted(TOKEN, &permissions), ""),
        ]);
        let output = m.run();
        assert_eq!(output.status, 1, "{permissions}");
        assert_eq!(
            fs::read_to_string(dir.join("token")).unwrap(),
            "ghs_before\n"
        );
        assert_eq!(
            fs::read_to_string(&m.token_file).unwrap(),
            format!("{READ_TOKEN}\n{EXPIRY}\n")
        );
        assert!(!m.mark().exists());
        m.assert_no_secret(&output);
    }
}

#[test]
fn the_mark_is_left_once_both_tokens_are_written() {
    let (m, _) = Minter::with_sender();
    m.both();
    assert_eq!(m.run().status, 0);
    assert!(m.mark().is_file());
    // A run over a mark that stands is no error.
    m.both();
    let output = m.run();
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert!(m.mark().is_file());
}

#[test]
fn as_the_minter_s_account_a_place_named_by_the_environment_is_refused() {
    let env =
        |name: &str, value: &str| HashMap::from([(OsString::from(name), OsString::from(value))]);
    for name in [
        "WEFORGE_GITHUB_SETTINGS",
        "WEFORGE_GITHUB_HOME",
        "WEFORGE_GITHUB_SEND",
    ] {
        for value in ["/elsewhere", ""] {
            assert_eq!(
                place_named(Some("weforge-github"), &env(name, value)),
                Some(name)
            );
            // Where the account cannot be told, it may be the minter's.
            assert_eq!(place_named(None, &env(name, value)), Some(name));
        }
        assert_eq!(place_named(Some("someone"), &env(name, "/elsewhere")), None);
    }
    assert_eq!(
        place_named(Some("weforge-github"), &env("WEFORGE_NOW", "x")),
        None
    );
}

#[test]
fn with_the_mark_and_without_the_file_nothing_is_minted() {
    let (mut m, _) = Minter::with_sender();
    m.both();
    assert_eq!(m.run().status, 0);
    let before = fs::read(&m.token_file).unwrap();
    m.env.insert(
        "WEFORGE_GITHUB_SEND".into(),
        m.home.join("absent").display().to_string(),
    );
    let calls = m.h.calls().len();
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(
        output.stderr.contains(&m.mark().display().to_string()),
        "{}",
        output.stderr
    );
    assert!(output.stderr.contains("root removes"), "{}", output.stderr);
    assert_eq!(m.h.calls().len(), calls);
    assert_eq!(fs::read(&m.token_file).unwrap(), before);
    // Removed, the machine has no sender any more.
    fs::remove_file(m.mark()).unwrap();
    m.grants(TOKEN);
    assert_eq!(m.run().status, 0);
}

#[test]
fn a_refused_first_call_removes_the_sessions_file_and_writes_neither() {
    let (m, dir) = Minter::with_sender();
    m.old_token();
    let body = json!({"message": "Bad credentials"});
    m.answers(&[(0, &format!("{body}\n401"), ""), (0, &write_answer(), "")]);
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(
        output.stderr.contains("Bad credentials"),
        "{}",
        output.stderr
    );
    assert!(!m.token_file.exists());
    assert!(!dir.join("token").exists());
    assert!(!m.mark().exists());
    assert_eq!(m.h.calls().len(), 1);
    m.assert_no_secret(&output);
}

#[test]
fn a_refused_second_call_leaves_the_sessions_the_token_that_reads() {
    let (m, dir) = Minter::with_sender();
    let body = json!({"message": "Bad credentials"});
    m.answers(&[(0, &read_answer(), ""), (0, &format!("{body}\n422"), "")]);
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(
        output.stderr.contains("Bad credentials"),
        "{}",
        output.stderr
    );
    assert_eq!(
        fs::read_to_string(&m.token_file).unwrap(),
        format!("{READ_TOKEN}\n{EXPIRY}\n")
    );
    assert!(!dir.join("token").exists());
    assert!(!m.mark().exists());
    m.assert_no_secret(&output);
}

#[test]
fn a_sender_s_directory_that_is_missing_is_an_error_after_the_first() {
    let (m, dir) = Minter::with_sender();
    fs::remove_dir(&dir).unwrap();
    m.both();
    let output = m.run();
    assert_eq!(output.status, 1);
    assert!(
        output.stderr.contains(&dir.display().to_string()),
        "{}",
        output.stderr
    );
    assert_eq!(
        fs::read_to_string(&m.token_file).unwrap(),
        format!("{READ_TOKEN}\n{EXPIRY}\n")
    );
    assert!(!m.mark().exists());
    m.assert_no_secret(&output);
}

#[test]
fn a_file_that_names_no_directory_is_an_error_and_mints_nothing() {
    for text in ["", "\n", "relative/dir\n", "/one\n/two\n", " \n"] {
        let (mut m, _) = Minter::with_sender();
        m.names_sender(text);
        m.old_token();
        let output = m.run();
        assert_eq!(output.status, 1, "{text:?}");
        assert!(output.stderr.contains("github-send"), "{}", output.stderr);
        assert!(m.h.calls().is_empty(), "{text:?}");
        assert!(!m.token_file.exists(), "{text:?}");
    }
    // One that cannot be read: a directory in its place, and a link that
    // leads nowhere.
    let (mut m, _) = Minter::with_sender();
    let file = m.home.parent().unwrap().join("github-send");
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    m.env
        .insert("WEFORGE_GITHUB_SEND".into(), file.display().to_string());
    assert_eq!(m.run().status, 1);
    fs::remove_dir(&file).unwrap();
    std::os::unix::fs::symlink("/nonexistent/github-send", &file).unwrap();
    assert_eq!(m.run().status, 1);
    assert!(m.h.calls().is_empty());
}

#[test]
fn a_sender_s_directory_that_is_the_sessions_own_is_refused() {
    let (mut m, _) = Minter::with_sender();
    let run = m.token_file.parent().unwrap().to_path_buf();
    let link = run.parent().unwrap().join("by-another-name");
    std::os::unix::fs::symlink(&run, &link).unwrap();
    for dir in [&run, &link] {
        m.names_sender(&format!("{}\n", dir.display()));
        m.old_token();
        m.both();
        let output = m.run();
        assert_eq!(output.status, 1);
        assert!(m.h.calls().is_empty());
        assert!(!m.token_file.exists());
    }
}

#[test]
fn with_neither_file_nor_mark_one_token_is_minted_with_today_s_body() {
    let m = Minter::new();
    m.grants(TOKEN);
    assert_eq!(m.run().status, 0);
    let calls = m.h.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0]["stdin"],
        curl_config(
            "POST",
            "app/installations/880001/access_tokens",
            Some("<secret>"),
            Some(&mint_body(&PERMISSIONS)),
        )
    );
    assert_eq!(
        fs::read_to_string(&m.token_file).unwrap(),
        format!("{TOKEN}\n{EXPIRY}\n")
    );
    assert!(!m.mark().exists());
}
