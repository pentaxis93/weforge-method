//! One executable that stands in for the external tools the pack's programs
//! call (`rad`, `git`, `bd`, `gc`, `forge`), chosen by the name it is linked as
//! and by the environment of the test that runs it:
//!
//! - `STUB_FIXTURE` set: answers mode. Strict canned answers popped per call.
//! - `STUB_RIGS` set: bridge mode. A stateful model of `bd`, `gc`, `git`, `forge`.
//! - `FIXTURE` set: publish mode. `gc bd show` and `forge state` answers.
//!
//! Unknown commands fail so that a misspelled or unsafe operation cannot pass.

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::exit;

use serde_json::{Map, Value, json};

fn main() {
    let argv: Vec<String> = env::args().collect();
    let program = Path::new(&argv[0])
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let args = &argv[1..];
    if env::var_os("STUB_FIXTURE").is_some() {
        answers(&program, args);
    } else if env::var_os("STUB_RIGS").is_some() {
        bridge(&program, args);
    } else if env::var_os("FIXTURE").is_some() {
        publish(&program, args);
    } else {
        eprintln!("test double: none of STUB_FIXTURE, STUB_RIGS or FIXTURE is set");
        exit(99);
    }
}

fn var(name: &str) -> Option<String> {
    env::var(name).ok()
}

fn append_line(path: &str, line: &Value) {
    let mut log = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap_or_else(|error| die(&format!("cannot open {path}: {error}")));
    // Format before appending so concurrent doubles cannot interleave the
    // individual writes made by JSON's Display implementation.
    let record = format!("{line}\n");
    log.write_all(record.as_bytes())
        .unwrap_or_else(|error| die(&format!("cannot write {path}: {error}")));
}

/// A failed assertion of the double: message on stderr, status 1.
fn die(message: &str) -> ! {
    eprintln!("{message}");
    exit(1);
}

fn check(condition: bool, message: impl FnOnce() -> String) {
    if !condition {
        die(&format!("AssertionError: {}", message()));
    }
}

fn cwd() -> PathBuf {
    env::current_dir().unwrap_or_else(|error| die(&format!("no working directory: {error}")))
}

/// The process that ran the double: its pid, and the `GC_` names in the
/// environment it was started with, as `/proc/<pid>/environ` holds it. That
/// file, not the variables a program sets after it starts, is what Gas City's
/// sweep of the process table reads to tie a process to a session.
fn caller() -> Value {
    let pid = std::os::unix::process::parent_id();
    let names: Vec<String> = fs::read(format!("/proc/{pid}/environ"))
        .unwrap_or_default()
        .split(|byte| *byte == 0)
        .filter_map(|entry| {
            let entry = String::from_utf8_lossy(entry);
            let (name, _) = entry.split_once('=')?;
            name.starts_with("GC_").then(|| name.to_string())
        })
        .collect();
    json!({"pid": pid, "gc_names": names})
}

fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|error| die(&format!("cannot read {}: {error}", path.display())));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| die(&format!("cannot parse {}: {error}", path.display())))
}

fn exit_with(code: i64) -> ! {
    exit(code as i32)
}

