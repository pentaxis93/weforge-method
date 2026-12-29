//! Admission and its record at the harnesses' agent tools. A failure to evaluate
//! leaves the original call alone; only an evaluated policy decision denies it.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::capacity::table::{self, Class, Table, same_model};
use crate::capacity::{self, Env};
use crate::clock::Utc;

use super::resolve::{self, Resolved};
use super::{
    EFFORTS, KINDS, RUN_ID_ENV, SHORT_NAMES, may_give, privileged, record, short_name, tier_name,
};

const CODEX_EFFORTS: [&str; 7] = ["none", "minimal", "low", "medium", "high", "xhigh", "max"];

#[derive(Clone, Default)]
struct Context {
    dir: Option<PathBuf>,
    event: Value,
}

/// What the worker tells the hook: a refusal the moment it is decided, and
/// then the evaluation's end.
enum Message {
    Refused(Value),
    Done(Result<Option<Value>, String>),
}

/// Run the hook within five seconds, including stdin, file reads and locks.
/// The last 100ms is reserved for best-effort failure recording. The binary
/// exits after this returns, so a stalled worker cannot hold the hook open.
///
/// A refusal decided within the bound is answered at once, before its line
/// is written, since a harness lets a call the hook does not answer through:
/// a record that outlasts the bound must not turn a refusal into a call that
/// runs. One decided once the hook has stopped listening, at the bound, is
/// not answered, and its line is not written. Any other answer is published only once its line is written.
pub fn run(city: Option<PathBuf>, env: &Env) -> i32 {
    let deadline = Instant::now() + Duration::from_millis(4900);
    // The worker starts no write that uses a move this close to the bound,
    // so that one it starts is over, and answered, before the hook stops.
    let worker_until = deadline - Duration::from_millis(200);
    let context = Arc::new(Mutex::new(Context::default()));
    let (sender, receiver) = mpsc::channel();
    let worker_context = Arc::clone(&context);
    let worker_env = env.clone();
    let refusals = sender.clone();
    // Whether the hook still listens for a refusal. The worker sends one only
    // while it holds this open, and the hook closes it at the bound and then
    // prints what was sent, so every refusal sent is answered.
    let listening = Arc::new(Mutex::new(true));
    let worker_listening = Arc::clone(&listening);
    let worker = std::thread::Builder::new().spawn(move || {
        let refuse = |answer: &Value| {
            let open = worker_listening.lock().unwrap_or_else(|e| e.into_inner());
            *open && refusals.send(Message::Refused(answer.clone())).is_ok()
        };
        let result = evaluate(
            city.as_deref(),
            &worker_env,
            &worker_context,
            worker_until,
            &refuse,
        );
        let _ = sender.send(Message::Done(result));
    });
    let mut refused = false;
    let mut unanswered = None;
    let mut timed_out = false;
    let result = match worker {
        Ok(_) => loop {
            match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Message::Refused(answer)) => {
                    unanswered = answer_now(&answer).err();
                    refused = true;
                }
                Ok(Message::Done(result)) => break result,
                Err(error) => {
                    timed_out = true;
                    let mut open = listening.lock().unwrap_or_else(|e| e.into_inner());
                    *open = false;
                    while let Ok(message) = receiver.try_recv() {
                        if let Message::Refused(answer) = message {
                            unanswered = answer_now(&answer).err();
                            refused = true;
                        }
                    }
                    break Err(format!("hook did not finish within its bound: {error}"));
                }
            }
        },
        Err(error) => Err(format!("cannot start the policy hook: {error}")),
    };
    // At the bound the worker may still be writing the refusal's line, and a
    // record that failed may have failed after its line was appended, so the
    // failure says only that the record did not finish.
    let not_recorded = if timed_out {
        "the refusal's record did not finish within the bound"
    } else {
        "the refusal's record failed"
    };
    let failure = match (result, unanswered) {
        (Ok(Some(answer)), None) if !refused => answer_now(&answer).err(),
        (Ok(_), unanswered) => unanswered,
        (Err(reason), Some(unanswered)) => {
            eprintln!("policy: and {not_recorded}: {reason}");
            Some(format!("{unanswered}; and {not_recorded}: {reason}"))
        }
        (Err(reason), None) if refused => {
            eprintln!("policy: the call is refused, but {not_recorded}: {reason}");
            Some(format!(
                "the call was refused, but {not_recorded}: {reason}"
            ))
        }
        (Err(reason), None) => {
            eprintln!("policy: the policy did not answer: {reason}");
            Some(reason)
        }
    };
    if let Some(reason) = failure {
        let snapshot = context.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let failure_env = env.clone();
        let (done, wait) = mpsc::channel();
        let _ = std::thread::Builder::new().spawn(move || {
            if let Some(dir) = snapshot.dir
                && let Ok(now) = Utc::now(&failure_env)
            {
                let mut line = base_record(&snapshot.event, &failure_env, now, "failure");
                line["reason"] = reason.into();
                let _ = record::append(&dir, &[line], now);
            }
            let _ = done.send(());
        });
        let _ = wait.recv_timeout(Duration::from_millis(100));
    }
    0
}

