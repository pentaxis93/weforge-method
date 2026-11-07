//! `weforge-channel serve` is the Mayor's MCP server: newline-delimited
//! JSON-RPC over standard input and output, one tool, `escalate`. Each
//! scenario spawns the built program and talks to it over pipes, as Claude
//! Code does; the calls that send use a real embedded store, the real `curl`
//! and a stub Healthchecks endpoint.

mod support;

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use support::{RealCity, StubEndpoint};
use tempfile::TempDir;
use weforge_method::channel::message::input_schema;
use weforge_method::channel::store::Store;

const SECRET: &str = "s3cr3t-ping-key";
const PING: &str = "WEFORGE_CHANNEL_ESCALATION_PING";
const WAIT: Duration = Duration::from_secs(60);

/// The environment of a Mayor's session, less the city and the ping file.
fn base_env(template: Option<&str>) -> HashMap<String, String> {
    let mut env = HashMap::from([
        (
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        ),
        ("BEADS_ACTOR".to_string(), "mayor".to_string()),
        (
            "WEFORGE_NOW".to_string(),
            "2026-11-07T18:00:00Z".to_string(),
        ),
    ]);
    if let Ok(tmpdir) = std::env::var("TMPDIR") {
        env.insert("TMPDIR".into(), tmpdir);
    }
    if let Some(template) = template {
        env.insert("GC_TEMPLATE".into(), template.into());
    }
    env
}

/// A running `weforge-channel serve`.
struct Server {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    /// Every line the server has written, as it came.
    seen: Vec<String>,
    next_id: u64,
}

impl Server {
    fn start(env: &HashMap<String, String>) -> Server {
        let mut child = Command::new(env!("CARGO_BIN_EXE_weforge-channel"))
            .arg("serve")
            .env_clear()
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("weforge-channel serve");
        let input = child.stdin.take();
        let stdout = child.stdout.take().unwrap();
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(line) => {
                        if sender.send(line).is_err() {
                            return;
                        }
                    }
                    Err(_) => return,
                }
            }
        });
        Server {
            child,
            input,
            lines,
            seen: Vec::new(),
            next_id: 1,
        }
    }

    fn write(&mut self, line: &str) {
        let input = self.input.as_mut().expect("input is open");
        input.write_all(line.as_bytes()).unwrap();
        input.write_all(b"\n").unwrap();
        input.flush().unwrap();
    }

    /// The next line the server writes, parsed; it must be JSON.
    fn read(&mut self) -> Value {
        let line = self
            .lines
            .recv_timeout(WAIT)
            .expect("the server answers within the time");
        self.seen.push(line.clone());
        serde_json::from_str(&line).unwrap_or_else(|error| panic!("not JSON ({error}): {line}"))
    }

    /// Send a request and return its answer.
    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.write(
            &json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string(),
        );
        let answer = self.read();
        assert_eq!(answer["jsonrpc"], "2.0", "{answer}");
        assert_eq!(answer["id"], id, "{answer}");
        answer
    }

    fn call(&mut self, name: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name": name, "arguments": arguments}))
    }

    /// End the input, wait for the program to end, and return its standard
    /// error. The lines still to come are read into `seen`.
    fn finish(mut self) -> String {
        drop(self.input.take());
        while let Ok(line) = self.lines.recv_timeout(WAIT) {
            self.seen.push(line);
        }
        let status = self.child.wait().unwrap();
        assert_eq!(status.code(), Some(0), "serve ends 0 at the end of input");
        let mut errors = String::new();
        std::io::Read::read_to_string(&mut self.child.stderr.take().unwrap(), &mut errors).unwrap();
        // Nothing but JSON-RPC on standard output, and no secret anywhere.
        for line in &self.seen {
            let message: Value = serde_json::from_str(line).expect("standard output is JSON");
            assert_eq!(message["jsonrpc"], "2.0", "{line}");
            assert!(!line.contains(SECRET), "{line}");
        }
        assert!(!errors.contains(SECRET), "{errors}");
        errors
    }
}