/// Gas City's rule for the sender of `gc mail send`, as 1.5.1 has it in
/// `cmd/gc/cmd_mail.go`: `--from` takes `human`, `controller`, an open
/// session's ID or alias or a configured named session; with none it takes the
/// first of `GC_SESSION_ID`, `GC_ALIAS` and `GC_AGENT` that resolves, or
/// `human` when all are unset. The double's city has no session, so only the
/// two reserved names pass, and a refused sender fails as gc fails.
fn gc_mail_sender(args: &[String]) {
    if !args.windows(2).any(|pair| pair == ["mail", "send"]) {
        return;
    }
    let reserved = |name: &str| {
        let name = name.trim();
        matches!(
            name.strip_suffix('/').unwrap_or(name),
            "" | "human" | "controller"
        )
    };
    let from = args
        .iter()
        .position(|arg| arg == "--from")
        .map(|at| args.get(at + 1).cloned().unwrap_or_default())
        .or_else(|| {
            args.iter()
                .find_map(|arg| arg.strip_prefix("--from=").map(str::to_owned))
        })
        .filter(|from| !from.is_empty());
    match from {
        Some(from) if !reserved(&from) => {
            // gc names the sender it has already cleared, so it prints "".
            eprintln!("gc mail send: invalid sender \"\": session not found: {from:?}");
            exit(1);
        }
        Some(_) => {}
        None => {
            let mut candidates: Vec<String> = Vec::new();
            for name in ["GC_SESSION_ID", "GC_ALIAS", "GC_AGENT"] {
                let value = var(name).unwrap_or_default().trim().to_owned();
                if !value.is_empty() && !candidates.contains(&value) {
                    candidates.push(value);
                }
            }
            if !candidates.is_empty() && !candidates.iter().any(|name| reserved(name)) {
                eprintln!(
                    "gc mail send: no sender identity resolved (tried [{}])",
                    candidates.join(" ")
                );
                exit(1);
            }
        }
    }
}

/// Gas City's reply to `gc mail send --json`, as 1.5.1 writes it in
/// `cmd/gc/cmd_mail.go` when an answer gives no stdout of its own: the
/// answer's `id` (`notice-one` by default), `already_done` for a duplicate
/// under `--dedup`, and `notified` when the send nudged its recipient. A
/// duplicate is never notified; a send with `--notify` is unless the answer
/// says `"notified": false`, as when gc's nudge fails.
fn gc_mail_reply(args: &[String], answer: &Value) -> Option<String> {
    if !args.windows(2).any(|pair| pair == ["mail", "send"]) || !args.iter().any(|a| a == "--json")
    {
        return None;
    }
    let already_done = answer["already_done"] == true;
    let notified = answer["notified"]
        .as_bool()
        .unwrap_or(!already_done && args.iter().any(|a| a == "--notify"));
    let mut reply = json!({"schema_version": "1", "ok": true, "command": "mail.send",
        "action": "send", "id": answer["id"].as_str().unwrap_or("notice-one")});
    // gc omits a false flag.
    if already_done {
        reply["already_done"] = json!(true);
    }
    if notified {
        reply["notified"] = json!(true);
    }
    Some(reply.to_string())
}

/// The session a successful `gc` call nudged: the recipient of a `mail send`
/// whose reply says `notified`, or the target of `session nudge`.
fn gc_nudged(args: &[String], stdout: &str) -> Option<(String, &'static str)> {
    let at = |words: [&str; 2]| args.windows(2).position(|pair| pair == words);
    if let Some(at) = at(["session", "nudge"]) {
        return Some((args.get(at + 2)?.clone(), "session"));
    }
    let at = at(["mail", "send"])?;
    let reply: Value = serde_json::from_str(stdout).ok()?;
    (reply["notified"] == true).then(|| (args[at + 2].clone(), "mail"))
}

// Answers mode.

/// `flock` on a descriptor, as flock(1) takes it: the lock is on the open file
/// the caller handed down, so it lasts while the caller holds that file. A lock
/// another holds exits with the code `--conflict-exit-code` names; a
/// descriptor that was not handed down fails.
fn flock_descriptor(args: &[String]) {
    let Some(descriptor) = args.last().and_then(|last| last.parse::<i32>().ok()) else {
        die("flock: no descriptor");
    };
    // SAFETY: flock(2) takes plain integers; a bad descriptor is an error.
    if unsafe { libc::flock(descriptor, libc::LOCK_EX | libc::LOCK_NB) } == 0 {
        return;
    }
    let error = std::io::Error::last_os_error();
    if error.kind() != std::io::ErrorKind::WouldBlock {
        die(&format!("flock: {error}"));
    }
    let conflict = args
        .windows(2)
        .find(|pair| pair[0] == "--conflict-exit-code")
        .and_then(|pair| pair[1].parse().ok());
    exit(conflict.unwrap_or(1));
}

