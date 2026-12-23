//! The routes of a pack a city is about to move to, led in ahead of the move,
//! so that no load of the city resolves an agent of the new pack by the old
//! routes. [ADR 0067](../../docs/adr/0067-a-move-of-the-pack-leads-the-new-routes-in-ahead-of-it.md)
//! gives the steps and what each holds against. A mover calls [`ahead`] on a
//! scratch copy that holds the new pack, [`lead`] just before the move, and
//! [`Led::settle`] or [`Led::back`] after it.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use crate::capacity::routes;
use crate::capacity::table;
use crate::capacity::{self, Env};

use super::fragment::{self, Providers};
use super::program::{self, LACKS};
use super::{resolve, shadow};

/// The comment that opens a fragment led in ahead of a move, and tells one a
/// run left behind.
const LED: &str = "# Led in ahead of a move of the pack: until the move ends, this routes both\n\
                   # packs' agents.\n";

/// Whether the city's table holds `[policy]`, or why it cannot be said.
fn policy(city: &Path) -> Result<bool, String> {
    let path = city.join("capacity.toml");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let table: toml::Table = text
        .parse()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(table.contains_key("policy"))
}

/// Whether the city's table is in the policy's shape, marked by `[policy]`. A
/// table that is absent or cannot be read is not: `policy apply` reads it
/// whole and refuses what it cannot.
pub fn has_policy(city: &Path) -> bool {
    policy(city).unwrap_or(false)
}

/// Whether a move leads new routes into `city`: its table holds `[policy]` and
/// its `city.toml` includes a file. A table that cannot be read is an error, since
/// a move past it would leave the old routes over the new pack in silence.
pub fn leads(city: &Path) -> Result<bool, String> {
    Ok(resolve::includes_any(city) && policy(city)?)
}

/// Whether the fragment of `city` is still one led in ahead of a move, which
/// a run stopped short left there.
pub fn left(city: &Path) -> bool {
    has_policy(city)
        && table::load(city).is_ok_and(|table| {
            fs::read_to_string(routes::fragment_path(city, &table.dir(city)))
                .is_ok_and(|text| text.starts_with(LED))
        })
}

/// The routes `apply` would write for `city` once it runs the pack `copy`
/// holds, loaded there. `None` for a city with no routes to lead. An error is
/// what `apply` would fail on after the move.
pub fn ahead(city: &Path, copy: &Path, env: &Env) -> Result<Option<String>, String> {
    if !leads(city)? {
        return Ok(None);
    }
    let table = table::load(city)?;
    let dir = table.dir(city);
    let state = routes::load(&dir)?;
    let fragment = routes::fragment_path(city, &dir);
    // The copy's `city.toml` names the fragment its own way: a relative name
    // is the copy's file, an absolute one the running city's.
    let own = fragment
        .strip_prefix(city)
        .map_or_else(|_| fragment.clone(), |rest| copy.join(rest));
    let Some(named) = [own, fragment]
        .into_iter()
        .find(|path| resolve::includes(copy, path))
    else {
        return Ok(None);
    };
    // A shadow that a killed run left beside this copy is this program's own.
    let _ = fs::remove_dir_all(shadow::path(copy)?);

    let declares = program::declares(&table, copy, &named)?;
    let workspace = resolve::city_provider(copy)?;
    let bare = fragment::render(&table, &state, &[], &Providers::new(&workspace, []))?;
    let read = shadow::read(copy, &named, &bare, env)?;
    let whole = program::render(&table, &state, &workspace, &read)?.whole;
    let loaded = shadow::config(copy, &named, &whole, env)
        .map_err(|error| format!("the new routes do not load with the new pack: {error}"))?;
    let mut wrong: Vec<String> = fragment::mismatches(&table, &loaded)
        .iter()
        .map(ToString::to_string)
        .collect();
    wrong.extend(program::floor_lost(&whole, &loaded, &declares));
    if wrong.is_empty() {
        Ok(Some(whole))
    } else {
        Err(wrong.join("\n"))
    }
}

/// A fragment led in ahead of a move, with the routes' lock held until the
/// move ends, so that no `apply` writes the old pack's routes over it.
pub struct Led {
    city: PathBuf,
    env: Env,
    path: PathBuf,
    previous: Option<Vec<u8>>,
    routes: String,
    _lock: File,
}

/// Write `routes`, from [`ahead`], into the fragment of `city` behind the old
/// entries they still need, and wait until the controller has loaded nothing
/// older.
/// An error leaves the fragment as it was, and the pack must not be moved.
pub fn lead(city: &Path, routes: &str, env: &Env) -> Result<Led, String> {
    let city = capacity::city(Some(city), env)?;
    let dir = table::load(&city)?.dir(&city);
    let lock = routes::lock(&dir)?;
    let path = routes::fragment_path(&city, &dir);
    let previous = fs::read(&path).ok();
    let held = previous.as_deref().map(String::from_utf8_lossy);
    routes::atomic(&path, transition(held.as_deref(), routes)?.as_bytes())?;
    let led = Led {
        city,
        env: env.clone(),
        path,
        previous,
        routes: routes.to_owned(),
        _lock: lock,
    };
    match barrier(&led.city, env) {
        Ok(()) => Ok(led),
        Err(error) => {
            led.back()?;
            Err(format!(
                "the controller was not seen to read the routes led in: {error}"
            ))
        }
    }
}

impl Led {
    /// The pack has moved: leave the new routes alone in the fragment.
    pub fn settle(self) -> Result<(), String> {
        routes::atomic(&self.path, self.routes.as_bytes())
    }