fn text_of(answer: &Value) -> String {
    answer["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("no text in {answer}"))
        .to_string()
}

fn proposal() -> Value {
    json!({
        "slug": "mayor-channel",
        "position": "Part 1a is built; Part 1b waits on its merge.",
        "proposal": "Merge part 1a now.\nIt changes no public contract.",
        "options": [
            {"label": "Merge now", "tradeoff": "Unblocks 1b."},
            {"label": "Wait a day", "tradeoff": "Costs a day."},
        ],
        "reason": "The review found nothing open.",
    })
}

// The protocol.

#[test]
fn server_discover_is_not_found_and_the_server_keeps_serving() {
    let mut server = Server::start(&base_env(Some("mayor")));

    let answer = server.request("server/discover", json!({"protocolVersion": "2026-07-28"}));
    assert_eq!(answer["error"]["code"], -32601);
    assert_eq!(answer["error"]["message"], "method not found");
    assert!(answer.get("result").is_none());

    let answer = server.request("initialize", json!({"protocolVersion": "2025-11-25"}));
    assert!(answer["result"].is_object(), "{answer}");
    server.finish();
}

#[test]
fn initialize_echoes_the_clients_protocol_version_and_names_the_server() {
    let mut server = Server::start(&base_env(Some("mayor")));
    for version in ["2025-11-25", "2024-11-05"] {
        let answer = server.request(
            "initialize",
            json!({
                "protocolVersion": version,
                "capabilities": {},
                "clientInfo": {"name": "claude-code", "version": "1"},
            }),
        );
        let result = &answer["result"];
        assert_eq!(result["protocolVersion"], version);
        assert_eq!(result["capabilities"], json!({"tools": {}}));
        assert_eq!(result["serverInfo"]["name"], "weforge-channel");
        assert_eq!(result["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
    }
    server.finish();
}

#[test]
fn a_string_id_is_answered_with_the_same_string() {
    let mut server = Server::start(&base_env(Some("mayor")));
    server.write(r#"{"jsonrpc":"2.0","id":"probe-1","method":"ping"}"#);
    let answer = server.read();
    assert_eq!(answer["id"], "probe-1");
    assert_eq!(answer["result"], json!({}));
    server.write(r#"{"jsonrpc":"2.0","id":"probe-2","method":"nonsense"}"#);
    let answer = server.read();
    assert_eq!(answer["id"], "probe-2");
    assert_eq!(answer["error"]["code"], -32601);
    server.finish();
}

#[test]
fn the_mayor_sees_the_escalate_tool_and_its_schema() {
    let mut server = Server::start(&base_env(Some("mayor")));

    let answer = server.request("tools/list", json!({}));

    let tools = answer["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1, "{answer}");
    assert_eq!(tools[0]["name"], "escalate");
    assert_eq!(tools[0]["inputSchema"], input_schema());
    let description = tools[0]["description"].as_str().unwrap();
    assert!(description.contains("proposal"), "{description}");
    assert!(description.contains("lazy consensus"), "{description}");
    assert!(description.contains("three doors"), "{description}");
    server.finish();
}

#[test]
fn anyone_else_sees_no_tool_and_a_call_is_an_error_naming_the_mayor() {
    for template in [Some("weforge-method.hand"), Some("mayorx"), Some(""), None] {
        let mut env = base_env(template);
        env.insert("GC_CITY".into(), "/nonexistent/city".into());
        env.insert(PING.into(), "/nonexistent/ping".into());
        let mut server = Server::start(&env);

        let listed = server.request("tools/list", json!({}));
        assert_eq!(listed["result"]["tools"], json!([]), "{template:?}");

        let answer = server.call("escalate", proposal());
        assert_eq!(answer["result"]["isError"], true, "{template:?}: {answer}");
        assert!(text_of(&answer).contains("Mayor"), "{}", text_of(&answer));
        server.finish();
    }
}

#[test]
fn an_unknown_tool_is_an_error_result_naming_it() {
    let mut server = Server::start(&base_env(Some("mayor")));
    let answer = server.call("rm-everything", json!({}));
    assert_eq!(answer["result"]["isError"], true, "{answer}");
    assert!(text_of(&answer).contains("rm-everything"));
    assert!(
        answer.get("error").is_none(),
        "a tool error is a result, not a JSON-RPC error"
    );
    server.finish();
}

#[test]
fn invalid_arguments_are_an_error_result_naming_the_field_and_create_nothing() {
    let mut env = base_env(Some("mayor"));
    // Nothing is reachable: an invalid proposal is refused before any of it.
    env.insert("GC_CITY".into(), "/nonexistent/city".into());
    env.insert(PING.into(), "/nonexistent/ping".into());
    let mut server = Server::start(&env);

    let mut hours = proposal();
    hours["deadline_hours"] = json!(12);
    let answer = server.call("escalate", hours);
    assert_eq!(answer["result"]["isError"], true, "{answer}");
    assert!(
        text_of(&answer).contains("deadline_hours"),
        "{}",
        text_of(&answer)
    );

    let mut one = proposal();
    one["options"] = json!([{"label": "Only", "tradeoff": "x"}]);
    let answer = server.call("escalate", one);
    assert!(text_of(&server_error(&answer)).contains("options"));

    let mut unknown = proposal();
    unknown["how_to_answer"] = json!("ring me");
    let answer = server.call("escalate", unknown);
    assert!(text_of(&server_error(&answer)).contains("how_to_answer"));

    // No arguments at all.
    let answer = server.request("tools/call", json!({"name": "escalate"}));
    assert_eq!(answer["result"]["isError"], true);
    assert!(text_of(&answer).contains("slug"), "{}", text_of(&answer));
    server.finish();
}

fn server_error(answer: &Value) -> Value {
    assert_eq!(answer["result"]["isError"], true, "{answer}");
    answer.clone()
}

#[test]
fn a_call_with_no_city_or_no_ping_file_is_an_error_result_naming_what_is_missing() {
    let mut server = Server::start(&base_env(Some("mayor")));
    let answer = server.call("escalate", proposal());
    assert_eq!(answer["result"]["isError"], true);
    assert!(text_of(&answer).contains("GC_CITY"), "{}", text_of(&answer));
    server.finish();

    let mut env = base_env(Some("mayor"));
    env.insert("GC_CITY".into(), "/nonexistent/city".into());
    let mut server = Server::start(&env);
    let answer = server.call("escalate", proposal());
    assert_eq!(answer["result"]["isError"], true);
    assert!(text_of(&answer).contains(PING), "{}", text_of(&answer));
    server.finish();
}

#[test]
fn a_missing_ping_file_is_an_error_result_naming_the_path() {
    let dir = TempDir::new().unwrap();
    let missing = dir.path().join("absent");
    let mut env = base_env(Some("mayor"));
    env.insert("GC_CITY".into(), "/nonexistent/city".into());
    env.insert(PING.into(), missing.display().to_string());
    let mut server = Server::start(&env);
    let answer = server.call("escalate", proposal());
    assert_eq!(answer["result"]["isError"], true);
    assert!(text_of(&answer).contains(&missing.display().to_string()));
    server.finish();
}

#[test]
fn a_notification_gets_no_answer() {
    let mut server = Server::start(&base_env(Some("mayor")));
    server.write(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    server
        .write(r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":7}}"#);
    server.write(r#"{"jsonrpc":"2.0","method":"nonsense/notification"}"#);
    // The next line out is the answer to the request that follows them.
    let answer = server.request("ping", json!({}));
    assert_eq!(answer["result"], json!({}));
    let errors = server.finish();
    assert_eq!(errors, "");
}

#[test]
fn a_line_that_is_not_json_is_a_parse_error_with_a_null_id() {
    let mut server = Server::start(&base_env(Some("mayor")));
    server.write("{this is not json");
    let answer = server.read();
    assert_eq!(answer["error"]["code"], -32700);
    assert_eq!(answer["id"], Value::Null);
    // And it keeps serving, blank lines and CRLF included.
    server.write("");
    server.write("\r");
    server.write("{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"ping\"}\r");
    let answer = server.read();
    assert_eq!(answer["id"], 9);
    server.finish();
}

#[test]
fn a_message_that_is_not_a_request_is_invalid() {
    let mut server = Server::start(&base_env(Some("mayor")));
    server.write(r#"{"jsonrpc":"2.0","id":4}"#);
    let answer = server.read();
    assert_eq!(answer["error"]["code"], -32600);
    assert_eq!(answer["id"], 4);
    server.write(r#"[1,2]"#);
    let answer = server.read();
    assert_eq!(answer["error"]["code"], -32600);
    assert_eq!(answer["id"], Value::Null);
    // A response from the client is not answered.
    server.write(r#"{"jsonrpc":"2.0","id":5,"result":{}}"#);
    let answer = server.request("ping", json!({}));
    assert_eq!(answer["result"], json!({}));
    server.finish();
}

#[test]
fn the_server_ends_with_its_input() {
    let server = Server::start(&base_env(Some("mayor")));
    let errors = server.finish();
    assert_eq!(errors, "");
}

// Calls that send: a real store, the real curl and a stub endpoint.

struct Sending {
    env: HashMap<String, String>,
    city: RealCity,
    stub: StubEndpoint,
    _dir: TempDir,
}

impl Sending {
    fn new() -> Sending {
        let city = RealCity::new();
        let stub = StubEndpoint::new();
        let dir = TempDir::new().unwrap();
        let ping_file = stub.ping_file(dir.path(), SECRET);
        let mut env = base_env(Some("mayor"));
        env.insert("GC_CITY".into(), city.path.display().to_string());
        env.insert(PING.into(), ping_file.display().to_string());
        env.insert("HOME".into(), city.path.display().to_string());
        Sending {
            env,
            city,
            stub,
            _dir: dir,
        }
    }

    fn store(&self) -> Store {
        let env: HashMap<OsString, OsString> = self
            .env
            .iter()
            .map(|(key, value)| (OsString::from(key), OsString::from(value)))
            .collect();
        Store::new(Path::new(&self.city.path), &env)
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_valid_call_creates_the_bead_and_answers_the_receipt_in_both_forms() {
    let sending = Sending::new();
    let mut server = Server::start(&sending.env);

    let answer = server.call("escalate", proposal());

    let beads = sending.store().open_escalations().unwrap();
    assert_eq!(beads.len(), 1);
    let id = &beads[0].id;
    assert_eq!(
        beads[0].title,
        "Proposal: mayor-channel: Merge part 1a now."
    );
    let result = &answer["result"];
    assert_eq!(result["isError"], false, "{answer}");
    assert_eq!(
        result["content"],
        json!([{
            "type": "text",
            "text": format!("bead {id}; deadline 2026-11-10T18:00:00Z; delivered"),
        }])
    );
    assert_eq!(
        result["structuredContent"],
        json!({"bead": id, "deadline": "2026-11-10T18:00:00Z", "delivery": "delivered"})
    );
    let requests = sending.stub.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].path, format!("/ping/{SECRET}/fail"));
    assert_eq!(requests[1].body, beads[0].description);
    // The caller's own actor wrote the bead.
    let shown = sending.city.bd_as("mayor", &["show", id]);
    assert_eq!(shown[0]["created_by"], "mayor");

    // The same call again is the same bead and pings nothing more.
    let again = server.call("escalate", proposal());
    assert_eq!(again["result"]["structuredContent"]["bead"], json!(id));
    assert_eq!(sending.stub.requests().len(), 2);
    server.finish();
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_that_waits_answers_no_deadline() {
    let sending = Sending::new();
    let mut server = Server::start(&sending.env);

    let answer = server.call(
        "escalate",
        json!({
            "slug": "mayor-channel",
            "position": "The deploy waits.",
            "proposal": "Restart the host after the deploy.",
            "waits": true,
        }),
    );

    let result = &answer["result"];
    assert_eq!(result["isError"], false, "{answer}");
    assert!(
        text_of(&answer).ends_with("; deadline none; delivered"),
        "{}",
        text_of(&answer)
    );
    assert_eq!(result["structuredContent"]["deadline"], Value::Null);
    server.finish();
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_ping_that_fails_is_a_queued_receipt_not_an_error() {
    let sending = Sending::new();
    sending.stub.answer_always(404);
    let mut server = Server::start(&sending.env);

    let answer = server.call("escalate", proposal());

    assert_eq!(answer["result"]["isError"], false, "{answer}");
    assert!(
        text_of(&answer).ends_with("; queued"),
        "{}",
        text_of(&answer)
    );
    assert_eq!(answer["result"]["structuredContent"]["delivery"], "queued");
    assert_eq!(sending.store().open_escalations().unwrap().len(), 1);
    server.finish();
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_refused_call_creates_nothing_and_pings_nothing() {
    let sending = Sending::new();
    let mut server = Server::start(&sending.env);

    let mut hours = proposal();
    hours["deadline_hours"] = json!(12);
    let answer = server.call("escalate", hours);
    assert_eq!(answer["result"]["isError"], true, "{answer}");
    assert!(text_of(&answer).contains("deadline_hours"));
    server.finish();

    // And a refused caller, with everything else in order.
    let mut env = sending.env.clone();
    env.insert("GC_TEMPLATE".into(), "weforge-method.hand".into());
    let mut server = Server::start(&env);
    let answer = server.call("escalate", proposal());
    assert_eq!(answer["result"]["isError"], true);
    server.finish();

    assert!(sending.store().open_escalations().unwrap().is_empty());
    assert!(sending.stub.requests().is_empty());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_city_that_is_not_a_store_is_an_error_result() {
    let sending = Sending::new();
    let empty = TempDir::new().unwrap();
    let mut env = sending.env.clone();
    env.insert("GC_CITY".into(), empty.path().display().to_string());
    let mut server = Server::start(&env);
    let answer = server.call("escalate", proposal());
    assert_eq!(answer["result"]["isError"], true, "{answer}");
    assert!(text_of(&answer).contains("store"), "{}", text_of(&answer));
    server.finish();
}
