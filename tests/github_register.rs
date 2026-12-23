//! The App's registration, over a world the test answers and can stop, and
//! once over the program itself with the test double as `curl`, `gh` and
//! `openssl`. No test reaches GitHub.
mod support;

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::Harness;
use weforge_method::clock::Utc;
use weforge_method::github_register::{
    Args, Auth, Call, Places, Reply, World, encode, link, manifest, run,
};
use weforge_method::github_token::{PERMISSIONS, READ_PERMISSIONS};

/// Stand-ins: none of them authenticates anywhere. A key's header is written in
/// two parts, since the public mirror's secret scan holds on a whole one.
const CODE: &str = "not-a-real-code";
const KEY: &str = concat!(
    "-----BEGIN RSA ",
    "PRIVATE KEY-----\nnot-a-real-key\n-----END RSA ",
    "PRIVATE KEY-----\n"
);
const NEW_KEY: &str = concat!(
    "-----BEGIN RSA ",
    "PRIVATE KEY-----\nnot-a-real-new-key\n-----END RSA ",
    "PRIVATE KEY-----\n"
);
const JWT: &str = "not.a-real.jwt";
const TOKEN: &str = "ghs_not-a-real-token";
/// The stand-in for the token that reads alone.
const READ_TOKEN: &str = "ghs_not-a-real-reading-token";
const CLIENT_SECRET: &str = "not-a-real-client-secret";
const WEBHOOK_SECRET: &str = "not-a-real-webhook-secret";
const SECRETS: [&str; 8] = [
    CODE,
    "not-a-real-key",
    "not-a-real-new-key",
    JWT,
    TOKEN,
    READ_TOKEN,
    CLIENT_SECRET,
    WEBHOOK_SECRET,
];
const STATE: &str = "00ff";

fn places() -> Places {
    Places::new(Path::new("/minter"), PathBuf::from("/run/token"))
}

/// A key cut short, which nothing can sign with.
const CUT: &str = "cut short";

/// What GitHub answers the code with, for the manifest `asked`.
fn app(asked: &Value) -> Value {
    json!({
        "id": 660001, "slug": "octo-weforge", "client_id": "Iv23liSCRATCH",
        "owner": {"id": 770001, "login": "Octo"},
        "permissions": asked["default_permissions"], "events": [],
        "client_secret": CLIENT_SECRET, "webhook_secret": WEBHOOK_SECRET, "pem": KEY,
    })
}

/// One thing the registration did to a file.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Change {
    Write(PathBuf, u32),
    Rename(PathBuf, PathBuf),
    Remove(PathBuf),
}

