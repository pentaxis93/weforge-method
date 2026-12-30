//! Shared test harness: a temporary directory with `bin/` holding links to the
//! test double under the names of the tools it stands in for, and stand-in
//! programs, each a shell script run through a link to one checked-in fixture.
#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::{OpenOptionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::Value;
use tempfile::TempDir;

mod stand_in;
#[allow(unused_imports)]
pub use stand_in::{stand_in, stand_in_script};

pub struct Harness {
    pub root: TempDir,
    pub bin: PathBuf,
    pub log: PathBuf,
}

impl Harness {
    pub fn new() -> Harness {
        let root = tempfile::Builder::new()
            .prefix("weforge-method-")
            .tempdir()
            .expect("temporary directory");
        let bin = root.path().join("bin");
        fs::create_dir(&bin).expect("bin directory");
        let log = root.path().join("calls.jsonl");
        Harness { root, bin, log }
    }

    /// Link the double as `bin/<name>`.
    pub fn link(&self, name: &str) {
        symlink(
            env!("CARGO_BIN_EXE_weforge-test-double"),
            self.bin.join(name),
        )
        .expect("link the test double");
    }

    /// The complete JSON lines the double has logged, in order. A trailing
    /// fragment with no newline is a line a concurrent writer has not finished
    /// and is left out.
    pub fn calls(&self) -> Vec<serde_json::Value> {
        match fs::read_to_string(&self.log) {
            Ok(text) => text
                .split_inclusive('\n')
                .filter_map(|line| line.strip_suffix('\n'))
                .map(|line| serde_json::from_str(line).expect("a JSON log line"))
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    /// The process environment without the variables a program under test must
    /// not inherit, and with `bin` first on `PATH`.
    pub fn env(&self) -> HashMap<String, String> {
        let mut env: HashMap<String, String> = std::env::vars()
            .filter(|(key, _)| {
                !["GIT_", "WEFORGE_", "BEADS_", "GC_", "STUB_"]
                    .iter()
                    .any(|prefix| key.starts_with(prefix))
            })
            .collect();
        let path = std::env::var("PATH").unwrap_or_default();
        env.insert("PATH".into(), format!("{}:{path}", self.bin.display()));
        // A file that is absent, so that no test reads the sender of the
        // machine it runs on.
        env.insert(
            "WEFORGE_GITHUB_SEND".into(),
            self.root.path().join("no-sender").display().to_string(),
        );
        // Likewise no test makes a directory in the account's scratch.
        env.insert(
            "WEFORGE_WORKSPACE_SETTINGS".into(),
            self.root.path().join("no-workspace").display().to_string(),
        );
        env
    }
}

/// A city of the tests: a temporary git repository with an embedded bd store.
/// It needs bd 1.3.2 and Dolt 2.6.2 on `PATH`, so the tests that use it are
/// ignored without them.
pub struct RealCity {
    _tmp: TempDir,
    pub path: PathBuf,
    /// `PATH`, `HOME` (the city) and a `BEADS_ACTOR`; no `BEADS_DIR`, which the
    /// program under test sets itself.
    pub env: HashMap<OsString, OsString>,
}

impl RealCity {
    pub fn new() -> RealCity {
        let tmp = tempfile::Builder::new()
            .prefix("weforge-city-")
            .tempdir()
            .expect("temporary directory");
        let path = tmp.path().canonicalize().expect("canonical city path");
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&path)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q", "."]);
        git(&["config", "beads.role", "maintainer"]);
        let mut env = HashMap::from([
            (
                OsString::from("PATH"),
                std::env::var_os("PATH").unwrap_or_default(),
            ),
            (OsString::from("HOME"), path.clone().into_os_string()),
            (
                OsString::from("BEADS_ACTOR"),
                OsString::from("channel-test"),
            ),
        ]);
        // The sandbox of a nix build keeps its scratch space in TMPDIR.
        if let Some(tmpdir) = std::env::var_os("TMPDIR") {
            env.insert(OsString::from("TMPDIR"), tmpdir);
        }
        let city = RealCity {
            _tmp: tmp,
            path,
            env,
        };
        // bd 1.3.2 init prints prose even with --json.
        city.run(
            "channel-test",
            &["init", "--prefix", "wf", "--skip-hooks", "--skip-agents"],
        );
        city
    }

    fn run(&self, actor: &str, args: &[&str]) -> String {
        let output = Command::new("bd")
            .args(args)
            .current_dir(&self.path)
            .env_clear()
            .envs(&self.env)
            .env("BEADS_DIR", self.path.join(".beads"))
            .env("BEADS_ACTOR", actor)
            .output()
            .unwrap_or_else(|error| {
                panic!(
                    "bd {args:?} in {} (exists: {}) with PATH {:?}: {error}",
                    self.path.display(),
                    self.path.exists(),
                    self.env.get(&OsString::from("PATH"))
                )
            });
        assert_eq!(
            output.status.code(),
            Some(0),
            "bd {args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// `bd <args> --json` as `actor`, parsed.
    pub fn bd_as(&self, actor: &str, args: &[&str]) -> Value {
        let mut all = args.to_vec();
        all.push("--json");
        serde_json::from_str(&self.run(actor, &all)).expect("bd JSON")
    }

    /// An epic labelled `slug` at `priority`, returning its ID.
    pub fn epic(&self, slug: &str, priority: u32) -> String {
        let priority = priority.to_string();
        let created = self.bd_as(
            "channel-test",
            &[
                "create",
                "--title",
                &format!("Epic of {slug}"),
                "--type",
                "epic",
                "--labels",
                slug,
                "--priority",
                &priority,
            ],
        );
        created["id"].as_str().expect("an ID").to_string()
    }

    /// A comment on `bead` written as `actor`. The text follows `--`, so that
    /// one that begins with a dash ("-1, because ...") is not read as a flag.
    pub fn comment(&self, bead: &str, actor: &str, text: &str) {
        self.run(actor, &["comment", bead, "--", text]);
    }

    pub fn close(&self, bead: &str, reason: &str) {
        self.bd_as("channel-test", &["close", bead, "--reason", reason]);
    }

    pub fn set_status(&self, bead: &str, status: &str) {
        self.bd_as("channel-test", &["update", bead, "--status", status]);
    }
}

/// One request the stub endpoint received.
#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: String,
    pub at: Instant,
}

struct Script {
    /// Statuses answered in turn; then `default`.
    queue: VecDeque<u16>,
    default: u16,
    /// Bodies answered with 200 to a GET of the path, whatever the queue holds.
    bodies: HashMap<String, String>,
}

/// A Healthchecks stand-in: an HTTP/1.1 server on `127.0.0.1` that records
/// each request and answers with a scripted status (200 unless told
/// otherwise). It serves one connection at a time and closes each.
pub struct StubEndpoint {
    pub port: u16,
    requests: Arc<Mutex<Vec<Request>>>,
    script: Arc<Mutex<Script>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl StubEndpoint {
    pub fn new() -> StubEndpoint {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback listener");
        listener
            .set_nonblocking(true)
            .expect("non-blocking listener");
        let port = listener.local_addr().expect("a local address").port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let script = Arc::new(Mutex::new(Script {
            queue: VecDeque::new(),
            default: 200,
            bodies: HashMap::new(),
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let (requests, script, stop) = (requests.clone(), script.clone(), stop.clone());
            thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => serve(stream, &requests, &script),
                        Err(_) => thread::sleep(Duration::from_millis(5)),
                    }
                }
            })
        };
        StubEndpoint {
            port,
            requests,
            script,
            stop,
            thread: Some(thread),
        }
    }

    /// Answer these statuses in turn, then the default.
    pub fn answer(&self, statuses: &[u16]) {
        self.script.lock().unwrap().queue = statuses.iter().copied().collect();
    }

    /// Answer a request for `path` with 200 and `body`.
    pub fn serve_body(&self, path: &str, body: &str) {
        self.script
            .lock()
            .unwrap()
            .bodies
            .insert(path.to_string(), body.to_string());
    }

    /// Answer every request after the scripted ones with `status`.
    pub fn answer_always(&self, status: u16) {
        self.script.lock().unwrap().default = status;
    }

    /// A ping URL of this endpoint; the secret is the last path segment.
    pub fn url(&self, secret: &str) -> String {
        format!("http://127.0.0.1:{}/ping/{secret}", self.port)
    }

    /// The requests received so far, in order.
    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }

    /// Write `url(secret)` and a newline to `dir/ping`, mode 0600, and return
    /// the path.
    pub fn ping_file(&self, dir: &Path, secret: &str) -> PathBuf {
        let path = dir.join("ping");
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)
            .expect("a ping file");
        writeln!(file, "{}", self.url(secret)).expect("write the ping file");
        path
    }
}

impl Drop for StubEndpoint {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn serve(stream: TcpStream, requests: &Mutex<Vec<Request>>, script: &Mutex<Script>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();
    let mut length = 0usize;
    let mut expects_continue = false;
    loop {
        line.clear();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
            break;
        }
        let lower = line.to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix("content-length:") {
            length = value.trim().parse().unwrap_or(0);
        }
        if lower.starts_with("expect:") && lower.contains("100-continue") {
            expects_continue = true;
        }
    }
    if expects_continue {
        let _ = reader.get_mut().write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    let mut body = vec![0u8; length];
    let _ = reader.read_exact(&mut body);
    requests.lock().unwrap().push(Request {
        method,
        path: path.clone(),
        body: String::from_utf8_lossy(&body).into_owned(),
        at: Instant::now(),
    });
    let (status, text) = {
        let mut script = script.lock().unwrap();
        match script.bodies.get(&path) {
            Some(text) => (200, text.clone()),
            None => (
                script.queue.pop_front().unwrap_or(script.default),
                String::new(),
            ),
        }
    };
    let response = format!(
        "HTTP/1.1 {status} Stub\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    );
    let _ = reader.get_mut().write_all(response.as_bytes());
}

/// The supervisor's API, as an order's readiness check asks it: a
/// `StubEndpoint` that `GC_HOME`'s `supervisor.toml` names, answering 200 to
/// `/v0/city/<name>/health` (the city is ready) until a test says the city is
/// still starting. A program under test gets `home` as its `GC_HOME`, so it
/// never reaches a supervisor of the machine the tests run on.
pub struct Supervisor {
    pub endpoint: StubEndpoint,
    /// The `GC_HOME` to give the program.
    pub home: PathBuf,
}

impl Supervisor {
    /// Make `dir/gc-home` and a supervisor answering that the city is ready.
    pub fn new(dir: &Path) -> Supervisor {
        let endpoint = StubEndpoint::new();
        let home = dir.join("gc-home");
        fs::create_dir_all(&home).expect("a GC_HOME");
        fs::write(
            home.join("supervisor.toml"),
            format!("[supervisor]\nport = {}\n", endpoint.port),
        )
        .expect("supervisor.toml");
        Supervisor { endpoint, home }
    }

    /// Nothing listens at the supervisor's address any longer: a connection is
    /// refused, as it is while the supervisor itself is down.
    pub fn gone(&self) {
        let port = {
            let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
            listener.local_addr().expect("a local address").port()
        };
        fs::write(
            self.home.join("supervisor.toml"),
            format!("[supervisor]\nport = {port}\n"),
        )
        .expect("supervisor.toml");
    }

    /// The supervisor answers, and has not the city yet: it is starting.
    pub fn starting(&self) {
        self.endpoint.answer_always(404);
    }

    /// The sessions of `city` that wait on a prompt, each as its session ID
    /// and request ID, as the city's pending list gives them; each session's
    /// own pending interaction carries `prompt` as its dialog.
    pub fn pending(&self, city: &str, waits: &[(&str, &str)], prompt: &str) {
        let list: Vec<Value> = waits
            .iter()
            .map(|(session, request)| {
                serde_json::json!({"session_id": session, "request_id": request, "kind": "approval"})
            })
            .collect();
        self.endpoint.serve_body(
            &format!("/v0/city/{city}/pending"),
            &serde_json::json!({"items": list, "total": list.len()}).to_string(),
        );
        for (session, request) in waits {
            self.endpoint.serve_body(
                &format!("/v0/city/{city}/session/{session}/pending"),
                &serde_json::json!({"supported": true, "pending": {
                    "request_id": request, "kind": "approval", "prompt": prompt,
                    "options": ["Yes", "No"],
                    "metadata": {"command": prompt, "source": "tmux", "tool_name": "Bash"}}})
                .to_string(),
            );
        }
    }

    /// The city's pending list is answered with `body`, as it stands.
    pub fn pending_body(&self, city: &str, body: &str) {
        self.endpoint
            .serve_body(&format!("/v0/city/{city}/pending"), body);
    }

    /// `(method, path)` of each request the supervisor received.
    pub fn asked(&self) -> Vec<(String, String)> {
        self.endpoint
            .requests()
            .into_iter()
            .map(|request| (request.method, request.path))
            .collect()
    }

    /// The one request that asks whether the city named `name` is ready.
    pub fn health(name: &str) -> (String, String) {
        ("GET".to_string(), format!("/v0/city/{name}/health"))
    }
}

/// Where a test's `weforge-github-send` runs, and what it is given.
pub struct SenderPlace {
    pub home: PathBuf,
    /// Holds the token that writes and the socket.
    pub dir: PathBuf,
    /// The answers of its `gh`, as the double reads them.
    pub fixtures: PathBuf,
    pub env: HashMap<String, String>,
}

impl SenderPlace {
    /// A sender under `root` whose `token` is current at its time, with `h`'s
    /// programs first on its `PATH` and its calls logged in `h`'s log.
    pub fn new(h: &Harness, root: &Path, token: &str) -> SenderPlace {
        let home = root.join("sender-home");
        let dir = root.join("send");
        for made in [&home, &dir] {
            fs::create_dir(made).unwrap();
        }
        let token_file = format!("{token}\n2026-11-12T01:00:00Z\n");
        fs::write(dir.join("token"), token_file).unwrap();
        let declared = root.join("github-send");
        fs::write(&declared, format!("{}\n", dir.display())).unwrap();
        let fixtures = root.join("handed.json");
        let mut env = h.env();
        for (name, value) in [
            ("STUB_LOG", h.log.display().to_string()),
            ("STUB_FIXTURE", fixtures.display().to_string()),
            ("STUB_TOKEN", token.to_string()),
            ("WEFORGE_GITHUB_SEND", declared.display().to_string()),
            ("WEFORGE_GITHUB_SEND_HOME", home.display().to_string()),
            ("WEFORGE_NOW", "2026-11-12T00:00:00Z".to_string()),
        ] {
            env.insert(name.into(), value);
        }
        SenderPlace {
            home,
            dir,
            fixtures,
            env,
        }
    }
}

/// The lines of a git stand-in, a program `git` in `bin`, by which a call the
/// sender makes of GitHub, at `address` after `options` arguments, is made of
/// `remote` instead. Git puts its own programs first on its hook's `PATH`, so
/// the sender's `receive-pack` is told that they are in `bin`.
pub fn at_remote(options: usize, address: &str, remote: &Path, bin: &Path) -> String {
    format!(
        r#"case "$*" in *receive-pack*) export GIT_EXEC_PATH='{bin}' ;; esac
if [ "$1" = -c ] && [ "$2" = "credential.helper=" ]; then
  shift {options}
  n=$#; i=0
  while [ $i -lt $n ]; do
    a=$1; shift
    [ "$a" = '{address}' ] && a='{remote}'
    set -- "$@" "$a"; i=$((i+1))
  done
fi
"#,
        remote = remote.display(),
        bin = bin.display(),
    )
}

/// Give `city` the files that name its scopes, with the prefixes `tn` and, for
/// its one rig, `ab`, so that a program reads them without asking `gc`.
pub fn scopes(city: &Path) {
    fs::create_dir_all(city.join(".gc")).unwrap();
    fs::write(
        city.join("city.toml"),
        "[[rigs]]\nname = \"one\"\nprefix = \"ab\"\n",
    )
    .unwrap();
    fs::write(
        city.join(".gc/site.toml"),
        "workspace_name = \"town\"\nworkspace_prefix = \"tn\"\n\
         [[rig]]\nname = \"one\"\npath = \"one\"\n",
    )
    .unwrap();
}