    /// The pack has not moved: put the fragment back as it was.
    pub fn back(self) -> Result<(), String> {
        match &self.previous {
            Some(previous) => routes::atomic(&self.path, previous)?,
            None => fs::remove_file(&self.path)
                .map_err(|error| format!("cannot remove {}: {error}", self.path.display()))?,
        }
        // A load of what was led in may have failed; the next one is of the
        // fragment put back.
        let _ = barrier(&self.city, &self.env);
        Ok(())
    }
}

/// Ask for a soft reload, and take any answer of the controller's: it runs its
/// loads one after another, so once it has answered this one, loaded or
/// refused, no load that began before the ask is still running. A city whose
/// controller is not running has no load to wait for; one that is running or
/// starting and gives no answer may yet be loading.
fn barrier(city: &Path, env: &Env) -> Result<(), String> {
    match program::soft_reload(city, env) {
        Ok(_) => Ok(()),
        Err(error) if answered(&error) => Ok(()),
        Err(error) => Err(error),
    }
}

/// Whether `error`, of `gc reload`, means no load is left running.
fn answered(error: &str) -> bool {
    const SILENT: [&str; 2] = ["running but not responding", "still starting"];
    const ANSWERED: [&str; 4] = [LACKS, "parsing city.toml", "validating ", "strict mode"];
    const NONE: [&str; 2] = ["controller is not running", "is the controller running?"];
    !SILENT.iter().any(|known| error.contains(known))
        && ANSWERED
            .iter()
            .chain(&NONE)
            .any(|known| error.contains(known))
}

/// The agent entries of a fragment, in order.
fn entries(fragment: &toml::Table) -> &[toml::Value] {
    fragment
        .get("patches")
        .and_then(|patches| patches.get("agent"))
        .and_then(toml::Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// The rig and name an entry patches.
fn patched(entry: &toml::Value) -> [Option<&toml::Value>; 2] {
    ["rig", "name"].map(|key| entry.get(key))
}

/// `routes`, with ahead of its entries those of `previous` for what it does
/// not name. An old entry for what it does name is left out, so that no key of
/// it stays under the new one.
fn transition(previous: Option<&str>, routes: &str) -> Result<String, String> {
    let mut led: toml::Table = routes
        .parse()
        .map_err(|error| format!("the new routes: {error}"))?;
    // A fragment that is not TOML routes no agent.
    let previous: toml::Table = previous
        .and_then(|text| text.parse().ok())
        .unwrap_or_default();
    let new = entries(&led);
    let named: Vec<_> = new.iter().map(patched).collect();
    let both: Vec<toml::Value> = entries(&previous)
        .iter()
        .filter(|entry| !named.contains(&patched(entry)))
        .chain(new)
        .cloned()
        .collect();
    led.entry("patches")
        .or_insert_with(|| toml::Table::new().into())
        .as_table_mut()
        .ok_or("the new routes: patches is not a table")?
        .insert("agent".to_owned(), both.into());
    let text = toml::to_string(&led).map_err(|error| format!("the new routes: {error}"))?;
    Ok(format!("{LED}{text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `transition` leads in for each agent, in order, as `rig/name model`.
    fn led(previous: &str, routes: &str) -> (String, Vec<String>) {
        let text = transition(Some(previous), routes).unwrap();
        let table: toml::Table = text.parse().unwrap();
        let said = |value: Option<&toml::Value>| {
            value
                .and_then(toml::Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let agents = entries(&table)
            .iter()
            .map(|entry| {
                let [rig, name] = patched(entry).map(said);
                let model = said(entry["option_defaults"].get("model"));
                format!("{rig}/{name} {model}")
            })
            .collect();
        (text, agents)
    }

    #[test]
    fn only_the_old_entries_the_new_routes_do_not_name_are_led_in_ahead_of_them() {
        let entry = |name: &str, model: &str| {
            format!(
                "[[patches.agent]]\nname = \"{name}\"\noption_defaults = {{ model = \"{model}\" }}\n"
            )
        };
        let in_rig = |name, model| entry(name, model).replace("name =", "rig = \"r\"\nname =");
        let old = entry("mayor", "a") + &entry("gone", "b") + &in_rig("mayor", "c");
        let new = entry("mayor", "d") + &entry("added", "e");

        let (text, agents) = led(&old, &new);

        assert!(text.starts_with(LED));
        assert_eq!(agents, ["/gone b", "r/mayor c", "/mayor d", "/added e"]);
        // Led in again over itself, as after a run stopped short.
        assert_eq!(led(&text, &new).1, agents);
    }

    #[test]
    fn a_reload_no_controller_answered_is_no_barrier() {
        let dial = "connecting to controller: i/o timeout (is the controller running?)";
        assert!(answered(&format!("gc reload: {dial}")));
        assert!(!answered(&format!(
            "gc reload: controller is running but not responding: {dial}"
        )));
        assert!(!answered(&format!(
            "gc reload: city is still starting under supervisor (starting): {dial}"
        )));
    }

    #[test]
    fn a_table_that_cannot_be_read_stops_a_move_of_a_city_with_a_fragment() {
        let city = tempfile::tempdir().unwrap();
        fs::write(
            city.path().join("city.toml"),
            "include = [\"routes.toml\"]\n",
        )
        .unwrap();
        fs::write(city.path().join("capacity.toml"), "[policy\n").unwrap();
        let error = ahead(city.path(), city.path(), &Env::default()).unwrap_err();
        assert!(error.contains("capacity.toml"), "{error}");
    }
}
