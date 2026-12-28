//! `gc weforge-method prompt`: the sessions that wait on a prompt, and the
//! answer to one.
//!
//! No `gc` command lists or answers a prompt, so the command reaches the
//! supervisor's API through `crate::supervisor_api`. The pending list names only
//! each session and the prompt's request ID; the options come from the session's
//! own pending interaction, and the command the prompt asks about from the pane,
//! since the API gives only a line that describes it. Whoever tells of a waiting
//! prompt reads the list by [`pending`] and its owner by [`kind_of`], as this
//! command does, so they cannot disagree on who owns a prompt.
//!
//! The command takes no lock, reads and writes no state, and mails no one.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::charge::{Recorded, hand_session, is_hand_alias, recorded};
use crate::city::{self, CALL_BOUND, City, text};
use crate::standing::{self, LIAISON, MAYOR};
use crate::supervisor_api::Api;

/// The lines of a session's pane the list shows.
const PANE_LINES: &str = "40";
/// A run's time: a read of the sessions, one of the API for each waiting session
/// and a peek at each pane.
const BUDGET: Duration = Duration::from_secs(210);

/// What a session that waits on a prompt is, which says whom the prompt is told
/// to (Decision 18's table) and what `prompt list` calls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Mayor,
    Liaison,
    /// A hand whose charge's record says it works alone.
    HandAlone,
    /// A hand whose charge's record says a person works in it.
    HandWithPerson,
    /// A hand with no bead, or whose record cannot be read.
    HandUncharged,
    PoolWorker,
}

impl Kind {
    /// The name `prompt list` prints.
    fn name(self) -> &'static str {
        match self {
            Kind::Mayor => "mayor",
            Kind::Liaison => "liaison",
            Kind::HandAlone => "hand-alone",
            Kind::HandWithPerson => "hand-with-person",
            Kind::HandUncharged => "hand-uncharged",
            Kind::PoolWorker => "pool-worker",
        }
    }

    /// Whom a prompt in such a session is told to: the Mayor for a session that
    /// works alone and for the liaison's; the liaison for the Mayor's own and
    /// for a hand a person works in or that has no readable record, whose prompt
    /// only the operator answers.
    pub(crate) fn owner(self) -> &'static str {
        match self {
            Kind::Liaison | Kind::HandAlone | Kind::PoolWorker => MAYOR,
            Kind::Mayor | Kind::HandWithPerson | Kind::HandUncharged => LIAISON,
        }
    }
}

/// What the session `session` is: a standing session by its name; a hand by its
/// beads' records of its charge (a hand with no bead, or with a record that
/// cannot be read, is treated as a person's); any other is a pool worker. A
/// record that says a person works in the hand settles it, whatever another bead
/// lacks, and a read that fails is the answer only where none does.
pub(crate) fn kind_of(
    city: &City<'_>,
    session: &Value,
    sessions: &[Value],
    beads: &[Value],
    rigs: &Value,
    charges: &mut HashMap<String, Recorded>,
) -> Result<Kind, String> {
    match standing::name_of(session) {
        Some(LIAISON) => return Ok(Kind::Liaison),
        Some(_) => return Ok(Kind::Mayor),
        None if !text(session, "alias").is_some_and(is_hand_alias) => return Ok(Kind::PoolWorker),
        None => {}
    }
    let (mut alone, mut uncharged, mut unread) = (false, false, None);
    for bead in beads {
        let Some(assignee) = text(bead, "assignee").filter(|alias| is_hand_alias(alias)) else {
            continue;
        };
        let held = hand_session(sessions, assignee).and_then(|row| text(row, "id"));
        if held.is_none() || held != text(session, "id") {
            continue;
        }
        match recorded(city, bead, assignee, rigs, charges) {
            Ok(Some((true, _))) => alone = true,
            Ok(Some((false, _))) => return Ok(Kind::HandWithPerson),
            Ok(None) => uncharged = true,
            Err(reason) => unread = Some(reason),
        }
    }
    match unread {
        Some(reason) => Err(reason),
        None if alone && !uncharged => Ok(Kind::HandAlone),
        None => Ok(Kind::HandUncharged),
    }
}

/// A prompt that waits: its session's ID and its request's.
pub(crate) struct Wait {
    pub(crate) session: String,
    pub(crate) request: String,
}

/// The prompts that wait, as the supervisor lists them.
pub(crate) struct Pending {
    pub(crate) waits: Vec<Wait>,
    /// Whether the supervisor could ask every session.
    pub(crate) whole: bool,
}