/// The `curl` that asks the supervisor's stand-in, the one on the port
/// `STUB_CURL_LOOPBACK` names, is the real one: the stand-in answers it. Any
/// other `curl` is answered by the fixture, as every call of the double is.
fn curl_to_the_stand_in(tool: &str, args: &[String]) {
    let Some(port) = var("STUB_CURL_LOOPBACK") else {
        return;
    };
    let prefix = format!("http://127.0.0.1:{port}/");
    if tool != "curl" || !args.last().is_some_and(|url| url.starts_with(&prefix)) {
        return;
    }
    let own = env::current_exe().and_then(fs::canonicalize).ok();
    let real = env::split_paths(&var("PATH").unwrap_or_default())
        .map(|dir| dir.join("curl"))
        .find(|curl| {
            fs::canonicalize(curl)
                .ok()
                .is_some_and(|curl| Some(curl) != own)
        })
        .unwrap_or_else(|| die("no curl but the double on PATH"));
    let status = std::process::Command::new(real)
        .args(args)
        .status()
        .unwrap_or_else(|error| die(&format!("cannot run curl: {error}")));
    exit(status.code().unwrap_or(1));
}

/// The variables the GitHub adapter gives its children. Their values are a
/// credential or are checked one by one.
const GITHUB_CHILD: [&str; 18] = [
    "HOME",
    "PATH",
    "LANG",
    "LC_ALL",
    "TMPDIR",
    "SSL_CERT_FILE",
    "NIX_SSL_CERT_FILE",
    "GIT_SSL_CAINFO",
    "GIT_TERMINAL_PROMPT",
    "GIT_CONFIG_GLOBAL",
    "GIT_CONFIG_NOSYSTEM",
    "GCM_INTERACTIVE",
    "GH_HOST",
    "GH_PROMPT_DISABLED",
    "GH_NO_UPDATE_NOTIFIER",
    "GH_NO_EXTENSION_UPDATE_NOTIFIER",
    "GH_TOKEN",
    "GH_CONFIG_DIR",
];

/// What a tool that can act under a credential was given, without logging one:
/// whether `GH_TOKEN` is `STUB_TOKEN`, the names (never the values) of the
/// variables no child of the GitHub adapter is given, and the settings that
/// keep a person's configuration out.
fn auth(tool: &str) -> Value {
    if !["gh", "git", "curl", "openssl"].contains(&tool) {
        return Value::Null;
    }
    let mut others: Vec<String> = env::vars_os()
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .filter(|name| !GITHUB_CHILD.contains(&name.as_str()) && !name.starts_with("STUB_"))
        .collect();
    others.sort();
    json!({
        "token_matches": var("GH_TOKEN").is_some() && var("GH_TOKEN") == var("STUB_TOKEN"),
        "others": others,
        "gh_config_dir": var("GH_CONFIG_DIR"),
        "gh_host": var("GH_HOST"),
        "git_config_global": var("GIT_CONFIG_GLOBAL"),
        "git_config_nosystem": var("GIT_CONFIG_NOSYSTEM"),
    })
}