/// Print the hook's answer and flush it, so that it is out before the
/// process can be stopped. An answer that cannot be written is told on
/// standard error, and returned as the failure to record.
fn answer_now(answer: &Value) -> Result<(), String> {
    let mut out = io::stdout().lock();
    writeln!(out, "{answer}")
        .and_then(|()| out.flush())
        .map_err(|error| {
            let reason = format!("the decision could not be answered: {error}");
            eprintln!("policy: {reason}");
            reason
        })
}

/// Write a decision's line, answering a refusal first (see [`run`]). A
/// refusal the hook no longer listens for is not answered, so its line is
/// not written: the log would say a call was refused that ran.
fn record_decision(
    dir: &Path,
    answer: Option<&Value>,
    line: Value,
    now: Utc,
    refuse: &dyn Fn(&Value) -> bool,
) -> Result<(), String> {
    if let Some(answer) = answer
        && answer["hookSpecificOutput"]["permissionDecision"] == "deny"
        && !refuse(answer)
    {
        return Err("the refusal was decided after the bound and not answered".into());
    }
    record::append(dir, &[line], now).map_err(|error| format!("cannot record policy: {error}"))
}

fn evaluate(
    city: Option<&Path>,
    env: &Env,
    context: &Mutex<Context>,
    until: Instant,
    refuse: &dyn Fn(&Value) -> bool,
) -> Result<Option<Value>, String> {
    let city = capacity::city(city, env)?;
    let path = city.join("capacity.toml");
    // Missing policy is intentional and silent, unlike unreadable policy.
    match fs::metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
        Ok(_) => (),
    }
    // Recover the log directory even when another table field is invalid.
    if let Ok(text) = fs::read_to_string(&path)
        && let Ok(raw) = toml::from_str::<toml::Table>(&text)
        && let Some(dir) = raw.get("dir").and_then(toml::Value::as_str)
    {
        context.lock().unwrap_or_else(|e| e.into_inner()).dir = Some(city.join(dir));
    }
    let table = table::load(&city)?;
    context.lock().unwrap_or_else(|e| e.into_inner()).dir = Some(table.dir(&city));
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| error.to_string())?;
    let event: Value =
        serde_json::from_str(&input).map_err(|error| format!("invalid hook JSON: {error}"))?;
    context.lock().unwrap_or_else(|e| e.into_inner()).event = event.clone();
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let tool = event["tool_name"].as_str().unwrap_or("");
    let (answer, line) = match event["hook_event_name"].as_str() {
        Some("PreToolUse") if tool == "Bash" => {
            let command = event["tool_input"]["command"]
                .as_str()
                .ok_or("Bash has no command text")?;
            let Some(provider) = super::shell::harness(command) else {
                return Ok(None);
            };
            let mut line = base_record(&event, env, now, "refused");
            line["provider"] = provider.into();
            denial(line, "start a harness with gc weforge-method policy run <kind> --provider <provider> -- <arguments>".into())
        }
        Some("PreToolUse") if tool == "Workflow" => {
            return workflow(&table, &city, env, now, &event, refuse);
        }
        Some("PreModelSwitch") => {
            let mut line = base_record(&event, env, now, "switch");
            line["from_model"] = event["from_model"].clone();
            line["to_model"] = event["to_model"].clone();
            (None, line)
        }
        Some("PreToolUse")
            if tool == "Agent"
                && event["tool_input"]["subagent_type"] == "weforge-method-judgement"
                && crate::models::in_force::active(&city)? =>
        {
            // Until this hook goes, let Claude's new definition bind judgement.
            if event["tool_input"]["model"].is_null() && event["tool_input"]["effort"].is_null() {
                return Ok(None);
            }
            denial(
                base_record(&event, env, now, "refused"),
                "Use the judgement agent's own model and effort.".into(),
            )
        }
        Some("PreToolUse") if tool == "Agent" || tool.ends_with("spawn_agent") => {
            let provider = if tool == "Agent" { "claude" } else { "codex" };
            return admit_and_record(&table, &city, env, now, &event, provider, until, refuse);
        }
        Some("PostToolUse") if tool == "Agent" => {
            let mut line = base_record(&event, env, now, "ran");
            line["provider"] = "claude".into();
            line["model"] = event["tool_response"]["resolvedModel"].clone();
            (None, line)
        }
        Some("SubagentStart") => {
            let mut line = base_record(&event, env, now, "ran");
            line["provider"] = "codex".into();
            line["model"] = event["model"].clone();
            line["child"] = event["agent_id"].clone();
            line["agent_path"] = event["agent_path"].clone();
            (None, line)
        }
        Some("SessionStart") => {
            let mut line = base_record(&event, env, now, "session");
            line["model"] = event["model"].clone();
            line["provider"] = env_text(env, "GC_PROVIDER")
                .map(Value::from)
                .unwrap_or(Value::Null);
            if let Some(run) = env_text(env, RUN_ID_ENV) {
                line["run"] = run.into();
            }
            (None, line)
        }
        _ => return Ok(None),
    };
    record_decision(&table.dir(&city), answer.as_ref(), line, now, refuse)?;
    Ok(answer)
}