/// Read the pending list. A wait that names no session or no request may be
/// anyone's, so the list that holds one is as good as unread.
pub(crate) fn pending(api: &Api, city: &City<'_>) -> Result<Pending, String> {
    let left = city.deadline.saturating_duration_since(Instant::now());
    let (status, body) = api
        .get(
            &format!("/v0/city/{}/pending", api.city()),
            CALL_BOUND.min(left),
        )
        .map_err(|error| error.to_string())?;
    if status != 200 {
        return Err(format!("the supervisor's pending list answered {status}"));
    }
    let list: Value = serde_json::from_str(&body).map_err(|_| "the pending list is not JSON")?;
    let waits = list["items"]
        .as_array()
        .ok_or("the pending list holds no items")?
        .iter()
        .map(|item| {
            Some(Wait {
                session: text(item, "session_id")?.to_owned(),
                request: text(item, "request_id")?.to_owned(),
            })
        })
        .collect::<Option<_>>()
        .ok_or("a waiting prompt names no session or no request")?;
    Ok(Pending {
        waits,
        whole: list["partial"] != true,
    })
}

/// What the command is asked.
#[derive(clap::Subcommand)]
pub enum Prompt {
    /// Show each session that waits on a prompt: its kind, the request, the
    /// options and the last lines of its pane.
    List {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Answer the prompt of a session, by the request's ID.
    Answer {
        /// The session's alias, as `list` prints it.
        alias: String,
        #[arg(value_parser = ["approve", "deny"])]
        action: String,
        /// The request ID of the prompt the answer is for.
        #[arg(long, value_name = "ID")]
        request: String,
    },
}

/// Run the command: 0 done, 1 a failure or a refused answer, 2 invalid
/// arguments.
pub fn run(command: Prompt, city: Option<PathBuf>, env: &HashMap<OsString, OsString>) -> i32 {
    let Some(city) = city::named(city, env) else {
        eprintln!("prompt: set GC_CITY or pass --city");
        return 2;
    };
    let city = City {
        city: &city,
        env,
        deadline: Instant::now() + BUDGET,
    };
    let outcome = match command {
        Prompt::List { json } => list(&city, json),
        Prompt::Answer {
            alias,
            action,
            request,
        } => answer(&city, &alias, &action, &request),
    };
    match outcome {
        Ok(()) => 0,
        Err(message) => {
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

fn list(city: &City<'_>, json: bool) -> Result<(), String> {
    let api = Api::for_city(city.city, city.env).map_err(|error| error.to_string())?;
    let Pending { waits, whole } = pending(&api, city)?;
    // The session list is read when a prompt waits; a city with none reads
    // nothing else.
    let rows = match waits.is_empty() {
        true => Vec::new(),
        false => city.sessions()?,
    };
    let mut charges = HashMap::new();
    // The rigs and their beads are read once, and only for a hand.
    let mut hands: Option<(Value, Vec<Value>)> = None;
    let null = Value::Null;
    let mut waiting = Vec::new();
    for Wait {
        session: id,
        request,
    } in &waits
    {
        let row = rows
            .iter()
            .find(|row| row["closed"] == false && text(row, "id") == Some(id.as_str()));
        let (alias, kind) = match row.and_then(|row| Some((row, text(row, "alias")?))) {
            Some((row, alias)) => {
                if standing::name_of(row).is_none() && is_hand_alias(alias) && hands.is_none() {
                    let rigs = city.rigs()?;
                    let beads = city.open_beads(&rigs)?.all;
                    hands = Some((rigs, beads));
                }
                let (rigs, beads) = hands
                    .as_ref()
                    .map_or((&null, &[][..]), |(rigs, beads)| (rigs, beads.as_slice()));
                let kind = kind_of(city, row, &rows, beads, rigs, &mut charges)?;
                (alias, kind.name())
            }
            None => (id.as_str(), "unknown"),
        };
        waiting.push(Waiting {
            alias: alias.to_owned(),
            kind,
            request: request.clone(),
            options: options(&api, id),
            pane: city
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
    } else if waiting.is_empty() && whole {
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
    match whole {
        true => Ok(()),
        false => Err("the supervisor could not ask every session for a prompt".into()),
    }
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
fn answer(city: &City<'_>, alias: &str, action: &str, request: &str) -> Result<(), String> {
    let sessions = city.sessions()?;
    let id = hand_session(&sessions, alias)
        .and_then(|row| text(row, "id"))
        .ok_or_else(|| format!("no open session has the alias {alias}"))?;
    let api = Api::for_city(city.city, city.env).map_err(|error| error.to_string())?;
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
        409 => Err(format!(
            "refused: the session has no prompt with request {request}: {}",
            body.trim_end()
        )),
        _ => Err(format!(
            "the supervisor answered {status}: {}",
            body.trim_end()
        )),
    }
}
