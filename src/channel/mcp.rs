//! The Mayor's MCP server: newline-delimited JSON-RPC 2.0 over standard input
//! and output, with one tool, `escalate`.
//!
//! Claude Code's sequence is a `server/discover` probe (answered "method not
//! found", as any unknown request is), `initialize`, `notifications/initialized`,
//! `tools/list` and `tools/call`. Nothing but JSON-RPC goes to the output.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use serde_json::{Value, json};

use super::message::{Proposal, input_schema};
use super::{Context, PING_VARIABLE, send};
use crate::clock;

type Env = HashMap<OsString, OsString>;

/// The protocol version answered to a client that names none.
const DEFAULT_PROTOCOL: &str = "2025-11-25";

/// The template of the Mayor's session; only it is given the tool.
const MAYOR: &str = "mayor";

const TOOL: &str = "escalate";

const TOOL_DESCRIPTION: &str = "Send the operator a proposal under lazy consensus: you intend to do X, and unless the operator objects by the deadline, you proceed. \
For the three doors only: (1) a real trade-off the spec did not settle, whose wrong answer is costly to undo; \
(2) a situation the plan did not foresee that stops a change and that you cannot clear yourself; \
(3) an act only a hand outside the city can do. \
Not for an approval, progress, a parked build you can resume, a gate's question, or anything a briefing covers. \
The first option is your proposal and your default. Returns the escalation bead's ID and the deadline.";

/// Serve until the end of `input`. `env` is the session's environment:
/// `GC_TEMPLATE` says who it is, `GC_CITY` names the city and the ping
/// variable the file that holds the check's URL.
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

fn is_mayor(env: &Env) -> bool {
    env.get(&OsString::from("GC_TEMPLATE"))
        .is_some_and(|template| template == MAYOR)
}

fn list(env: &Env) -> Value {
    if is_mayor(env) {
        json!({"tools": [{
            "name": TOOL,
            "description": TOOL_DESCRIPTION,
            "inputSchema": input_schema(),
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
    if !is_mayor(env) {
        return tool_error("escalate is the Mayor's tool: this session is not the Mayor");
    }
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    if name != TOOL {
        return tool_error(format!("unknown tool {name:?}"));
    }
    let arguments = match params.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(arguments) => arguments.clone(),
    };
    let proposal = match Proposal::from_tool(&arguments) {
        Ok(proposal) => proposal,
        Err(invalid) => return tool_error(format!("invalid arguments: {invalid}")),
    };

    let non_empty = |name: &str| {
        env.get(&OsString::from(name))
            .filter(|value| !value.is_empty())
            .cloned()
    };
    let Some(city) = non_empty("GC_CITY") else {
        return tool_error("GC_CITY is not set: it names the city");
    };
    let Some(ping_file) = non_empty(PING_VARIABLE) else {
        return tool_error(format!(
            "{PING_VARIABLE} is not set: it names the ping file"
        ));
    };
    let now = match clock::now(env) {
        Ok(now) => now,
        Err(error) => return tool_error(error),
    };

    let receipt = match send(
        &proposal,
        &Context {
            city: PathBuf::from(city),
            ping_file: PathBuf::from(ping_file),
            env: env.clone(),
            now,
        },
    ) {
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
                deadline.as_deref().unwrap_or("none"),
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