fn env_text<'a>(env: &'a Env, key: &str) -> Option<&'a str> {
    env.get(OsStr::new(key)).and_then(|value| value.to_str())
}

fn workflow(
    table: &Table,
    city: &Path,
    env: &Env,
    now: Utc,
    event: &Value,
    refuse: &dyn Fn(&Value) -> bool,
) -> Result<Option<Value>, String> {
    let script = event["tool_input"]["script"]
        .as_str()
        .ok_or("Workflow has no script text")?;
    let literals = regex::Regex::new(r#"\b(model|effort)\s*:\s*(?:'([^']*)'|"([^"]*)")"#)
        .expect("fixed workflow literal pattern");
    let provider = env_text(env, "GC_PROVIDER").unwrap_or("claude");
    let floor = resolve::resolve(table, city, "research", Some(provider), None)?;
    let mut models = Vec::new();
    let mut efforts = Vec::new();
    let mut exceeds = false;
    for captures in literals.captures_iter(script) {
        let value = captures
            .get(2)
            .or_else(|| captures.get(3))
            .unwrap()
            .as_str();
        if &captures[1] == "model" {
            models.push(value);
            exceeds |=
                model_class(table, provider, value, true).is_none_or(|class| class > floor.tier);
        } else {
            efforts.push(value);
            exceeds |= EFFORTS
                .iter()
                .position(|effort| *effort == value)
                .is_none_or(|index| {
                    index
                        > EFFORTS
                            .iter()
                            .position(|effort| *effort == floor.effort)
                            .unwrap()
                });
        }
    }
    if models.is_empty() && efforts.is_empty() {
        return Ok(None);
    }
    let mut line = base_record(event, env, now, "workflow");
    line["models"] = json!(models);
    line["efforts"] = json!(efforts);
    line["provider"] = provider.into();
    line["kind"] = "research".into();
    line["tier"] = tier_name(floor.tier).into();
    let (answer, line) = if exceeds && !privileged(env) {
        deny(
            line,
            &floor,
            city,
            "start work of another kind with the Agent tool and its weforge-method-<kind> type",
        )
    } else {
        (None, line)
    };
    record_decision(&table.dir(city), answer.as_ref(), line, now, refuse)?;
    Ok(answer)
}

fn base_record(event: &Value, env: &Env, now: Utc, door: &str) -> Value {
    let mut line = json!({
        "at": now.to_string(), "door": door,
        "session": event["session_id"], "call": event["tool_use_id"],
        "alias": env_text(env, "GC_ALIAS"), "template": env_text(env, "GC_TEMPLATE"),
        "work_dir": event["cwd"],
    });
    if let Some(task_name) = event["tool_input"].get("task_name") {
        line["task_name"] = task_name.clone();
    }
    line
}

fn admit(
    table: &Table,
    city: &Path,
    env: &Env,
    now: Utc,
    event: &Value,
    provider: &str,
    moved: Option<&record::PendingMove>,
) -> Result<(Option<Value>, Value), String> {
    let mut input = event["tool_input"]
        .as_object()
        .ok_or("hook has no tool_input object")?
        .clone();
    let (kind_key, effort_key) = if provider == "claude" {
        ("subagent_type", "effort")
    } else {
        ("agent_type", "reasoning_effort")
    };
    let agent_type = input
        .get(kind_key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let pack_kind = agent_type
        .strip_prefix("weforge-method-")
        .filter(|kind| KINDS.contains(kind));
    let kind = pack_kind.unwrap_or("research");
    let mut resolved = resolve::resolve(table, city, kind, Some(provider), None)?;
    let mut line = base_record(event, env, now, "agent");
    line["kind"] = kind.into();
    line["tier"] = tier_name(resolved.tier).into();
    line["provider"] = provider.into();
    if let Err(reason) = may_give(env, kind) {
        return Ok(deny(line, &resolved, city, reason));
    }
    if let Some(moved) = moved {
        resolved = resolve::resolve(table, city, kind, Some(provider), Some(moved.direction))?;
        line["tier"] = tier_name(resolved.tier).into();
        line["moved"] = serde_json::to_value(moved.direction).map_err(|error| error.to_string())?;
    }
    if provider == "codex"
        && pack_kind.is_none()
        && let Some(settings) = codex_agent(&agent_type, event, env)?
    {
        for (file_key, call_key) in [("model", "model"), ("model_reasoning_effort", effort_key)] {
            if let Some(value) = settings.get(file_key) {
                let value = value
                    .as_str()
                    .ok_or_else(|| format!("agent file {file_key} is not text"))?;
                input.insert(call_key.into(), value.into());
            }
        }
    }
    let fork = provider == "claude" && agent_type == "fork";
    let requested = if fork {
        Some(fork_model(event)?)
    } else {
        input
            .get("model")
            .filter(|value| !value.is_null())
            .map(|value| value.as_str().map(str::to_owned).ok_or("model is not text"))
            .transpose()?
    };
    let class = match requested.as_deref() {
        None => resolved.tier,
        Some(model) => match model_class(table, provider, model, fork) {
            Some(class) if class <= resolved.tier => class,
            _ => {
                return Ok(deny(
                    line,
                    &resolved,
                    city,
                    if fork {
                        "fork uses the session's model; use a weforge-method-<kind> agent type"
                    } else {
                        "the requested model exceeds the kind's tier or is not in the table"
                    },
                ));
            }
        },
    };
    let model =
        resolve::model_at(table, class, provider).ok_or("the requested class has no model")?;
    let class_effort = model.effort.as_str();
    let efforts: &[&str] = if provider == "codex" {
        &CODEX_EFFORTS
    } else {
        &EFFORTS
    };
    let effort = match input.get(effort_key).filter(|value| !value.is_null()) {
        None => class_effort,
        Some(value) => {
            let effort = value.as_str().ok_or("effort is not text")?;
            match (
                efforts.iter().position(|&e| e == effort),
                efforts.iter().position(|&e| e == class_effort),
            ) {
                (Some(requested), Some(limit)) if requested <= limit => effort,
                _ => {
                    return Ok(deny(
                        line,
                        &resolved,
                        city,
                        "the requested effort exceeds the model's effort or is unknown",
                    ));
                }
            }
        }
    }
    .to_owned();
    let call_model = if provider == "claude" {
        short_name(class)
    } else {
        &model.id
    };
    input.insert("model".into(), call_model.into());
    input.insert(effort_key.into(), effort.clone().into());
    line["model"] = model.id.clone().into();
    line["effort"] = effort.into();
    let answer = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "updatedInput": input}});
    Ok((Some(answer), line))
}

