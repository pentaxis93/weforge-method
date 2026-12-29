//! The Mayor's and the liaison's MCP server: newline-delimited JSON-RPC 2.0
//! over standard input and output, with two tools, `escalate` for the Mayor
//! and `alert` for the liaison, each offered to its session alone.
//!
//! Claude Code's sequence is a `server/discover` probe (answered "method not
//! found", as any unknown request is), `initialize`, `notifications/initialized`,
//! `tools/list` and `tools/call`. Nothing but JSON-RPC goes to the output.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::message::{Alert, DEADLINE_FIELDS, Proposal, alert_input_schema, input_schema};
use super::{Context, PING_VARIABLE, alert, send};
use crate::clock;
use crate::settings::{self, Span};

type Env = HashMap<OsString, OsString>;

/// The protocol version answered to a client that names none.
const DEFAULT_PROTOCOL: &str = "2025-11-25";

/// The template of the Mayor's session; only it is given the tool.
const MAYOR: &str = "mayor";

/// The last element of the liaison's template, whatever pack names it.
const LIAISON: &str = "liaison";

const TOOL: &str = "escalate";
const ALERT: &str = "alert";

const ALERT_DESCRIPTION: &str = "Push the button: send the operator's phone a line of your own, and optionally a proposal's rendering with it. \
With bead (an open escalation bead's ID), the proposal is delivered with your line above it and recorded as delivered by you, once: a proposal already delivered sends nothing and says when and by whom. \
Where its record or due date cannot be read, its text promises a silence and it holds no deadline, or it has lapsed, only your line is sent, nothing is recorded and the answer says so. \
With bead and in_conversation, you record that the proposal is on its way to the operator without a ring, through their project or in your conversation, and nothing is sent; where that renewed its deadline or left it waiting for their answer, the answer says so and you pass that on with the proposal. \
Without bead, only your line is sent, for something worth the operator's attention that is no proposal; a line that names a relative day, such as today or tomorrow, is refused. \
The line is one to six lines: what is asked and why it needs the operator.";

const DOORS: &str = "For the three doors only: (1) a real trade-off the spec did not settle, whose wrong answer is costly to undo; \
(2) a situation the plan did not foresee that stops a feature and that you cannot clear yourself; \
(3) an act only a hand outside the city can do. \
Not for an approval, progress, a parked build you can resume, a gate's question, or anything a briefing covers. \
The first option is your proposal and your default. Returns the escalation bead's ID and the deadline.";

/// The city's `proposal_deadline`, or `None` where the environment names no
/// city.
fn deadline_line(env: &Env) -> Option<Option<Span>> {
    env.get(&OsString::from("GC_CITY"))
        .filter(|city| !city.is_empty())
        .map(|city| {
            settings::load_or_report(Path::new(city))
                .autonomy
                .proposal_deadline
        })
}

/// The tool's input: with no line there is no deadline, so none has a floor.
fn schema(env: &Env) -> Value {
    let mut schema = input_schema();
    if !matches!(deadline_line(env), Some(Some(_)))
        && let Some(hours) = schema["properties"]["deadline_hours"].as_object_mut()
    {
        hours.remove("minimum");
    }
    schema
}

/// The tool's description, which says that silence is consent, and when, only
/// where the city's `proposal_deadline` is set.
fn description(env: &Env) -> String {
    match deadline_line(env).flatten() {
        Some(line) => format!(
            "Send the operator a proposal under lazy consensus: you intend to do X, and unless the operator objects by the deadline, you proceed. \
This city sets proposal_deadline: silence is consent once {} has passed, or sooner where you shorten it with a reason, never under 24 hours. A proposal that touches the operator's money, their accounts, a public commitment, or what cannot be undone is sent with `waits`. {DOORS}",
            line.text
        ),
        None => format!(
            "Send the operator a proposal: you intend to do X. \
This city sets no proposal_deadline, so silence is not consent: every proposal waits for the operator's answer, whatever deadline you give. {DOORS}"
        ),
    }
}

/// Serve until the end of `input`. `env` is the session's environment:
/// `GC_ALIAS` and `GC_TEMPLATE` say who it is, `GC_CITY` names the city, and the ping
/// variable, or else the city's settings file, the file that holds the check's
/// URL.
pub fn serve(mut input: impl BufRead, mut output: impl Write, env: &Env) -> io::Result<()> {
    let mut line = Vec::new();
    loop {
        line.clear();
        if input.read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        let text = String::from_utf8_lossy(&line);
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        if let Some(answer) = handle(text, env) {
            writeln!(output, "{answer}")?;
            output.flush()?;
        }
    }
}

