//! The routes of a pack a city is about to move to, led in ahead of the move,
//! so that no load of the city resolves an agent of the new pack by the old
//! routes. `weforge-pin` and `weforge-upgrade` move packs under running cities
//! and share this.
//!
//! The routes cannot change in the same step as the pack, and Gas City reads
//! the fragment before it expands the packs. So a move goes in three steps.
//! [`ahead`] renders the new pack's routes in a scratch copy that holds it,
//! and loads them there: what `apply` would fail on is found before anything
//! moves. [`lead`] writes, just before the move, the new routes with, ahead of
//! them, the old entries for the agents they do not name. A later entry stands
//! over an earlier one and an entry for an agent the configuration lacks fails
//! the whole load, so either pack loads with every agent routed or does not
//! load at all. It then asks for a reload, whose answer means every load the
//! controller began on the old fragment has ended. [`Led::settle`] writes the
//! new routes alone once the pack has moved. A run killed in between leaves a
//! fragment that [`left`] tells, and `apply` writes the routes of the pack the
//! city then has.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use crate::capacity::routes;
use crate::capacity::table;
use crate::capacity::{self, Env};

use super::fragment::{self, Providers};
use super::program::{self, LACKS};
use super::{ambiguous_roles, resolve, shadow};

/// The comment that opens a fragment led in ahead of a move, and tells one a
/// run left behind.
const LED: &str = "# Led in ahead of a move of the pack: until the move ends, this routes both\n\
                   # packs' agents.\n";

/// The comment over the old entries in a fragment led in ahead of a move.
const BEFORE: &str = "# The entries from before the move for agents the new routes do not name.\n";