#[allow(clippy::too_many_arguments)]
fn admit_and_record(
    table: &Table,
    city: &Path,
    env: &Env,
    now: Utc,
    event: &Value,
    provider: &str,
    until: Instant,
    refuse: &dyn Fn(&Value) -> bool,
) -> Result<Option<Value>, String> {
    let dir = table.dir(city);
    if env_text(env, "GC_ALIAS") == Some("mayor") {
        let kind_key = if provider == "claude" {
            "subagent_type"
        } else {
            "agent_type"
        };
        let kind = event["tool_input"][kind_key]
            .as_str()
            .and_then(|name| name.strip_prefix("weforge-method-"))
            .filter(|kind| KINDS.contains(kind))
            .unwrap_or("research");
        // The Mayor's calls are decided under the moves lock, so a hook that
        // held it while its line waited would leave the next one undecided
        // past the bound. Only an admission that uses a move writes its line
        // there, so that a move is never used by a call with no line, and it
        // lets the lock go while the log is busy (`record::append_held`).
        let (answer, unwritten) = record::take_if(
            &dir,
            kind,
            now,
            event["tool_use_id"].as_str(),
            until,
            |moved| {
                let (answer, line) = admit(table, city, env, now, event, provider, moved)
                    .map_err(io::Error::other)?;
                if moved.is_some() && line["door"] == "agent" {
                    record::append_held(&dir, &[line], now, until)?;
                    return Ok(((answer, None), true));
                }
                Ok(((answer, Some(line)), false))
            },
        )
        .map_err(|error| error.to_string())?;
        if let Some(line) = unwritten {
            record_decision(&dir, answer.as_ref(), line, now, refuse)?;
        }
        Ok(answer)
    } else {
        let (answer, line) = admit(table, city, env, now, event, provider, None)?;
        record_decision(&dir, answer.as_ref(), line, now, refuse)?;
        Ok(answer)
    }
}