fn answers(tool: &str, args: &[String]) {
    curl_to_the_stand_in(tool, args);
    let path = PathBuf::from(var("STUB_FIXTURE").unwrap_or_default());
    // Doubles may run at once, as the card's readers do beside its store
    // reads: each takes its answer from the fixture under a lock on it.
    let lock = fs::File::open(&path).ok();
    if let Some(file) = &lock {
        file.lock()
            .unwrap_or_else(|error| die(&format!("cannot lock {}: {error}", path.display())));
    }
    let mut fixture = read_json(&path);
    let log = var("STUB_LOG").unwrap_or_else(|| die("STUB_LOG is not set"));
    let mut input = String::new();
    if tool == "curl" && args.windows(2).any(|pair| pair == ["--config", "-"]) {
        std::io::stdin()
            .read_to_string(&mut input)
            .expect("curl config input");
        if var("STUB_SECRET_STDIN").is_some() {
            for secret in var("STUB_SECRETS").unwrap_or_default().lines() {
                if !secret.is_empty() {
                    input = input.replace(secret, "<secret>");
                }
            }
        }
    }
    // `openssl` reads all it signs. A double that ends without reading can end
    // before its caller has written, whose write then meets a broken pipe.
    if tool == "openssl" {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
    }
    append_line(
        &log,
        &json!({
            "stdin": input,
            "tool": tool,
            "argv": args,
            "tasks_md": if tool == "python3" { args.get(1).and_then(|path| fs::read_to_string(path).ok()) } else { None },
            "cwd": cwd().display().to_string(),
            "home": var("HOME"),
            "rad_home": var("RAD_HOME"),
            "tmux": var("TMUX"),
            "gc_env": env::vars()
                .filter(|(name, _)| {
                    name.starts_with("GC_") || name.starts_with("BEADS_") || name == "BD_DB"
                })
                .collect::<std::collections::BTreeMap<_, _>>(),
            "agy_env": env::vars()
                .filter(|(name, _)| name.starts_with("AGY_"))
                .collect::<std::collections::BTreeMap<_, _>>(),
            "caller": caller(),
            "auth": auth(tool),
            "read": var("STUB_READ").and_then(|path| fs::read_to_string(path).ok()),
        }),
    );
    if tool == "gc" {
        gc_mail_sender(args);
    }
    let key = serde_json::to_string(&(tool, args)).expect("a key");
    // A stream resumed after a cursor may be answered for any cursor: the key
    // names the cursor `*`, and the answer's `events` are given from after it.
    let after = args
        .windows(2)
        .position(|pair| pair[0] == "--after")
        .filter(|_| args.iter().any(|arg| arg == "--follow"));
    let streamed = after.map(|at| {
        let mut any = args.to_vec();
        any[at + 1] = "*".into();
        serde_json::to_string(&(tool, any)).expect("a key")
    });
    // A mail may be answered for any words: the key names its subject and body
    // `*`, and the call's own words are in the log.
    let worded =
        (tool == "gc" && args.windows(2).any(|pair| pair == ["mail", "send"])).then(|| {
            let mut any = args.to_vec();
            for flag in ["-s", "-m"] {
                if let Some(at) = any.iter().position(|arg| arg == flag)
                    && at + 1 < any.len()
                {
                    any[at + 1] = "*".into();
                }
            }
            serde_json::to_string(&(tool, any)).expect("a key")
        });
    // A `flock` of a descriptor may be answered for any descriptor: the key
    // names it `*`.
    let descriptor = (tool == "flock").then(|| {
        let mut any = args.to_vec();
        if let Some(last) = any.last_mut() {
            *last = "*".into();
        }
        serde_json::to_string(&(tool, any)).expect("a key")
    });
    let mut pop = |key: &str| {
        fixture
            .get_mut(key)
            .and_then(Value::as_array_mut)
            .filter(|answers| !answers.is_empty())
            .map(|answers| answers.remove(0))
    };
    let answer = pop(&key)
        .or_else(|| streamed.as_deref().and_then(&mut pop))
        .or_else(|| worded.as_deref().and_then(&mut pop))
        .or_else(|| descriptor.as_deref().and_then(&mut pop));
    let Some(answer) = answer else {
        eprintln!("Unexpected command: {key}");
        exit(99);
    };
    fs::write(&path, fixture.to_string())
        .unwrap_or_else(|error| die(&format!("cannot write {}: {error}", path.display())));
    drop(lock);
    // An answer may be slow: `sleep_secs` is how long before it is given.
    // A mail is written when its call is logged; a call killed while it is
    // slow leaves that mail with no nudge, as gc nudges after it writes.
    if let Some(secs) = answer.get("sleep_secs").and_then(Value::as_u64) {
        std::thread::sleep(std::time::Duration::from_secs(secs));
    }
    let code = answer.get("code").and_then(Value::as_i64).unwrap_or(0);
    if tool == "flock" && code == 0 {
        flock_descriptor(args);
    }
    // loop-in-city: upstream's successful real run records the created keys
    // in tasks.md. A dry run never writes that file.
    if tool == "python3"
        && code == 0
        && !args.iter().any(|arg| arg == "--dry-run")
        && let Some(section) = answer.get("created_beads").and_then(Value::as_str)
    {
        let path = Path::new(args.get(1).expect("python3 tasks.md argument"));
        let text = fs::read_to_string(path).expect("rendered tasks.md");
        let text = text
            .split_once("## Created Beads")
            .map_or(text.as_str(), |(before, _)| before);
        let text = text.replacen(
            "status: approved\n",
            "status: created\ncreated_beads_at: 2026-11-12T00:00:00Z\n",
            1,
        );
        fs::write(path, format!("{}\n\n{section}", text.trim_end())).expect("created tasks.md");
    }
    let stdout = match answer.get("stdout").and_then(Value::as_str) {
        Some(stdout) => stdout.to_owned(),
        None if tool == "gc" && code == 0 => gc_mail_reply(args, &answer).unwrap_or_default(),
        None => String::new(),
    };
    // STUB_NUDGES, when set, records each nudge a gc call delivered.
    if tool == "gc"
        && code == 0
        && let (Some(path), Some((to, by))) = (var("STUB_NUDGES"), gc_nudged(args, &stdout))
    {
        append_line(&path, &json!({"to": to, "by": by}));
    }
    print!("{stdout}");
    eprint!(
        "{}",
        answer.get("stderr").and_then(Value::as_str).unwrap_or("")
    );
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    // A stream's events: each one after the cursor, a line at a time, every
    // `line_ms` milliseconds.
    if let (Some(events), Some(at)) = (answer.get("events").and_then(Value::as_array), after) {
        let cursor: u64 = args[at + 1].parse().expect("a numeric cursor");
        let pause = answer.get("line_ms").and_then(Value::as_u64).unwrap_or(0);
        for event in events
            .iter()
            .filter(|event| event["seq"].as_u64() > Some(cursor))
        {
            std::thread::sleep(std::time::Duration::from_millis(pause));
            println!("{event}");
            let _ = std::io::stdout().flush();
        }
    }
    // Some children make progress before they stall, rather than before answering.
    if let Some(secs) = answer.get("sleep_after_secs").and_then(Value::as_u64) {
        std::thread::sleep(std::time::Duration::from_secs(secs));
    }
    exit_with(code);
}

