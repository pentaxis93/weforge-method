//! `gc weforge-method prompt`: the sessions that wait on a prompt, and the
//! answer to one.
//!
//! No `gc` command lists or answers a prompt, so the command reaches the
//! supervisor's API through `crate::supervisor_api`, as the sweep's case
//! `prompts` does. The pending list names only each session and the prompt's
//! request ID; the options come from the session's own pending interaction, and
//! the command the prompt asks about from the pane, since the API gives only a
//! line that describes it. The kind of each session is the one the sweep tells
//! a prompt by (`Wake::kind_of`), so the two cannot disagree on who owns a
//! prompt.
//!
//! The command changes nothing of the wake: it takes no lock, reads and writes
//! no state, and mails no one.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{
    BUDGET, CALL_BOUND, Env, Fault, State, Wake, city_of, hand_session, is_hand_alias,
    standing_name, text,
};
use crate::supervisor_api::Api;
use crate::workflow::StoreRead;

/// The time a listing or an answer is given: a read of the sessions, one of the
/// API for each waiting session and a peek at each pane.
const BOUND: Duration = BUDGET;

/// The lines of a session's pane the list shows.
const PANE_LINES: &str = "40";

/// What the command is asked.
pub enum Prompt {
    List {
        json: bool,
    },
    Answer {
        alias: String,
        action: String,
        request: String,
    },
}

/// Run the command: 0 done, 1 a failure or a refused answer, 2 invalid
/// arguments.
pub fn run(command: Prompt, city: Option<PathBuf>, env: &Env) -> i32 {
    let outcome = city_of(city, env).and_then(|city| {
        let wake = Wake {
            city: &city,
            env,
            deadline: Instant::now() + BOUND,
        };
        match command {
            Prompt::List { json } => list(&wake, json),
            Prompt::Answer {
                alias,
                action,
                request,
            } => answer(&wake, &alias, &action, &request),
        }
    });
    match outcome {
        Ok(()) => 0,
        Err(Fault::Refused(message)) => {
            eprintln!("prompt: {message}");
            2
        }
        Err(Fault::Failed(message)) => {
            eprintln!("prompt: {message}");
            1
        }
    }
}

/// What the list shows of one waiting session.
struct Waiting {
    alias: String,
    kind: &'static str,
    request: String,
    /// The menu the prompt offers, where the API gave it.
    options: Option<Vec<String>>,
    /// The last lines of the session's pane, where they could be read.
    pane: Option<String>,
}