fn deny(line: Value, resolved: &Resolved, city: &Path, why: &str) -> (Option<Value>, Value) {
    let reason = format!(
        "kind {} takes the {} tier in {}; {why}. The Mayor has the one-tier move.",
        resolved.kind,
        tier_name(resolved.tier),
        city.join("capacity.toml").display()
    );
    denial(line, reason)
}

fn denial(mut line: Value, reason: String) -> (Option<Value>, Value) {
    line["door"] = "refused".into();
    line["reason"] = reason.clone().into();
    (
        Some(
            json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": reason}}),
        ),
        line,
    )
}

fn model_class(table: &Table, provider: &str, model: &str, allow_claude_id: bool) -> Option<Class> {
    if provider == "claude" {
        if let Some(&(class, _)) = SHORT_NAMES.iter().find(|&&(_, short)| short == model) {
            return resolve::model_at(table, class, provider).map(|_| class);
        }
        if !allow_claude_id {
            return None;
        }
    }
    table.classes.iter().find_map(|(&class, providers)| {
        providers
            .get(provider)
            .filter(|entry| same_model(&entry.id, model))
            .map(|_| class)
    })
}

fn fork_model(event: &Value) -> Result<String, String> {
    let path = event["transcript_path"]
        .as_str()
        .ok_or("fork has no transcript_path")?;
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read fork transcript: {error}"))?;
    for line in text.lines().rev() {
        if let Ok(entry) = serde_json::from_str::<Value>(line)
            && entry["type"] == "assistant"
        {
            return entry["message"]["model"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| "the newest assistant line has no model".into());
        }
    }
    Err("fork transcript has no assistant model".into())
}

fn optional_toml(path: &Path) -> Result<Option<toml::Table>, String> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text)
            .map(Some)
            .map_err(|error| format!("cannot parse {}: {error}", path.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

fn codex_agent(name: &str, event: &Value, env: &Env) -> Result<Option<toml::Table>, String> {
    // Agent names are filenames, not paths. Explicit config_file may be a path.
    if name.is_empty() || Path::new(name).components().count() != 1 || name == "." || name == ".." {
        return Ok(None);
    }
    let home = env
        .get(OsStr::new("CODEX_HOME"))
        .map(PathBuf::from)
        .or_else(|| {
            env.get(OsStr::new("HOME"))
                .map(|home| PathBuf::from(home).join(".codex"))
        });
    if let Some(home) = &home
        && let Some(config) = optional_toml(&home.join("config.toml"))?
        && let Some(path) = config
            .get("agents")
            .and_then(|agents| agents.get(name))
            .and_then(|agent| agent.get("config_file"))
    {
        let path = path.as_str().ok_or("agent config_file is not text")?;
        return optional_toml(&home.join(path));
    }
    if let Some(cwd) = event["cwd"].as_str()
        && let Some(settings) = optional_toml(
            &Path::new(cwd)
                .join(".codex/agents")
                .join(format!("{name}.toml")),
        )?
    {
        return Ok(Some(settings));
    }
    match home {
        Some(home) => optional_toml(&home.join("agents").join(format!("{name}.toml"))),
        None => Ok(None),
    }
}