// Bridge mode.

fn bridge(program: &str, args: &[String]) {
    let root = cwd();
    let state_file = root.join(".beads/stub.json");
    let mut state: Map<String, Value> = if state_file.exists() {
        match read_json(&state_file) {
            Value::Object(map) => map,
            _ => die("stub.json is not an object"),
        }
    } else {
        Map::new()
    };
    let log = var("STUB_LOG").unwrap_or_else(|| die("STUB_LOG is not set"));
    append_line(
        &log,
        &json!({
            "program": program,
            "args": args,
            "cwd": root.display().to_string(),
            "beads": var("BEADS_DIR"),
            "origin": state.get("origin").cloned().unwrap_or(Value::Null),
        }),
    );
    let failures: Value =
        serde_json::from_str(&var("STUB_FAILURES").unwrap_or_else(|| "{}".into()))
            .unwrap_or_else(|error| die(&format!("STUB_FAILURES: {error}")));
    let root_name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let status = failures
        .get(&root_name)
        .and_then(|per_root| per_root.get(args.join(" ")))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if status != 0 {
        eprintln!(
            "{}",
            var("STUB_ERROR").unwrap_or_else(|| "injected failure".into())
        );
        exit_with(status);
    }
    match program {
        "gc" => {
            gc_mail_sender(args);
            let city = var("GC_CITY").unwrap_or_default();
            let a: Vec<&str> = args.iter().map(String::as_str).collect();
            match a.as_slice() {
                ["--city", c, "rig", "list", "--json"] if *c == city => {
                    println!("{}", var("STUB_RIGS").unwrap_or_default());
                }
                [
                    "--city",
                    c,
                    "mail",
                    "send",
                    "mayor",
                    "--notify",
                    "--from",
                    "controller",
                    "-s",
                    _,
                    "-m",
                    _,
                    "--dedup",
                    _,
                ] if *c == city => println!("Sent message to mayor"),
                _ => die(&format!("AssertionError: {args:?}")),
            }
        }
        "bd" => {
            bridge_bd(&root, args, &mut state);
            fs::write(&state_file, Value::Object(state).to_string())
                .unwrap_or_else(|error| die(&format!("cannot write stub.json: {error}")));
        }
        "git" => bridge_git(&root, args, &state),
        "forge" | "weforge-forge" => bridge_forge(&root, &root_name, args),
        other => die(&format!("AssertionError: {other}")),
    }
}

