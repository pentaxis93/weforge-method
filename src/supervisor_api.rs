//! The supervisor's API, reached by `curl`.
//!
//! The supervisor listens where `[supervisor] bind` and `port` of
//! `$GC_HOME/supervisor.toml` say (`GC_HOME` defaults to `$HOME/.gc`), at
//! `127.0.0.1:8372` where the file or a key is absent; a bind of `0.0.0.0`
//! means any address and is reached at loopback. Nothing in an order's
//! environment names the address, and `gc` builds it the same way
//! (`cmd/gc/cmd_supervisor_city.go`). The address is on loopback and carries no
//! secret; none is read.
//!
//! The API's routes are by the name the supervisor registered the city under.
//! That is the entry of `$GC_HOME/cities.toml` whose `path` is the city's
//! directory; where none matches, the city's `city.toml` `[workspace] name`, and
//! where that is absent the directory's base name, as `gc init` names a city.
//!
//! A write needs the header `X-GC-Request: true`; a read does not.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::process::run_bounded;

type Env = HashMap<OsString, OsString>;

const DEFAULT_BIND: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 8372;

/// What went wrong, naming the file or the call that failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError(String);

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ApiError {}

type Result<T> = std::result::Result<T, ApiError>;

fn error<T>(message: impl Into<String>) -> Result<T> {
    Err(ApiError(message.into()))
}

/// The supervisor's address and a city's name in its API.
#[derive(Debug, Clone)]
pub struct Api {
    address: String,
    city: String,
    env: Env,
}

impl Api {
    /// Find the address and the name of `city` as the supervisor knows them.
    pub fn for_city(city: &Path, env: &Env) -> Result<Api> {
        let home = gc_home(env)?;
        let (bind, port) = address(&home)?;
        Ok(Api {
            address: format!("{bind}:{port}"),
            city: city_name(&home, city)?,
            env: env.clone(),
        })
    }

    /// `host:port` of the supervisor.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// The city's name in the API's routes.
    pub fn city(&self) -> &str {
        &self.city
    }

    /// `GET path` within `bound`; `path` begins with `/`. Returns the HTTP
    /// status and the body.
    pub fn get(&self, path: &str, bound: Duration) -> Result<(u16, String)> {
        self.call(path, None, bound)
    }

    /// `POST json` to `path` within `bound`, with the header a write needs.
    pub fn post(&self, path: &str, json: &Value, bound: Duration) -> Result<(u16, String)> {
        self.call(path, Some(json), bound)
    }

    fn call(&self, path: &str, json: Option<&Value>, bound: Duration) -> Result<(u16, String)> {
        let mut args: Vec<OsString> = [
            "--silent",
            "--show-error",
            "--max-time",
            &bound.as_secs().max(1).to_string(),
            // The status is the last line, after whatever the body ends with.
            "--write-out",
            "\n%{http_code}",
        ]
        .iter()
        .map(OsString::from)
        .collect();
        if let Some(json) = json {
            for arg in [
                "--request",
                "POST",
                "--header",
                "X-GC-Request: true",
                "--header",
                "Content-Type: application/json",
                "--data-raw",
                &json.to_string(),
            ] {
                args.push(arg.into());
            }
        }
        let url = format!("http://{}{path}", self.address);
        args.push(url.clone().into());
        let output = run_bounded(
            OsStr::new("curl"),
            &args,
            Path::new("/"),
            &self.env,
            &[],
            None,
            bound + Duration::from_secs(5),
        )
        .map_err(|failed| ApiError(format!("{} {url}: {failed}", method(json))))?;
        let Some((body, status)) = output.stdout.rsplit_once('\n') else {
            return error(format!("{} {url}: curl wrote no status line", method(json)));
        };
        match status.trim().parse::<u16>() {
            Ok(status) => Ok((status, body.to_string())),
            Err(_) => error(format!(
                "{} {url}: curl's status {status:?} is not a number",
                method(json)
            )),
        }
    }
}

/// Whether the supervisor has the city ready to be used.
///
/// A city is alive before it is ready: the supervisor answers while it still
/// starts the city, and says so with a 404 for the city's routes. Upstream
/// dispatches orders in that time, on purpose, so an order that needs the city
/// asks first and, finding it not yet ready, ends skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    /// The supervisor answers for the city.
    Ready,
    /// The supervisor answers and has not the city yet (a 404).
    NotYet,
    /// The supervisor did not answer: a refused connection, a timeout, or an
    /// address that cannot be found. That is not a city starting.
    NoAnswer,
}