/// Whether the city's table holds `[policy]`, or why it cannot be said: a
/// move made past a table that cannot be read would leave the old routes over
/// the new pack in silence.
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
/// holds: `city`'s table and state over the configuration and agents `copy`
/// loads, and loaded there. `None` for a city with no routes to lead: one
/// with no policy, or whose `city.toml` includes no fragment. An error is
/// what `apply` would fail on after the move.
pub fn ahead(city: &Path, copy: &Path, env: &Env) -> Result<Option<String>, String> {
    if !resolve::includes_any(city) || !policy(city)? {
        return Ok(None);
    }
    let table = table::load(city)?;
    let dir = table.dir(city);
    let state = routes::load(&dir)?;
    let fragment = routes::fragment_path(city, &dir);
    // The copy's `city.toml` names the fragment its own way: a relative name
    // is the copy's file, an absolute one the running city's.
    let own = fragment.strip_prefix(city).ok().map(|rest| copy.join(rest));
    let Some(named) = own
        .into_iter()
        .chain([fragment.clone()])
        .find(|path| resolve::includes(copy, path))
    else {
        return Ok(None);
    };
    // A shadow that a killed run left beside this copy is this program's own.
    let _ = fs::remove_dir_all(shadow::path(copy)?);

    let workspace = resolve::city_provider(copy)?;
    let declares = resolve::city_declares(copy, &named)?;
    let orphaned = program::orphaned_patches(&table, copy, &named, &declares)?;
    if !orphaned.is_empty() {
        return Err(format!(
            "the city's files patch provider {}, which the fragment would not declare",
            orphaned.join(" and ")
        ));
    }
    let bare = fragment::render(&table, &state, &[], &Providers::new(&workspace, []))?;
    let (config, listed) = shadow::read(copy, &named, &bare, env)?;
    let providers = Providers::from_config(&workspace, &config)?;
    let listing = program::parse_listing(&listed)?;
    let ambiguous = ambiguous_roles(&table, &listing);
    if !ambiguous.is_empty() {
        let found: Vec<String> = ambiguous.iter().map(ToString::to_string).collect();
        return Err(found.join("\n"));
    }
    let whole = fragment::render(&table, &state, &listing, &providers)?;

    let loaded = shadow::load(copy, &named, &whole, env)
        .map_err(|error| format!("the new routes do not load with the new pack: {error}"))?
        .0;
    let mut wrong: Vec<String> = fragment::mismatches(&table, &loaded)
        .iter()
        .map(ToString::to_string)
        .collect();
    wrong.extend(
        fragment::floor_gaps(&whole, &loaded)
            .into_iter()
            .map(|gap| {
                format!(
                    "provider {} would lack the fragment's launch default: {}",
                    gap.provider,
                    program::floor_cause(&gap.provider, &declares)
                )
            }),
    );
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
    routes::atomic(&path, transition(held.as_deref(), routes).as_bytes())?;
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

/// Where each agent entry of `fragment` begins, with the comment over it.
fn entry_starts(fragment: &str) -> Vec<usize> {
    fragment
        .match_indices("\n[[patches.agent]]")
        .map(|(at, _)| {
            let above = fragment[..at].rfind('\n').map_or(0, |line| line + 1);
            if fragment[above..at].starts_with('#') {
                above
            } else {
                at + 1
            }
        })
        .collect()
}

/// The agent entries of `fragment`, each with the comment over it.
fn entries_of(fragment: &str) -> impl Iterator<Item = &str> {
    let starts = entry_starts(fragment);
    let ends: Vec<usize> = starts
        .iter()
        .skip(1)
        .copied()
        .chain([fragment.len()])
        .collect();
    starts
        .into_iter()
        .zip(ends)
        .map(|(start, end)| &fragment[start..end])
}

/// The rig and name an entry patches, where it can be read.
fn patched(entry: &str) -> Option<(Option<String>, String)> {
    let table: toml::Table = entry.parse().ok()?;
    let patch = table.get("patches")?.get("agent")?.get(0)?;
    let text = |key| patch.get(key).and_then(toml::Value::as_str);
    Some((text("rig").map(str::to_owned), text("name")?.to_owned()))
}

/// `routes`, with ahead of its entries those of `previous` for what it does
/// not name. An old entry for what it does name is left out, so that no key of
/// it stays under the new one.
fn transition(previous: Option<&str>, routes: &str) -> String {
    let named: Vec<_> = entries_of(routes).filter_map(patched).collect();
    let kept: Vec<&str> = previous
        .into_iter()
        .flat_map(entries_of)
        .filter(|entry| patched(entry).is_none_or(|agent| !named.contains(&agent)))
        .map(str::trim_end)
        .collect();
    if kept.is_empty() {
        return format!("{LED}{routes}");
    }
    let at = entry_starts(routes)
        .first()
        .copied()
        .unwrap_or(routes.len());
    let (head, new) = routes.split_at(at);
    format!("{LED}{head}{BEFORE}{}\n\n{new}", kept.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(label: &str, name: &str, model: &str) -> String {
        format!(
            "\n# {label}\n[[patches.agent]]\nname = \"{name}\"\n\
             option_defaults = {{ model = \"{model}\" }}\n"
        )
    }

    /// The names and models of the fragment's entries, in order.
    fn entries(text: &str) -> Vec<(String, String)> {
        let table: toml::Table = toml::from_str(text).unwrap();
        table["patches"]["agent"]
            .as_array()
            .unwrap()
            .iter()
            .map(|patch| {
                (
                    patch["name"].as_str().unwrap().to_owned(),
                    patch["option_defaults"]["model"]
                        .as_str()
                        .unwrap()
                        .to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn only_the_old_entries_the_new_routes_do_not_name_are_led_in_ahead_of_them() {
        let providers = |model: &str| {
            format!(
                "# header\n\n[providers.claude]\nbase = \"builtin:claude\"\n\
                 option_defaults = {{ model = \"{model}\" }}\n"
            )
        };
        let old = providers("old") + &entry("launch", "mayor", "a") + &entry("review", "gone", "b");
        let new = providers("new") + &entry("launch", "mayor", "c") + &entry("plan", "added", "d");
        let led = transition(Some(&old), &new);
        let pairs = |list: &[(&str, &str)]| {
            list.iter()
                .map(|(name, model)| (name.to_string(), model.to_string()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            entries(&led),
            pairs(&[("gone", "b"), ("mayor", "c"), ("added", "d")])
        );
        assert!(led.contains("model = \"new\"") && !led.contains("model = \"old\""));
        assert!(led.starts_with(LED));
        // Led in again over itself, as after a run stopped short.
        assert_eq!(entries(&transition(Some(&led), &new)), entries(&led));
    }

    #[test]
    fn an_old_entry_of_a_rig_s_own_is_kept_beside_the_new_entry_of_the_name() {
        let old = "# header\n".to_owned()
            + &entry("assigned", "implementer", "a").replace("name =", "rig = \"r\"\nname =");
        let new = "# header\n".to_owned() + &entry("review", "implementer", "c");
        assert_eq!(
            entries(&transition(Some(&old), &new))
                .iter()
                .map(|(_, model)| model.as_str())
                .collect::<Vec<_>>(),
            ["a", "c"]
        );
    }

    #[test]
    fn a_fragment_with_no_entry_to_keep_leads_the_new_routes_marked_as_led() {
        let new = "# header\n".to_owned() + &entry("launch", "mayor", "c");
        let marked = format!("{LED}{new}");
        assert_eq!(transition(Some("# header\n"), &new), marked);
        assert_eq!(transition(None, &new), marked);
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