/// The scope's Dolt commit last pushed to its hub, unless the test set another.
const DOLT_HEAD: &str = "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0";
/// The hub's head fetched into the scope's repository, and the first commit of its chain.
const HUB_HEAD: &str = "1111111111111111111111111111111111111111";
const CHAIN_ROOT: &str = "2222222222222222222222222222222222222222";

fn state_str<'a>(state: &'a Map<String, Value>, key: &str, default: &'a str) -> &'a str {
    state.get(key).and_then(Value::as_str).unwrap_or(default)
}

/// A plain push or a leased replace of `refs/dolt/data`, answered as
/// `STUB_FORGE[<scope>][plain|lease]` says: `{"code": N, "stdout": "..."}`.
fn bridge_forge(root: &Path, scope: &str, args: &[String]) {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let root_text = root.display().to_string();
    let kind = match a.as_slice() {
        ["--repo", repo, "push-ref", "refs/dolt/data"] if *repo == root_text => "plain",
        [
            "--repo",
            repo,
            "push-ref",
            "refs/dolt/data",
            "--lease",
            lease,
        ] if *repo == root_text
            && lease.len() == 40
            && lease.bytes().all(|b| b.is_ascii_hexdigit()) =>
        {
            "lease"
        }
        _ => die(&format!("AssertionError: {args:?}")),
    };
    let scripted: Value = serde_json::from_str(&var("STUB_FORGE").unwrap_or_else(|| "{}".into()))
        .unwrap_or_else(|error| die(&format!("STUB_FORGE: {error}")));
    let answer = &scripted[scope][kind];
    let stdout = match answer.get("stdout").and_then(Value::as_str) {
        Some(stdout) => stdout.to_string(),
        None if kind == "lease" => json!({"announced": true, "replaced": a[5]}).to_string(),
        None => json!({"announced": true}).to_string(),
    };
    println!("{stdout}");
    exit_with(answer.get("code").and_then(Value::as_i64).unwrap_or(0));
}