fn list(wake: &Wake<'_>, json: bool) -> Result<(), Fault> {
    let api = Api::for_city(wake.city, wake.env).map_err(|error| error.to_string())?;
    let (status, body) = api
        .get(&format!("/v0/city/{}/pending", api.city()), CALL_BOUND)
        .map_err(|error| error.to_string())?;
    if status != 200 {
        return Err(format!("the supervisor's pending list answered {status}").into());
    }
    let pending: Value =
        serde_json::from_str(&body).map_err(|_| "the pending list is not JSON".to_owned())?;
    let items = pending["items"]
        .as_array()
        .ok_or_else(|| "the pending list holds no items".to_owned())?;
    // The session list is read when a prompt waits; a city with none reads
    // nothing else.
    let rows = if items.is_empty() {
        Vec::new()
    } else {
        wake.json(&["session", "list", "--json"])
            .and_then(|sessions| {
                sessions["sessions"]
                    .as_array()
                    .cloned()
                    .ok_or_else(|| "gc session list did not return sessions".to_owned())
            })?
    };
    let mut state = State::default();
    // The rigs and their beads are read once, and only for a hand.
    let mut hands: Option<(Value, Vec<Value>)> = None;
    let null = Value::Null;
    let mut waiting = Vec::new();
    for item in items {
        let (Some(id), Some(request)) = (text(item, "session_id"), text(item, "request_id")) else {
            continue;
        };
        let row = rows
            .iter()
            .find(|row| row["closed"] == false && text(row, "id") == Some(id));
        let (alias, kind) = match row.and_then(|row| Some((row, text(row, "alias")?))) {
            Some((row, alias)) => {
                if standing_name(row).is_none() && is_hand_alias(alias) && hands.is_none() {
                    let rigs = crate::rigs::listing_or(wake.city, || {
                        wake.json(&["rig", "list", "--json"])
                    })?;
                    let beads = wake.open_beads(&rigs)?.all;
                    hands = Some((rigs, beads));
                }
                let (rigs, beads) = hands
                    .as_ref()
                    .map_or((&null, &[][..]), |(rigs, beads)| (rigs, beads.as_slice()));
                let kind = wake.kind_of(alias, row, &rows, beads, rigs, &mut state)?;
                (alias, kind.name())
            }
            None => (id, "unknown"),
        };
        waiting.push(Waiting {
            alias: alias.to_owned(),
            kind,
            request: request.to_owned(),
            options: options(&api, id),
            pane: wake
                .gc(&["session", "peek", alias, "--lines", PANE_LINES])
                .ok(),
        });
    }
    if json {
        let list: Vec<Value> = waiting
            .iter()
            .map(|wait| {
                json!({"alias": wait.alias, "kind": wait.kind, "request_id": wait.request,
                    "options": wait.options, "pane": wait.pane})
            })
            .collect();
        println!("{}", Value::Array(list));
    } else if waiting.is_empty() {
        println!("no session waits on a prompt");
    } else {
        for wait in &waiting {
            println!("{}  {}  {}", wait.alias, wait.kind, wait.request);
            match &wait.options {
                Some(options) => println!("options: {}", options.join(", ")),
                None => println!("options: not read"),
            }
            match &wait.pane {
                Some(pane) => println!("{}", pane.trim_end()),
                None => println!("(the pane could not be read)"),
            }
            println!();
        }
    }
    Ok(())
}

/// The menu of a session's pending prompt, from the session's own pending
/// interaction; none where the API does not give it.
fn options(api: &Api, id: &str) -> Option<Vec<String>> {
    let (status, body) = api
        .get(
            &format!("/v0/city/{}/session/{id}/pending", api.city()),
            CALL_BOUND,
        )
        .ok()?;
    if status != 200 {
        return None;
    }
    let pending: Value = serde_json::from_str(&body).ok()?;
    pending["pending"]["options"].as_array().map(|options| {
        options
            .iter()
            .filter_map(|option| option.as_str().map(str::to_owned))
            .collect()
    })
}

/// Post `action` for the prompt `request` of the session `alias`, and print
/// upstream's answer. The request ID keeps an answer to its own prompt: the
/// API refuses it, with 409, when the session's present prompt has another.
/// The command refuses nothing by itself.
fn answer(wake: &Wake<'_>, alias: &str, action: &str, request: &str) -> Result<(), Fault> {
    if !matches!(action, "approve" | "deny") {
        return Err(Fault::Refused(format!(
            "the action must be approve or deny, not {action}"
        )));
    }
    let sessions = wake
        .json(&["session", "list", "--json"])
        .and_then(|sessions| {
            sessions["sessions"]
                .as_array()
                .cloned()
                .ok_or_else(|| "gc session list did not return sessions".to_owned())
        })?;
    let id = hand_session(&sessions, alias)
        .and_then(|row| text(row, "id"))
        .ok_or_else(|| format!("no open session has the alias {alias}"))?;
    let api = Api::for_city(wake.city, wake.env).map_err(|error| error.to_string())?;
    let (status, body) = api
        .post(
            &format!("/v0/city/{}/session/{id}/respond", api.city()),
            &json!({"action": action, "request_id": request}),
            CALL_BOUND,
        )
        .map_err(|error| error.to_string())?;
    match status {
        200..=299 => {
            println!("{}", body.trim_end());
            Ok(())
        }
        409 => Err(Fault::Failed(format!(
            "refused: the session has no prompt with request {request}: {}",
            body.trim_end()
        ))),
        _ => Err(Fault::Failed(format!(
            "the supervisor answered {status}: {}",
            body.trim_end()
        ))),
    }
}