fn answer(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn failure(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The answer to one line, or none: a notification, or a response from the
/// client, is not answered.
fn handle(text: &str, env: &Env) -> Option<Value> {
    let Ok(message) = serde_json::from_str::<Value>(text) else {
        return Some(failure(Value::Null, -32700, "parse error"));
    };
    let Some(object) = message.as_object() else {
        return Some(failure(Value::Null, -32600, "invalid request"));
    };
    let id = object.get("id").cloned();
    let Some(method) = object.get("method").and_then(Value::as_str) else {
        if object.contains_key("result") || object.contains_key("error") {
            return None;
        }
        return Some(failure(
            id.unwrap_or(Value::Null),
            -32600,
            "invalid request",
        ));
    };
    let id = id?;
    let params = object.get("params").unwrap_or(&Value::Null);
    Some(match method {
        "initialize" => answer(id, initialize(params)),
        "tools/list" => answer(id, list(env)),
        "tools/call" => answer(id, call(params, env)),
        "ping" => answer(id, json!({})),
        _ => failure(id, -32601, "method not found"),
    })
}

fn initialize(params: &Value) -> Value {
    json!({
        "protocolVersion": params
            .get("protocolVersion")
            .and_then(Value::as_str)
            .unwrap_or(DEFAULT_PROTOCOL),
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "weforge-channel", "version": env!("CARGO_PKG_VERSION")},
    })
}

/// Whether the session is the Mayor's: by its alias, or by its template,
/// which names the pack's binding where the agent arrives from a pack.
fn is_mayor(env: &Env) -> bool {
    let value = |name: &str| {
        env.get(&OsString::from(name))
            .and_then(|value| value.to_str())
    };
    value("GC_ALIAS") == Some(MAYOR)
        || value("GC_TEMPLATE").is_some_and(crate::standing::is_mayor_template)
}

/// Whether the session is the liaison's: its template's last dot-separated
/// element is `liaison`.
fn is_liaison(env: &Env) -> bool {
    env.get(&OsString::from("GC_TEMPLATE"))
        .and_then(|template| template.to_str())
        .is_some_and(|template| template.rsplit('.').next() == Some(LIAISON))
}

fn list(env: &Env) -> Value {
    if is_mayor(env) {
        json!({"tools": [{
            "name": TOOL,
            "description": description(env),
            "inputSchema": schema(env),
        }]})
    } else if is_liaison(env) {
        json!({"tools": [{
            "name": ALERT,
            "description": ALERT_DESCRIPTION,
            "inputSchema": alert_input_schema(),
        }]})
    } else {
        json!({"tools": []})
    }
}

/// A tool's failure: a result, not a JSON-RPC error, so that the model reads it.
fn tool_error(text: impl std::fmt::Display) -> Value {
    json!({
        "content": [{"type": "text", "text": text.to_string()}],
        "isError": true,
    })
}

fn call(params: &Value, env: &Env) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let arguments = match params.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(arguments) => arguments.clone(),
    };
    match name {
        TOOL if !is_mayor(env) => {
            tool_error("escalate is the Mayor's tool: this session is not the Mayor")
        }
        TOOL => escalate(&arguments, env),
        ALERT if !is_liaison(env) => {
            tool_error("alert is the liaison's tool: this session is not the liaison")
        }
        ALERT => push_button(&arguments, env),
        _ if !is_mayor(env) && !is_liaison(env) => {
            tool_error("escalate is the Mayor's tool: this session is not the Mayor")
        }
        _ => tool_error(format!("unknown tool {name:?}")),
    }
}

/// What a send needs of the session's environment: the city, the clock and the
/// ping file where one is configured, or the tool error that says which is
/// missing.
fn context(env: &Env) -> Result<Context, Value> {
    let non_empty = |name: &str| {
        env.get(&OsString::from(name))
            .filter(|value| !value.is_empty())
            .cloned()
    };
    let Some(city) = non_empty("GC_CITY") else {
        return Err(tool_error("GC_CITY is not set: it names the city"));
    };
    let city = PathBuf::from(city);
    let settings = settings::load_or_report(&city);
    let from_file = settings.channel.escalation_ping.as_ref();
    let ping_file = settings::integration(env, PING_VARIABLE, from_file);
    let now = clock::now(env).map_err(tool_error)?;
    Ok(Context {
        city,
        ping_file,
        env: env.clone(),
        now,
    })
}

/// The liaison's button: one line of text, as `escalate` answers one.
fn push_button(arguments: &Value, env: &Env) -> Value {
    let request = match Alert::from_tool(arguments) {
        Ok(request) => request,
        Err(invalid) => return tool_error(format!("invalid arguments: {invalid}")),
    };
    let context = match context(env) {
        Ok(context) => context,
        Err(error) => return error,
    };
    match alert(&request, &context) {
        Ok(outcome) => json!({
            "content": [{"type": "text", "text": outcome.to_string()}],
            "isError": false,
        }),
        Err(error) => tool_error(error),
    }
}

fn escalate(arguments: &Value, env: &Env) -> Value {
    // In a city with no line a deadline that is asked for is dropped before it
    // could be refused.
    let mut arguments = arguments.clone();
    if matches!(deadline_line(env), Some(None))
        && let Some(object) = arguments.as_object_mut()
    {
        for field in DEADLINE_FIELDS {
            object.remove(field);
        }
    }
    let proposal = match Proposal::from_tool(&arguments) {
        Ok(proposal) => proposal,
        Err(invalid) => return tool_error(format!("invalid arguments: {invalid}")),
    };
    let context = match context(env) {
        Ok(context) => context,
        Err(error) => return error,
    };

    let receipt = match send(&proposal, &context) {
        Ok(receipt) => receipt,
        Err(error) => return tool_error(error),
    };
    let deadline = receipt.deadline.map(|deadline| deadline.to_string());
    json!({
        "content": [{
            "type": "text",
            "text": format!(
                "bead {}; deadline {}; {}",
                receipt.bead,
                receipt.deadline_text(),
                receipt.delivery
            ),
        }],
        "structuredContent": {
            "bead": receipt.bead,
            "deadline": deadline,
            "delivery": receipt.delivery.to_string(),
        },
        "isError": false,
    })
}