fn bridge_bd(root: &Path, args: &[String], state: &mut Map<String, Value>) {
    let beads = var("BEADS_DIR");
    check(
        beads.as_deref() == Some(&*root.join(".beads").display().to_string()),
        || format!("BEADS_DIR is {beads:?}"),
    );
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    const ORIGIN_QUERY: &str = "SELECT url FROM dolt_remotes WHERE name = 'origin'";
    const ADD: &str = "CALL DOLT_REMOTE('add', 'origin', '";
    let origin = state
        .get("origin")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    match a.as_slice() {
        ["config", "get", "sync.remote"] => {
            // An unset key is not an empty line: bd says so in words, and exits 0.
            println!(
                "{}",
                state
                    .get("sync.remote")
                    .and_then(Value::as_str)
                    .filter(|remote| !remote.is_empty())
                    .unwrap_or("sync.remote (not set in config.yaml)")
            );
        }
        ["config", "set", "sync.remote", value, ..] => {
            state.insert("sync.remote".into(), json!(value));
        }
        ["sql", "--json", query] if *query == ORIGIN_QUERY => match origin {
            Some(url) => println!("{}", json!([{"url": url}])),
            None => println!("[]"),
        },
        ["sql", "CALL DOLT_REMOTE('remove', 'origin')"] => {
            check(state.remove("origin").is_some(), || {
                "no origin to remove".into()
            });
        }
        ["sql", statement, ..] if statement.starts_with(ADD) => {
            check(statement.ends_with("')"), || format!("{args:?}"));
            check(origin.is_none(), || "origin already exists".into());
            let url = &statement[ADD.len()..statement.len() - 2];
            state.insert("origin".into(), json!(url.replace("''", "'")));
        }
        ["dolt", "commit", "-m", "Commit gc's configuration"] => {}
        // The question the bridge puts to a store after a tidy removed files.
        ["sql", "SELECT 1"] => println!("1"),
        ["sql", "CALL DOLT_PUSH('origin', 'main')"] => {
            // The fixture's preset hubs are not created; a hub the bridge made must be seeded.
            let url = origin.unwrap_or_else(|| die("KeyError: 'origin'"));
            let hub = PathBuf::from(url.strip_prefix("git+file://").unwrap_or(url));
            if hub.exists() {
                check(hub.join("refs/heads/main").exists(), || {
                    "hub has no seed branch".into()
                });
                fs::create_dir_all(hub.join("refs/dolt")).expect("refs/dolt");
                fs::write(hub.join("refs/dolt/data"), "dolt-history").expect("refs/dolt/data");
            }
        }
        ["sql", "--json", query]
            if *query
                == "SELECT hash FROM dolt_remote_branches WHERE name = 'remotes/origin/main'" =>
        {
            println!(
                "{}",
                json!([{"hash": state_str(state, "dolt_head", DOLT_HEAD)}])
            );
        }
        ["sql", "--json", query] if query.starts_with("SELECT COUNT(*) AS n FROM dolt_log('") => {
            let head = state_str(state, "dolt_head", DOLT_HEAD);
            let asked =
                format!("SELECT COUNT(*) AS n FROM dolt_log('{head}') WHERE commit_hash = '");
            check(query.starts_with(&asked) && query.ends_with('\''), || {
                format!("history asked of {query}, not of {head}")
            });
            let holds = state.get("holds").and_then(Value::as_bool).unwrap_or(true);
            println!("{}", json!([{"n": if holds { 1 } else { 0 }}]));
        }
        _ => die(&format!("AssertionError: {args:?}")),
    }
}

