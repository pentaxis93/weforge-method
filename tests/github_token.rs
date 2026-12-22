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
use weforge_method::github_token::{PERMISSIONS, curl_config, jwt, mint_body};
use weforge_method::process::{Output, run};

/// A stand-in for an installation's token: it authenticates nowhere.
const TOKEN: &str = "ghs_not-a-real-token";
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
    let body: Value = serde_json::from_str(&mint_body()).unwrap();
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
            Some(&mint_body()),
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
    fs::write(&openssl, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&openssl, fs::Permissions::from_mode(0o755)).unwrap();
    let key = dir.path().join("app-key.pem");
    fs::write(&key, "not a key").unwrap();
    let env = HashMap::from([(OsString::from("PATH"), dir.path().into())]);
    let error = jwt(&"x".repeat(1 << 20), &key, Utc::parse(NOW).unwrap(), &env).unwrap_err();
    assert_eq!(
        error,
        format!("openssl could not sign with the key {}", key.display())
    );
}