/// How long the readiness question may take.
const READY_BOUND: Duration = Duration::from_secs(5);

/// Ask whether the supervisor has `city` ready. Only a 404 is `NotYet`; any
/// other status, an error among them, means the city is up or that something
/// other than a start is wrong, which the caller's own work then shows.
pub fn city_ready(city: &Path, env: &Env) -> Readiness {
    let Ok(api) = Api::for_city(city, env) else {
        return Readiness::NoAnswer;
    };
    match api.get(&format!("/v0/city/{}/health", api.city()), READY_BOUND) {
        Ok((404, _)) => Readiness::NotYet,
        Ok(_) => Readiness::Ready,
        Err(_) => Readiness::NoAnswer,
    }
}

/// End a run as skipped because the city is not yet ready: say so, declare the
/// outcome, and return the exit status, 0 unless the declaration cannot be
/// written (a skip that is not declared would read as a run that did its work).
pub fn skip_for_start(program: &str, env: &Env) -> i32 {
    let reason = format!("{program}: the city is not yet ready");
    println!("{reason}");
    match crate::outcome::declare(env, crate::outcome::Outcome::Skipped, &reason, &[]) {
        Ok(()) => 0,
        Err(failed) => {
            eprintln!("{program}: cannot declare the skip: {failed}");
            1
        }
    }
}

fn method(json: Option<&Value>) -> &'static str {
    if json.is_some() { "POST" } else { "GET" }
}

fn gc_home(env: &Env) -> Result<PathBuf> {
    let set = |name: &str| env.get(OsStr::new(name)).filter(|value| !value.is_empty());
    if let Some(home) = set("GC_HOME") {
        return Ok(PathBuf::from(home));
    }
    match set("HOME") {
        Some(home) => Ok(PathBuf::from(home).join(".gc")),
        None => error("neither GC_HOME nor HOME is set"),
    }
}

/// A TOML file of `gc_home`, or `None` where it is absent.
fn read_toml(file: &Path) -> Result<Option<toml::Table>> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(failed) if failed.kind() == ErrorKind::NotFound => return Ok(None),
        Err(failed) => return error(format!("cannot read {}: {failed}", file.display())),
    };
    match text.parse::<toml::Table>() {
        Ok(table) => Ok(Some(table)),
        Err(failed) => error(format!(
            "cannot parse {}: {}",
            file.display(),
            failed.message()
        )),
    }
}

fn address(home: &Path) -> Result<(String, u16)> {
    let file = home.join("supervisor.toml");
    let table = read_toml(&file)?;
    let section = table
        .as_ref()
        .and_then(|table| table.get("supervisor"))
        .and_then(toml::Value::as_table);
    let bind = match section.and_then(|section| section.get("bind")) {
        None => DEFAULT_BIND,
        Some(toml::Value::String(bind)) if bind == "0.0.0.0" => DEFAULT_BIND,
        Some(toml::Value::String(bind)) => bind,
        Some(_) => return error(format!("{}: bind is not a string", file.display())),
    };
    let port = match section.and_then(|section| section.get("port")) {
        None => DEFAULT_PORT,
        Some(toml::Value::Integer(port)) => u16::try_from(*port)
            .map_err(|_| ApiError(format!("{}: port {port} is out of range", file.display())))?,
        Some(_) => return error(format!("{}: port is not a number", file.display())),
    };
    Ok((bind.to_string(), port))
}

fn same_directory(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

fn city_name(home: &Path, city: &Path) -> Result<String> {
    if let Some(table) = read_toml(&home.join("cities.toml"))?
        && let Some(cities) = table.get("cities").and_then(toml::Value::as_array)
    {
        for entry in cities.iter().filter_map(toml::Value::as_table) {
            if let (Some(path), Some(name)) = (
                entry.get("path").and_then(toml::Value::as_str),
                entry.get("name").and_then(toml::Value::as_str),
            ) && same_directory(Path::new(path), city)
            {
                return Ok(name.to_string());
            }
        }
    }
    if let Some(table) = read_toml(&city.join("city.toml"))?
        && let Some(name) = table
            .get("workspace")
            .and_then(toml::Value::as_table)
            .and_then(|workspace| workspace.get("name"))
            .and_then(toml::Value::as_str)
            .filter(|name| !name.is_empty())
    {
        return Ok(name.to_string());
    }
    city.canonicalize()
        .ok()
        .as_deref()
        .unwrap_or(city)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| ApiError(format!("{} has no name", city.display())))
}