fn bridge_git(root: &Path, args: &[String], state: &Map<String, Value>) {
    let mut work = root.to_path_buf();
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    if a.first() == Some(&"-C") && a.len() >= 2 {
        work = PathBuf::from(a[1]);
        a.drain(..2);
    }
    match a.as_slice() {
        ["config", "--local", "--get", key] => {
            let path = root.join(".beads/stub-hub-config.json");
            let config = if path.exists() {
                read_json(&path)
            } else {
                json!({})
            };
            match config[work.display().to_string()][key].as_str() {
                Some(value) => println!("{value}"),
                None => exit(1),
            }
        }
        ["config", "--local", key, value] => {
            let path = root.join(".beads/stub-hub-config.json");
            let mut config = if path.exists() {
                read_json(&path)
            } else {
                json!({})
            };
            config[work.display().to_string()][key] = json!(value);
            fs::write(path, config.to_string()).expect("hub config");
        }
        ["count-objects", "-v"] => {
            println!(
                "count: {}",
                state.get("loose").and_then(Value::as_u64).unwrap_or(0)
            );
            println!(
                "packs: {}",
                state.get("packs").and_then(Value::as_u64).unwrap_or(1)
            );
        }
        ["gc", "--quiet"] => {}
        ["for-each-ref", "--format=%(refname)", "refs/heads/"] => {
            let refs = state
                .get("hub_branches")
                .cloned()
                .unwrap_or(json!(["refs/heads/main"]));
            for name in refs.as_array().expect("hub branches") {
                println!("{}", name.as_str().expect("ref name"));
            }
        }
        ["cat-file", "-e", name] => {
            if state.get("missing_ref").and_then(Value::as_str) == Some(name) {
                eprintln!("missing object for {name}");
                exit(1);
            }
        }
        ["init", "--bare", "-b", "main", hub, ..] => {
            let hub = PathBuf::from(hub);
            check(!hub.exists(), || {
                format!("FileExistsError: {}", hub.display())
            });
            fs::create_dir_all(&hub).expect("hub directory");
            fs::write(hub.join("HEAD"), "ref: refs/heads/main\n").expect("HEAD");
            fs::create_dir_all(hub.join("refs/heads")).expect("refs/heads");
        }
        ["init", "-q", "-b", "main"] => {
            fs::create_dir(work.join(".git"))
                .unwrap_or_else(|error| die(&format!("FileExistsError: {error}")));
        }
        ["config", "user.email"] => match var("STUB_GIT_EMAIL") {
            Some(email) => println!("{email}"),
            None => exit(1),
        },
        [
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "Start the planning hub",
        ]
        | [
            "-c",
            "user.name=WeForge beads bridge",
            "-c",
            "user.email=beads-bridge@localhost.invalid",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "Start the planning hub",
        ] => {
            fs::write(work.join(".git/seed"), "seed")
                .unwrap_or_else(|error| die(&format!("cannot seed: {error}")));
        }
        ["push", "-q", hub, "main"] => {
            check(work.join(".git/seed").exists(), || "no seed commit".into());
            let hub = PathBuf::from(hub);
            let failed = hub.join(".stub-seed-failed");
            if var("STUB_FAIL_SEED_ONCE").as_deref() == Some(&*hub.display().to_string())
                && !failed.exists()
            {
                fs::write(&failed, "").expect("seed marker");
                eprintln!("injected seed push failure");
                exit(1);
            }
            check(!hub.join("refs/heads/main").exists(), || {
                "seed push would replace existing main".into()
            });
            fs::write(hub.join("refs/heads/main"), "seed").expect("seed branch");
        }
        ["show-ref", "--verify", "--quiet", "refs/heads/main"] => {
            exit(if work.join("refs/heads/main").is_file() {
                0
            } else {
                1
            });
        }
        ["fetch", _, "+refs/dolt/data:refs/dolt/data"] => {}
        ["rev-parse", "--verify", "refs/dolt/data"] => {
            println!("{}", state_str(state, "hub_head", HUB_HEAD));
        }
        ["rev-list", "--max-parents=0", "refs/dolt/data"] => {
            println!("{}", state_str(state, "chain_root", CHAIN_ROOT));
        }
        ["rev-parse", "--path-format=absolute", "--git-common-dir"] => {
            println!("{}", work.join(".git").display());
        }
        _ => die(&format!("AssertionError: {args:?}")),
    }
}

// Publish mode.

fn publish(name: &str, args: &[String]) {
    const PROPOSAL: &str = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";
    let calls = var("CALLS").unwrap_or_else(|| die("CALLS is not set"));
    append_line(&calls, &json!([name, args, cwd().display().to_string()]));
    let data = read_json(Path::new(&var("FIXTURE").unwrap_or_default()));
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    if name == "gc" {
        let result = match a.as_slice() {
            ["bd", "show", "iteration", "--json"] => &data["iteration"],
            ["bd", "show", "workflow", "--json"] => &data["root"],
            _ => exit(99),
        };
        println!("{result}");
        exit_with(data.get("gc_code").and_then(Value::as_i64).unwrap_or(0));
    }
    if matches!(a.as_slice(), ["--repo", _, "reviews", arg] if *arg == PROPOSAL) {
        println!("{}", data["reviews"]);
        exit_with(
            data.get("reviews_code")
                .and_then(Value::as_i64)
                .unwrap_or(0),
        );
    }
    if !matches!(a.as_slice(), ["--repo", _, "state", arg] if *arg == PROPOSAL) {
        exit(99);
    }
    match data.get("raw_state").and_then(Value::as_str) {
        Some(raw) => println!("{raw}"),
        None => println!("{}", data["state"]),
    }
    exit_with(data.get("forge_code").and_then(Value::as_i64).unwrap_or(0));
}