/// What the browser and the owner give back.
#[derive(Debug, Clone)]
enum Owner {
    /// The redirect with the saved state.
    Redirect,
    /// A redirect with another state.
    WrongState,
    Types(&'static str),
}

#[derive(Default)]
struct Github {
    files: BTreeMap<PathBuf, (String, u32)>,
    changes: Vec<Change>,
    /// Stop after this many changes of files.
    stop_after: Option<usize>,
    said: Vec<String>,
    opened: Vec<String>,
    calls: Vec<(&'static str, String, Auth)>,
    owner: VecDeque<Owner>,
    keys: VecDeque<String>,
    /// The App's keys GitHub knows.
    known: Vec<String>,
    /// The manifest the App was created from, and the Apps created.
    apps: usize,
    exchanges: usize,
    /// The statuses `GET app` and the exchange answer before their usual one.
    app_fails: VecDeque<u16>,
    exchange_fails: VecDeque<u16>,
    /// A change to the App GitHub answers with.
    differs: Option<(&'static str, Value)>,
    /// How many times the installation is asked for before it is there.
    installs_after: usize,
    asked_installation: usize,
    clock: u64,
    /// The login the command is given and the App is created under, `Octo`
    /// where none is set.
    login: Option<String>,
    /// The loopback port listened on.
    held: Option<u16>,
    /// Another program holds the saved port.
    port_taken: bool,
    /// Whether the port was held as each link was opened.
    held_at_open: Vec<bool>,
    /// The exchange fails as `curl` itself does, saying the address.
    exchange_breaks: bool,
    /// The status the minting is refused with.
    mint_fails: Option<u16>,
    /// The machine has a sender.
    sender: bool,
    /// The bodies of the minting calls, and what each is to be answered with
    /// in place of the grants it asked for.
    asked: Vec<Value>,
    grants: VecDeque<(u16, Option<Value>)>,
    /// The token the list of repositories is asked with.
    listed_with: Option<String>,
}

impl Github {
    fn new() -> Github {
        Github {
            owner: VecDeque::from([Owner::Redirect]),
            keys: VecDeque::from([NEW_KEY.to_string()]),
            known: vec![KEY.to_string(), NEW_KEY.to_string()],
            ..Github::default()
        }
    }

    fn stopped(&self) -> bool {
        self.stop_after.is_some_and(|n| self.changes.len() >= n)
    }

    fn change(&mut self, change: Change) -> Result<(), String> {
        if self.stopped() {
            return Err("stopped".into());
        }
        self.changes.push(change);
        Ok(())
    }

    fn after(&self) -> Result<(), String> {
        if self.stopped() {
            return Err("stopped".into());
        }
        Ok(())
    }

    fn saved(&self) -> Value {
        serde_json::from_str(&self.files[&places().state].0).expect("a saved state")
    }

    fn file(&self, path: &Path) -> Option<&str> {
        self.files.get(path).map(|(text, _)| text.as_str())
    }

    fn settings(&self) -> &str {
        self.file(&places().settings).expect("settings")
    }

    fn run(&mut self) -> i32 {
        self.run_with(false, None)
    }

    fn login(&self) -> String {
        self.login.clone().unwrap_or_else(|| "Octo".into())
    }

    fn run_with(&mut self, replace_key: bool, name: Option<&str>) -> i32 {
        let args = Args {
            owner: self.login(),
            name: name.map(String::from),
            replace_key,
        };
        // A run is a process of its own, which holds nothing yet.
        self.held = None;
        let mut places = places();
        places.send = self.sender.then(|| PathBuf::from("/send"));
        run(self, &places, &args)
    }

    fn assert_no_secret_said(&self) {
        let said = self.said.join("\n") + &self.opened.join("\n");
        for secret in SECRETS {
            assert!(!said.contains(secret), "{secret} in {said}");
        }
        // No secret in a path or a field of a call, but the code in its own.
        for (_, path, _) in &self.calls {
            for secret in SECRETS.iter().filter(|s| **s != CODE) {
                assert!(!path.contains(secret), "{path}");
            }
        }
        for file in [&places().settings, &places().state] {
            if let Some(text) = self.file(file) {
                for secret in SECRETS {
                    assert!(!text.contains(secret), "{secret} in {}", file.display());
                }
            }
        }
    }
}

impl World for Github {
    fn random_state(&mut self) -> Result<String, String> {
        Ok(STATE.into())
    }

    fn free_port(&mut self) -> Result<u16, String> {
        self.held = Some(40_000);
        Ok(40_000)
    }

    fn hold_port(&mut self, port: u16) -> bool {
        self.held = (!self.port_taken).then_some(port);
        !self.port_taken
    }

    fn now(&mut self) -> Utc {
        Utc(1_800_000_000 + self.clock)
    }

    fn wait(&mut self, duration: Duration) {
        self.clock += duration.as_secs();
    }

    fn print(&mut self, line: &str) {
        self.said.push(line.into());
    }

    fn open_link(&mut self, link: &str) {
        self.held_at_open.push(self.held.is_some());
        self.opened.push(link.into());
    }

    fn redirect(&mut self, port: u16, expected: &str) -> Result<String, String> {
        self.after()?;
        assert_eq!(expected, self.saved()["state"].as_str().unwrap());
        let state = self.saved()["state"].as_str().unwrap().to_string();
        match self.owner.pop_front().ok_or("no one at the terminal")? {
            Owner::Redirect => Ok(format!(
                "http://127.0.0.1:{port}/?code={CODE}&state={state}"
            )),
            Owner::WrongState => Ok(format!("http://127.0.0.1:{port}/?code={CODE}&state=beef")),
            Owner::Types(word) => Ok(word.into()),
        }
    }

    fn secret(&mut self, _end: &str) -> Result<String, String> {
        self.after()?;
        self.keys.pop_front().ok_or("no key was given".into())
    }

    fn jwt(&mut self, _client_id: &str, key: &Path) -> Result<String, String> {
        let key = self.file(key).ok_or("no key")?;
        if key == CUT {
            return Err("openssl could not sign".into());
        }
        // A JWT of a key GitHub knows is told from another's.
        Ok(if self.known.iter().any(|known| known == key) {
            JWT.into()
        } else {
            "another.jwt".into()
        })
    }

    fn call(&mut self, call: &Call) -> Result<Reply, String> {
        self.after()?;
        self.calls
            .push((call.method, call.path.clone(), call.auth.clone()));
        let reply = |status: u16, body: Value| Ok(Reply { status, body });
        let signed = call.auth == Auth::Jwt(JWT.into());
        match call.path.as_str() {
            path if path.starts_with("app-manifests/") => {
                assert!(call.auth == Auth::None);
                if self.exchange_breaks {
                    return Err(format!("curl could not reach GitHub: no route to {path}"));
                }
                if let Some(status) = self.exchange_fails.pop_front() {
                    return reply(status, json!({"message": format!("Not Found: {path}")}));
                }
                self.exchanges += 1;
                self.apps += 1;
                let mut answer = app(&self.saved()["manifest"]);
                answer["owner"]["login"] = json!(self.login());
                if let Some((field, value)) = &self.differs {
                    answer[*field] = value.clone();
                }
                reply(201, answer)
            }
            "app" => match self.app_fails.pop_front() {
                Some(status) => reply(
                    status,
                    json!({"message": format!("Server Error for Bearer {JWT}")}),
                ),
                None if signed => reply(200, json!({"client_id": "Iv23liSCRATCH"})),
                None => reply(401, json!({"message": "Bad credentials"})),
            },
            "users/octo-weforge%5Bbot%5D" => {
                assert!(call.auth == Auth::None);
                reply(200, json!({"id": 990001}))
            }
            // GitHub reads a login's case either way.
            path if path.eq_ignore_ascii_case(&format!("users/{}/installation", self.login())) => {
                assert!(signed);
                self.asked_installation += 1;
                if self.asked_installation > self.installs_after {
                    reply(200, json!({"id": 880001}))
                } else {
                    reply(404, json!({"message": "Not Found"}))
                }
            }
            "app/installations/880001/access_tokens" => {
                assert!(signed);
                if let Some(status) = self.mint_fails {
                    return reply(status, json!({"message": format!("Refused {JWT}")}));
                }
                let body: Value = serde_json::from_str(call.body.as_deref().unwrap()).unwrap();
                let asked = body["permissions"].clone();
                self.asked.push(asked.clone());
                let reads = asked.as_object().unwrap().len() == READ_PERMISSIONS.len();
                assert!(reads || asked.as_object().unwrap().len() == PERMISSIONS.len());
                let (status, grants) = self.grants.pop_front().unwrap_or((201, None));
                if status != 201 {
                    return reply(status, json!({"message": format!("Refused {JWT}")}));
                }
                let token = if reads { READ_TOKEN } else { TOKEN };
                reply(
                    201,
                    json!({"token": token, "expires_at": "2026-11-12T01:00:00Z",
                           "permissions": grants.unwrap_or(asked)}),
                )
            }
            "installation/repositories" => {
                assert!(call.paginate);
                let token = if self.sender { READ_TOKEN } else { TOKEN };
                assert!(call.auth == Auth::Token(token.into()));
                self.listed_with = Some(token.into());
                reply(
                    200,
                    json!([{"repositories": [{"full_name": "Octo/one"}]},
                           {"repositories": [{"full_name": "Octo/two"}]}]),
                )
            }
            other => panic!("an unexpected call: {other}"),
        }
    }

    fn read(&mut self, path: &Path) -> Result<Option<String>, String> {
        self.after()?;
        Ok(self.file(path).map(String::from))
    }

    fn write(&mut self, path: &Path, contents: &str, mode: u32) -> Result<(), String> {
        self.change(Change::Write(path.into(), mode))?;
        self.files.insert(path.into(), (contents.into(), mode));
        Ok(())
    }

    fn rename(&mut self, from: &Path, to: &Path) -> Result<(), String> {
        self.change(Change::Rename(from.into(), to.into()))?;
        let file = self.files.remove(from).ok_or("nothing to rename")?;
        self.files.insert(to.into(), file);
        Ok(())
    }

    fn remove(&mut self, path: &Path) -> Result<(), String> {
        self.change(Change::Remove(path.into()))?;
        self.files.remove(path).ok_or("nothing to remove")?;
        Ok(())
    }
}

/// A registration that stands whole.
fn registered() -> Github {
    let mut github = Github::new();
    assert_eq!(github.run(), 0, "{:?}", github.said);
    github.changes.clear();
    github.calls.clear();
    github.said.clear();
    github.owner.clear();
    github
}

fn assert_whole(github: &Github) {
    let places = places();
    let settings = github.settings();
    for line in [
        "client_id = \"Iv23liSCRATCH\"",
        "installation_id = 880001",
        "slug = \"octo-weforge\"",
        "bot_login = \"octo-weforge[bot]\"",
        "bot_id = 990001",
        "owner_id = 770001",
        "owner_login = \"Octo\"",
        "key_path = \"/minter/key/app-key.pem\"",
        "token_file = \"/run/token\"",
    ] {
        assert!(settings.contains(line), "{line} not in {settings}");
    }
    assert_eq!(github.files[&places.settings].1, 0o644);
    assert_eq!(github.files[&places.key].1, 0o400);
    assert_eq!(github.files[&places.token_file].1, 0o440);
    assert_eq!(
        github.file(&places.token_file),
        Some(format!("{TOKEN}\n2026-11-12T01:00:00Z\n").as_str())
    );
    assert!(github.file(&places.state).is_none());
}

#[test]
fn the_manifest_names_the_app_and_its_permissions() {
    let manifest = manifest("Octo", "Octo-weforge", 40_000);
    assert_eq!(manifest["name"], "Octo-weforge");
    assert_eq!(manifest["url"], "https://weforge.build");
    assert_eq!(manifest["description"], "Octo's WeForge factory");
    assert_eq!(manifest["public"], false);
    assert_eq!(manifest["redirect_url"], "http://127.0.0.1:40000/");
    assert!(manifest.get("hook_attributes").is_none());
    assert!(manifest.get("default_events").is_none());
    let permissions: BTreeMap<String, String> =
        serde_json::from_value(manifest["default_permissions"].clone()).unwrap();
    let expected: BTreeMap<String, String> = PERMISSIONS
        .iter()
        .map(|(name, level)| (name.to_string(), level.to_string()))
        .collect();
    assert_eq!(permissions, expected);
    assert!(!permissions.contains_key("administration"));

    let mut github = Github::new();
    assert_eq!(github.run_with(false, Some("another-name")), 0);
    let posted = &github.opened[0];
    assert!(
        posted.contains("%22name%22%3A%22another-name%22"),
        "{posted}"
    );

    // A name over 34 characters is refused before anything is written.
    let mut github = Github::new();
    assert_eq!(github.run_with(false, Some(&"a".repeat(35))), 1);
    assert!(github.changes.is_empty() && github.calls.is_empty());
    assert_eq!(Github::new().run_with(false, Some(&"a".repeat(34))), 0);
}

#[test]
fn the_link_carries_the_manifest_and_the_state_in_its_fragment() {
    assert_eq!(
        link(r#"{"name":"a-weforge"}"#, "00ff"),
        "https://weforge.build/github-app/#manifest=%7B%22name%22%3A%22a-weforge%22%7D&state=00ff"
    );
    assert_eq!(encode("a b'~é"), "a%20b'~%C3%A9");
    let github = registered_from_the_start();
    let saved_manifest = manifest("Octo", "Octo-weforge", 40_000);
    assert_eq!(github.opened, [link(&saved_manifest.to_string(), STATE)]);
    assert!(github.said.contains(&github.opened[0]));
}

fn registered_from_the_start() -> Github {
    let mut github = Github::new();
    assert_eq!(github.run(), 0, "{:?}", github.said);
    github
}

#[test]
fn a_wrong_state_is_refused() {
    let mut github = Github::new();
    github.owner = VecDeque::from([Owner::WrongState]);
    assert_eq!(github.run(), 1);
    assert_eq!(github.exchanges, 0);
    assert!(github.file(&places().settings).is_none());
    assert!(github.file(&places().key).is_none());
}

#[test]
fn the_code_is_exchanged_once_from_the_redirect_or_a_pasted_address() {
    let github = registered_from_the_start();
    assert_eq!(github.exchanges, 1);
    let exchanged: Vec<&String> = github
        .calls
        .iter()
        .filter(|(_, path, _)| path.starts_with("app-manifests/"))
        .map(|(_, path, _)| path)
        .collect();
    assert_eq!(exchanged, [&format!("app-manifests/{CODE}/conversions")]);

    // Pasted, as `Owner::Types`, the address is read the same way.
    let mut github = Github::new();
    github.owner = VecDeque::from([Owner::Types(
        "http://127.0.0.1:40000/?code=not-a-real-code&state=00ff",
    )]);
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert_eq!(github.exchanges, 1);
    assert_whole(&github);
}

#[test]
fn an_app_that_differs_from_the_manifest_writes_nothing() {
    let mut wider = manifest("Octo", "Octo-weforge", 40_000)["default_permissions"].clone();
    wider["administration"] = json!("write");
    for (field, value) in [
        ("permissions", wider),
        ("events", json!(["push"])),
        ("redirect_url", json!("https://example.com/")),
        ("public", json!(true)),
    ] {
        let mut github = Github::new();
        github.differs = Some((field, value));
        assert_eq!(github.run(), 1);
        let said = github.said.join("\n");
        assert!(said.contains(field), "{said}");
        assert!(said.contains("https://github.com/settings/apps/octo-weforge"));
        assert!(github.file(&places().settings).is_none());
        assert!(github.file(&places().key).is_none());
        github.assert_no_secret_said();
    }
}

#[test]
fn the_writes_are_the_state_the_settings_the_key_and_their_modes() {
    let github = registered_from_the_start();
    let p = places();
    let new = |path: &Path| PathBuf::from(format!("{}.new", path.display()));
    let replaced = |path: &Path, mode: u32| {
        [
            Change::Write(new(path), mode),
            Change::Rename(new(path), path.to_path_buf()),
        ]
    };
    let mut expected = vec![Change::Write(p.state.clone(), 0o600)];
    expected.extend(replaced(&p.settings, 0o644));
    expected.extend(replaced(&p.key, 0o400));
    expected.push(Change::Remove(p.state.clone()));
    // The bot, then the installation.
    expected.extend(replaced(&p.settings, 0o644));
    expected.extend(replaced(&p.settings, 0o644));
    expected.extend(replaced(&p.token_file, 0o440));
    assert_eq!(github.changes, expected);
    assert_whole(&github);
    let said = github.said.join("\n");
    assert!(said.contains("Octo/one") && said.contains("Octo/two"));
    assert!(said.contains("https://github.com/apps/octo-weforge/installations/new"));
    github.assert_no_secret_said();
}

#[test]
fn a_run_stopped_after_each_write_goes_on_when_run_again() {
    let writes = registered_from_the_start().changes.len();
    for n in 1..=writes {
        let mut github = Github::new();
        github.stop_after = Some(n);
        // Stopped, or finished with its last write.
        github.run();
        assert_eq!(github.changes.len(), n);
        github.stop_after = None;
        github.owner = VecDeque::from([Owner::Redirect]);
        assert_eq!(github.run(), 0, "after write {n}: {:?}", github.said);
        assert_eq!((github.exchanges, github.apps), (1, 1), "after write {n}");
        assert_whole(&github);
        // Stopped between the settings and the key, the key GitHub gave is
        // gone; once it is on disk, it is the one taken.
        let key = if n == 2 || n == 3 { NEW_KEY } else { KEY };
        assert_eq!(
            github.file(&places().key),
            Some(key),
            "after write {n}: {:?}",
            github.said
        );
        github.assert_no_secret_said();
    }
}

#[test]
fn a_spent_code_begins_again_with_the_owner_told_to_delete_the_app() {
    for typed in [false, true] {
        let mut github = Github::new();
        // Stopped with the state saved.
        github.stop_after = Some(1);
        github.run();
        github.stop_after = None;
        if typed {
            github.owner = VecDeque::from([Owner::Types("new"), Owner::Redirect]);
        } else {
            github.exchange_fails = VecDeque::from([404]);
            github.owner = VecDeque::from([Owner::Redirect, Owner::Redirect]);
        }
        github.said.clear();
        assert_eq!(github.run(), 0, "{:?}", github.said);
        let said = github.said.join("\n");
        assert!(said.contains("delete it there"), "{said}");
        assert_whole(&github);
    }
}

#[test]
fn settings_without_a_key_take_a_new_one_and_keep_the_app() {
    let mut github = registered();
    github.files.remove(&places().key);
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert_eq!(github.file(&places().key), Some(NEW_KEY));
    assert_eq!((github.exchanges, github.apps), (1, 1));
    let said = github.said.join("\n");
    assert!(said.contains("https://github.com/settings/apps/octo-weforge"));
    github.assert_no_secret_said();

    // A key that is not the App's, and one asked to be replaced.
    for (replace, key) in [(false, "stale"), (true, KEY)] {
        let mut github = registered();
        github.files.insert(places().key, (key.into(), 0o400));
        assert_eq!(github.run_with(replace, None), 0, "{:?}", github.said);
        assert_eq!(github.file(&places().key), Some(NEW_KEY));
    }

    // A key GitHub does not know leaves the old one in place.
    let mut github = registered();
    github.keys = VecDeque::from(["another key".to_string()]);
    assert_eq!(github.run_with(true, None), 1);
    assert_eq!(github.file(&places().key), Some(KEY));
    assert!(
        github
            .files
            .keys()
            .all(|p| !p.to_string_lossy().ends_with(".new"))
    );
}

#[test]
fn a_failure_of_github_s_own_changes_no_key() {
    let mut github = registered();
    github.app_fails = VecDeque::from([502]);
    assert_eq!(github.run(), 1);
    assert_eq!(github.file(&places().key), Some(KEY));
    assert!(github.changes.is_empty());
    assert!(github.said.join("\n").contains("Nothing was changed"));
    github.assert_no_secret_said();
}

#[test]
fn a_new_key_left_beside_is_taken_up_only_where_it_is_the_app_s() {
    let new = PathBuf::from(format!("{}.new", places().key.display()));
    let left = |text: &str| {
        let mut github = registered();
        github.files.remove(&places().key);
        github.files.insert(new.clone(), (text.into(), 0o400));
        github
    };

    let mut github = left(KEY);
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert_eq!(github.file(&places().key), Some(KEY));
    assert!(github.file(&new).is_none());

    // Another's, and one cut short, make way for a new key.
    for text in ["stale", CUT] {
        let mut github = left(text);
        assert_eq!(github.run(), 0, "{text}: {:?}", github.said);
        assert_eq!(github.file(&places().key), Some(NEW_KEY));
        assert!(github.file(&new).is_none());
    }

    // GitHub's own failure says nothing of the key, which stays where it is.
    let mut github = left(KEY);
    github.app_fails = VecDeque::from([502]);
    assert_eq!(github.run(), 1);
    assert!(github.changes.is_empty());
    assert_eq!(github.file(&new), Some(KEY));

    // Asked for another key, the one left is not taken.
    let mut github = left(KEY);
    assert_eq!(github.run_with(true, None), 0, "{:?}", github.said);
    assert_eq!(github.file(&places().key), Some(NEW_KEY));
}

#[test]
fn no_failure_says_the_code_or_the_jwt() {
    // The exchange refused, and `curl` itself failing on it.
    let mut refused = Github::new();
    refused.exchange_fails = VecDeque::from([500]);
    let mut broken = Github::new();
    broken.exchange_breaks = true;
    // The minting refused.
    let mut unminted = Github::new();
    unminted.mint_fails = Some(401);
    for mut github in [refused, broken, unminted] {
        assert_eq!(github.run(), 1);
        let said = github.said.join("\n");
        assert!(said.contains("<secret>"), "{said}");
        github.assert_no_secret_said();
    }
}

/// The port is taken before the link that names it is shown, so that no other
/// program can take it and receive the code.
#[test]
fn the_port_is_held_before_the_link_is_shown() {
    let github = registered_from_the_start();
    assert_eq!(github.held_at_open, [true]);
    let mut github = Github::new();
    github.stop_after = Some(1);
    github.run();
    github.stop_after = None;
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert_eq!(github.held_at_open.last(), Some(&true));
}

#[test]
fn a_saved_port_another_program_holds_shows_no_link() {
    let stopped = || {
        let mut github = Github::new();
        github.stop_after = Some(1);
        github.run();
        github.stop_after = None;
        github.port_taken = true;
        github.said.clear();
        github.opened.clear();
        github
    };
    let link = |github: &Github| {
        link(
            &github.saved()["manifest"].to_string(),
            github.saved()["state"].as_str().unwrap(),
        )
    };

    // The address of an App already created is still taken.
    let mut github = stopped();
    let unshown = link(&github);
    github.owner = VecDeque::from([Owner::Types(
        "http://127.0.0.1:40000/?code=not-a-real-code&state=00ff",
    )]);
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert!(github.opened.is_empty());
    assert!(!github.said.contains(&unshown), "{:?}", github.said);
    assert!(github.said.join("\n").contains("Another program"));
    assert_whole(&github);

    // `new` begins again on a free port, whose link is shown.
    let mut github = stopped();
    github.owner = VecDeque::from([Owner::Types("new"), Owner::Redirect]);
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert_eq!(github.opened.len(), 1);
    assert_eq!(github.held_at_open.last(), Some(&true));
}

/// Whoever can send this run an address could send one for an App of their
/// own, whose keys they can make.
#[test]
fn an_app_of_another_account_writes_nothing() {
    let mut github = Github::new();
    github.differs = Some(("owner", json!({"id": 660002, "login": "Mallory"})));
    assert_eq!(github.run(), 1);
    let said = github.said.join("\n");
    assert!(said.contains("Mallory, not Octo"), "{said}");
    assert!(github.file(&places().settings).is_none());
    assert!(github.file(&places().key).is_none());
    github.assert_no_secret_said();

    // A login's case is GitHub's to say.
    let mut github = Github::new();
    github.login = Some("octo".into());
    github.differs = Some(("owner", json!({"id": 770001, "login": "Octo"})));
    assert_eq!(github.run(), 0, "{:?}", github.said);
}

/// The name is for making an App, which a run over one already made does not.
#[test]
fn a_long_login_resumes_and_replaces_its_key_without_a_name() {
    let mut github = Github::new();
    github.login = Some("a".repeat(30));
    github.installs_after = usize::MAX;
    assert_eq!(github.run_with(false, Some("short")), 1);
    github.installs_after = 0;
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert_eq!(github.run_with(true, None), 0, "{:?}", github.said);
    assert_eq!(github.file(&places().key), Some(NEW_KEY));

    // Nor does a saved state's link need one.
    let mut github = Github::new();
    github.login = Some("a".repeat(30));
    github.stop_after = Some(1);
    github.run_with(false, Some("short"));
    github.stop_after = None;
    assert_eq!(github.run(), 0, "{:?}", github.said);
}

#[test]
fn the_wait_for_the_installation_ends_and_a_second_run_finds_it() {
    let mut github = Github::new();
    github.installs_after = usize::MAX;
    assert_eq!(github.run(), 1);
    assert_eq!(github.clock, 600);
    assert_eq!(github.asked_installation, 121);
    let said = github.said.join("\n");
    assert!(said.contains("Run this again"), "{said}");
    assert!(!github.settings().contains("installation_id"));

    github.installs_after = 0;
    github.asked_installation = 0;
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert_eq!(github.exchanges, 1);
    assert_whole(&github);
}

#[test]
fn a_complete_registration_changes_nothing_but_the_token() {
    let mut github = registered();
    let before = github.files.clone();
    assert_eq!(github.run(), 0);
    assert_eq!(github.files, before);
    assert!(github.said.join("\n").contains("Octo/one"));
    // The token is the one thing written.
    assert!(github.changes.iter().all(|change| match change {
        Change::Write(path, _) => path.to_string_lossy().starts_with("/run/"),
        Change::Rename(_, to) => to == &places().token_file,
        Change::Remove(_) => false,
    }));
}

#[test]
fn a_key_without_settings_is_an_error_that_changes_nothing() {
    let mut github = Github::new();
    github.files.insert(places().key, (KEY.into(), 0o400));
    assert_eq!(github.run(), 1);
    let said = github.said.join("\n");
    assert!(said.contains("/minter/key/app-key.pem"), "{said}");
    assert!(said.contains("/minter/public/github.toml"), "{said}");
    assert!(github.changes.is_empty() && github.calls.is_empty());
}

fn token_lines(token: &str) -> String {
    format!("{token}\n2026-11-12T01:00:00Z\n")
}

fn sender_token() -> PathBuf {
    PathBuf::from("/send/token")
}

fn grants_of(asked: &[(&str, &str)]) -> Value {
    Value::Object(
        asked
            .iter()
            .map(|(name, level)| (name.to_string(), json!(level)))
            .collect(),
    )
}

/// A registration that stands whole on a machine with a sender that was added
/// after it, so that the sessions still have the token that writes.
fn sender_added() -> Github {
    let mut github = registered();
    github.sender = true;
    github.asked.clear();
    github.listed_with = None;
    github
}

#[test]
fn with_a_sender_the_registration_leaves_two_tokens_and_lists_with_the_one_that_reads() {
    let mut github = Github::new();
    github.sender = true;
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert_eq!(
        github.asked,
        [grants_of(&READ_PERMISSIONS), grants_of(&PERMISSIONS)]
    );
    assert_eq!(
        github.file(&places().token_file),
        Some(token_lines(READ_TOKEN).as_str())
    );
    assert_eq!(
        github.file(&sender_token()),
        Some(token_lines(TOKEN).as_str())
    );
    assert_eq!(github.files[&places().token_file].1, 0o440);
    assert_eq!(github.files[&sender_token()].1, 0o440);
    assert_eq!(github.listed_with.as_deref(), Some(READ_TOKEN));
    assert!(github.file(&places().mark).is_some());
    let said = github.said.join("\n");
    assert!(said.contains("Octo/one"), "{said}");
    github.assert_no_secret_said();
    // Run again over the mark, which is written once.
    github.changes.clear();
    assert_eq!(github.run(), 0, "{:?}", github.said);
    assert!(
        github
            .changes
            .iter()
            .all(|change| !matches!(change, Change::Write(path, _) if *path == places().mark))
    );
}

#[test]
fn with_a_sender_a_registration_whose_first_call_fails_leaves_the_sessions_no_file() {
    let mut wider = grants_of(&READ_PERMISSIONS);
    wider["contents"] = json!("write");
    for grant in [(401, None), (201, Some(wider)), (201, Some(json!({})))] {
        let mut github = sender_added();
        github.grants = VecDeque::from([grant.clone()]);
        assert_eq!(github.run(), 1, "{grant:?}");
        assert!(github.file(&places().token_file).is_none(), "{grant:?}");
        assert!(github.file(&sender_token()).is_none());
        assert!(github.file(&places().mark).is_none());
        assert_eq!(github.asked.len(), 1);
        assert!(github.listed_with.is_none());
        github.assert_no_secret_said();
    }
    // A key that cannot sign for the mint, and a call that does not return.
    let mut github = sender_added();
    github.mint_fails = Some(500);
    assert_eq!(github.run(), 1);
    assert!(github.file(&places().token_file).is_none());
}

#[test]
fn with_a_sender_a_registration_whose_second_call_fails_leaves_the_sender_s_file() {
    let mut wider = grants_of(&PERMISSIONS);
    wider["administration"] = json!("write");
    for grant in [(422, None), (201, Some(wider)), (201, Some(json!({})))] {
        let mut github = sender_added();
        github
            .files
            .insert(sender_token(), ("ghs_before\n".into(), 0o440));
        github.grants = VecDeque::from([(201, None), grant.clone()]);
        assert_eq!(github.run(), 1, "{grant:?}");
        assert_eq!(github.file(&sender_token()), Some("ghs_before\n"));
        assert_eq!(
            github.file(&places().token_file),
            Some(token_lines(READ_TOKEN).as_str())
        );
        assert!(github.file(&places().mark).is_none());
        github.assert_no_secret_said();
    }
}

#[test]
fn with_the_mark_and_without_the_sender_the_registration_mints_nothing() {
    let mut github = sender_added();
    assert_eq!(github.run(), 0, "{:?}", github.said);
    github.sender = false;
    github.said.clear();
    github.changes.clear();
    github.calls.clear();
    assert_eq!(github.run(), 1);
    assert!(github.changes.is_empty() && github.calls.is_empty());
    let said = github.said.join("\n");
    assert!(said.contains("/minter/key/sender-required"), "{said}");
    assert!(said.contains("root removes"), "{said}");
}

#[test]
fn without_a_sender_the_registration_makes_one_call_with_today_s_permissions() {
    let github = registered_from_the_start();
    assert_eq!(github.asked, [grants_of(&PERMISSIONS)]);
    assert!(github.file(&places().mark).is_none());
}

#[test]
fn with_a_sender_whose_directory_is_the_sessions_own_nothing_is_minted() {
    let mut github = sender_added();
    let mut places = places();
    places.send = Some(PathBuf::from("/run"));
    let args = Args {
        owner: "Octo".into(),
        name: None,
        replace_key: false,
    };
    assert_eq!(run(&mut github, &places, &args), 1);
    assert!(github.asked.is_empty());
    assert!(github.file(&places.token_file).is_none());
}

/// Run the program at a terminal with `env`: its exit status and what it said.
fn at_terminal(env: &HashMap<String, String>) -> (Option<i32>, String) {
    let (master, slave) = terminal();
    let stdio = || Stdio::from(slave.try_clone().unwrap());
    let mut child = Command::new(env!("CARGO_BIN_EXE_weforge-github-register"))
        .arg("Octo")
        .env_clear()
        .envs(env)
        .stdin(stdio())
        .stdout(stdio())
        .stderr(stdio())
        .spawn()
        .expect("the registration ran");
    drop(slave);
    let mut said = Vec::new();
    let mut reading = master.try_clone().unwrap();
    let reader = thread::spawn(move || {
        let mut chunk = [0; 1024];
        while let Ok(n) = reading.read(&mut chunk) {
            if n == 0 {
                break;
            }
            said.extend_from_slice(&chunk[..n]);
        }
        String::from_utf8_lossy(&said).into_owned()
    });
    let status = child.wait().unwrap();
    (status.code(), reader.join().unwrap())
}

/// A declaration that cannot be read may name a sender, so the sessions are
/// left no token that may write, and the run fails.
#[test]
fn the_program_takes_the_sessions_token_away_where_the_declaration_cannot_be_read() {
    let h = Harness::new();
    let root = h.root.path().canonicalize().unwrap();
    let home = root.join("minter");
    fs::create_dir_all(home.join("run")).unwrap();
    fs::write(home.join("run/token"), token_lines(TOKEN)).unwrap();
    let declared = root.join("github-send");
    fs::write(&declared, "not an absolute path\n").unwrap();
    let mut env = h.env();
    env.insert("WEFORGE_GITHUB_HOME".into(), home.display().to_string());
    env.insert("WEFORGE_GITHUB_SEND".into(), declared.display().to_string());
    let (status, said) = at_terminal(&env);
    assert_eq!(status, Some(1), "{said}");
    assert!(said.contains("github-send"), "{said}");
    assert!(!home.join("run/token").exists(), "{said}");
    assert!(!said.contains(TOKEN), "{said}");
}

/// The program reads the sender's directory from the file the variable names,
/// as the minter does.
#[test]
fn the_program_leaves_two_tokens_where_the_machine_has_a_sender() {
    let h = Harness::new();
    for tool in ["curl", "gh", "openssl"] {
        h.link(tool);
    }
    let root = h.root.path().canonicalize().unwrap();
    let home = root.join("minter");
    for dir in ["key", "public", "run", "send"] {
        fs::create_dir_all(home.join(dir)).unwrap();
    }
    let key = home.join("key/app-key.pem");
    fs::write(&key, KEY).unwrap();
    fs::write(
        home.join("public/github.toml"),
        format!(
            "client_id = \"Iv23liSCRATCH\"\ninstallation_id = 880001\nslug = \"octo-weforge\"\n\
             bot_login = \"octo-weforge[bot]\"\nbot_id = 990001\nowner_id = 770001\n\
             owner_login = \"Octo\"\nkey_path = \"{}\"\ntoken_file = \"{}\"\n",
            key.display(),
            home.join("run/token").display()
        ),
    )
    .unwrap();
    let granted = |token: &str, asked: &[(&str, &str)]| {
        let answer = json!({"token": token, "expires_at": "2026-11-12T01:00:00Z",
                            "permissions": grants_of(asked)});
        json!({"stdout": format!("{answer}\n201")})
    };
    let mut fixture = serde_json::Map::new();
    let mut answer = |key: (&str, Value), answers: Vec<Value>| {
        fixture.insert(serde_json::to_string(&key).unwrap(), Value::Array(answers));
    };
    // The App's own word on the key, then the two tokens.
    answer(
        ("curl", json!(["-q", "--config", "-"])),
        vec![
            json!({"stdout": "{\"client_id\": \"Iv23liSCRATCH\"}\n200"}),
            granted(READ_TOKEN, &READ_PERMISSIONS),
            granted(TOKEN, &PERMISSIONS),
        ],
    );
    answer(
        (
            "openssl",
            json!(["dgst", "-sha256", "-sign", key.display().to_string()]),
        ),
        vec![json!({"stdout": "signature"}); 2],
    );
    answer(
        (
            "gh",
            json!([
                "api",
                "-X",
                "GET",
                "installation/repositories",
                "--paginate",
                "--slurp"
            ]),
        ),
        vec![json!({"stdout": "[{\"repositories\": [{\"full_name\": \"Octo/one\"}]}]"})],
    );
    let fixtures = root.join("fixtures.json");
    fs::write(&fixtures, Value::Object(fixture).to_string()).unwrap();
    let sender = root.join("github-send");
    fs::write(&sender, format!("{}\n", home.join("send").display())).unwrap();

    let mut env = h.env();
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    env.insert("STUB_FIXTURE".into(), fixtures.display().to_string());
    env.insert("STUB_TOKEN".into(), READ_TOKEN.into());
    env.insert("WEFORGE_GITHUB_HOME".into(), home.display().to_string());
    env.insert("WEFORGE_GITHUB_SEND".into(), sender.display().to_string());
    let (status, said) = at_terminal(&env);
    assert_eq!(status, Some(0), "{said}");
    assert_eq!(
        fs::read_to_string(home.join("run/token")).unwrap(),
        token_lines(READ_TOKEN)
    );
    assert_eq!(
        fs::read_to_string(home.join("send/token")).unwrap(),
        token_lines(TOKEN)
    );
    assert!(home.join("key/sender-required").is_file());
    let listed = h
        .calls()
        .into_iter()
        .find(|call| call["tool"] == "gh")
        .expect("the list");
    assert_eq!(listed["auth"]["token_matches"], true);
    for secret in SECRETS {
        assert!(!said.contains(secret), "{secret} in {said}");
    }
}

/// A terminal: its two ends.
fn terminal() -> (fs::File, OwnedFd) {
    let (mut master, mut slave) = (0, 0);
    // SAFETY: openpty fills the two descriptors it is given.
    let status = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    assert_eq!(status, 0, "openpty");
    // SAFETY: both are open descriptors that nothing else owns.
    unsafe { (fs::File::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) }
}

#[test]
fn the_program_takes_the_redirect_over_the_loopback_and_holds_its_secrets() {
    let h = Harness::new();
    // `xdg-open` is linked so that no browser is opened; the double refuses it.
    for tool in ["curl", "gh", "openssl", "xdg-open"] {
        h.link(tool);
    }
    let root = h.root.path().canonicalize().unwrap();
    let home = root.join("minter");
    for dir in ["key", "public", "run"] {
        fs::create_dir_all(home.join(dir)).unwrap();
    }
    let key = home.join("key/app-key.pem");
    let new_key = home.join("key/app-key.pem.new");
    let owner_app = |permissions: Value| {
        let mut answer = app(&json!({"default_permissions": permissions}));
        answer["pem"] = json!(KEY);
        format!("{answer}\n201")
    };
    let permissions = manifest("Octo", "Octo-weforge", 1)["default_permissions"].clone();
    let sign = |path: &Path| {
        (
            "openssl",
            json!(["dgst", "-sha256", "-sign", path.display().to_string()]),
        )
    };
    let api = |args: &[&str]| ("gh", json!(args));
    let mut fixture = serde_json::Map::new();
    let mut answer = |key: (&str, Value), answers: Vec<Value>| {
        fixture.insert(serde_json::to_string(&key).unwrap(), Value::Array(answers));
    };
    let minted = json!({"token": TOKEN, "expires_at": "2026-11-12T01:00:00Z"});
    // The exchange, the bot, the installation and the token, in turn.
    answer(
        ("curl", json!(["-q", "--config", "-"])),
        vec![
            json!({"stdout": owner_app(permissions)}),
            json!({"stdout": "{\"id\": 990001}\n200"}),
            json!({"stdout": "{\"id\": 880001}\n200"}),
            json!({"stdout": format!("{minted}\n201")}),
        ],
    );
    answer(sign(&key), vec![json!({"stdout": "signature"}); 4]);
    answer(sign(&new_key), Vec::new());
    answer(
        api(&[
            "api",
            "-X",
            "GET",
            "installation/repositories",
            "--paginate",
            "--slurp",
        ]),
        vec![json!({"stdout": "[{\"repositories\": [{\"full_name\": \"Octo/one\"}]}]"})],
    );
    let fixtures = root.join("fixtures.json");
    fs::write(&fixtures, Value::Object(fixture).to_string()).unwrap();

    let mut env = h.env();
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    env.insert("STUB_FIXTURE".into(), fixtures.display().to_string());
    env.insert("STUB_SECRET_STDIN".into(), "1".into());
    env.insert("STUB_SECRETS".into(), CODE.into());
    env.insert("WEFORGE_GITHUB_HOME".into(), home.display().to_string());
    let (master, slave) = terminal();
    let stdio = || Stdio::from(slave.try_clone().unwrap());
    let mut child = Command::new(env!("CARGO_BIN_EXE_weforge-github-register"))
        .arg("Octo")
        .env_clear()
        .envs(&env)
        .stdin(stdio())
        .stdout(stdio())
        .stderr(stdio())
        .spawn()
        .expect("the registration ran");
    drop(slave);
    let (sender, receiver) = mpsc::channel();
    let mut reading = master.try_clone().unwrap();
    thread::spawn(move || {
        let mut chunk = [0; 1024];
        while let Ok(n) = reading.read(&mut chunk) {
            if n == 0 || sender.send(chunk[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    let mut said = String::new();
    let deadline = Instant::now() + Duration::from_secs(60);
    let until = |said: &mut String, wanted: &str| {
        while !said.contains(wanted) {
            let left = deadline.saturating_duration_since(Instant::now());
            let chunk = receiver
                .recv_timeout(left)
                .unwrap_or_else(|_| panic!("no {wanted:?} in {said}"));
            said.push_str(&String::from_utf8_lossy(&chunk));
        }
    };
    until(&mut said, "Address:");
    let saved: Value =
        serde_json::from_str(&fs::read_to_string(home.join("key/registration.json")).unwrap())
            .unwrap();
    let port = saved["port"].as_u64().unwrap() as u16;
    let state = saved["state"].as_str().unwrap();
    assert_eq!(state.len(), 64);
    // Every user can read a process's command line, so the browser is given a
    // page of the minter's own, which holds the link.
    let page_of_link = home.join("key/registration.html");
    let forward = fs::read_to_string(&page_of_link).expect("the page of the link");
    assert!(forward.contains(state), "{forward}");
    let meta = fs::metadata(&page_of_link).unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    // A request that does not carry this run's state is no redirect of it.
    for query in ["code=x", "code=x&state=beef"] {
        let mut probe = TcpStream::connect(("127.0.0.1", port)).expect("the listener");
        write!(probe, "GET /?{query} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        let mut page = String::new();
        probe.read_to_string(&mut page).unwrap();
        assert!(page.starts_with("HTTP/1.1 404"), "{query}: {page}");
    }
    let mut browser = TcpStream::connect(("127.0.0.1", port)).expect("the listener");
    write!(
        browser,
        "GET /?code={CODE}&state={state} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"
    )
    .unwrap();
    let mut page = String::new();
    browser.read_to_string(&mut page).unwrap();
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    until(&mut said, "Octo/one");
    assert_eq!(child.wait().unwrap().code(), Some(0), "{said}");

    assert_eq!(fs::read_to_string(&key).unwrap(), KEY);
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&key), 0o400);
    assert_eq!(mode(&home.join("public/github.toml")), 0o644);
    assert_eq!(mode(&home.join("run/token")), 0o440);
    let log = fs::read_to_string(&h.log).unwrap();
    for secret in SECRETS {
        assert!(!said.contains(secret), "{secret} in {said}");
        for call in h.calls() {
            assert!(!call["argv"].to_string().contains(secret), "{call}");
        }
    }
    assert!(!log.contains(CODE), "the double logged the code");
    // `xdg-open` is started without being waited for.
    let opened = loop {
        let calls = h.calls();
        if let Some(call) = calls.into_iter().find(|call| call["tool"] == "xdg-open") {
            break call;
        }
        assert!(Instant::now() < deadline, "no xdg-open");
        thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(opened["argv"], json!([page_of_link.display().to_string()]));
    for call in h.calls() {
        assert!(!call["argv"].to_string().contains(state), "{call}");
    }
    assert!(!page_of_link.exists(), "the page of the link stayed");
    // The binary signs real JWTs, whose header begins `eyJ`.
    assert!(!said.contains("eyJ"), "a JWT in {said}");
    for call in h.calls() {
        assert!(!call["argv"].to_string().contains("eyJ"), "{call}");
    }
    // Every call with the JWT is curl's, its header on standard input, and
    // gh's one call is the installation token's.
    let bearing: Vec<bool> = h
        .calls()
        .iter()
        .filter(|call| call["tool"] == "curl")
        .map(|call| {
            let request = call["stdin"].as_str().unwrap();
            request.contains("header = \"Authorization: Bearer eyJ")
        })
        .collect();
    assert_eq!(bearing, [false, false, true, true]);
    let gh: Vec<Value> = h
        .calls()
        .iter()
        .filter(|call| call["tool"] == "gh")
        .map(|call| call["argv"][3].clone())
        .collect();
    assert_eq!(gh, [json!("installation/repositories")]);
}

#[test]
fn the_program_stops_where_it_has_no_terminal() {
    let h = Harness::new();
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-github-register"))
        .arg("Octo")
        .env_clear()
        .envs(h.env())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("runs at a terminal"));
}
