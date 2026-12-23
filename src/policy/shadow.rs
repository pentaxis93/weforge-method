//! The shadow city a mend reads: the city's own files with the routes
//! fragment's agent entries left out, beside the city, so that the city
//! itself never loads a fragment that is not whole.
//!
//! A fragment that names an agent the configuration has since lost stops
//! every command that loads the city. Gas City reloads a city that failed to
//! load at every tick, so any fragment written that loads is loaded at once.
//! The configuration and the agents a mend needs are therefore read from the
//! shadow, and the fragment is written once, whole.

use std::fs;
use std::path::{Path, PathBuf};

use crate::capacity::Env;

use super::program::{gc_apply, read_city_for_apply};
use super::resolve;

/// The file in the shadow that holds the fragment's provider sections alone,
/// which `city.toml`'s include names there in place of the fragment.
pub const FRAGMENT: &str = "policy-mend-routes.toml";

/// The city's directory itself, its links resolved, as gc resolves the path
/// it is given: names relative to the city and to its parent are read from
/// there.
fn real(city: &Path) -> Result<PathBuf, String> {
    fs::canonicalize(city)
        .map_err(|error| format!("cannot resolve the path of {}: {error}", city.display()))
}

/// The shadow of `city`: a directory beside the city's directory itself,
/// named for it.
pub fn path(city: &Path) -> Result<PathBuf, String> {
    let city = real(city)?;
    let (Some(parent), Some(name)) = (city.parent(), city.file_name()) else {
        return Err(format!(
            "{} has no directory to stand beside",
            city.display()
        ));
    };
    let mut shadow = std::ffi::OsString::from(".");
    shadow.push(name);
    shadow.push(".policy-mend");
    Ok(parent.join(shadow))
}

/// Read `gc config show --json` and `gc agent list --json` of `city` as
/// Gas City resolves it with `bare`, the fragment's provider sections alone,
/// in place of the fragment at `fragment`. The shadow is removed once they are
/// read, whatever they answer.
pub fn read(
    city: &Path,
    fragment: &Path,
    bare: &str,
    env: &Env,
) -> Result<(String, String), String> {
    let shadow = Shadow::make(city, fragment, bare)?;
    read_city_for_apply(&shadow.path, env).map_err(|error| {
        format!("the city does not load with the fragment's agent entries left out either: {error}")
    })
}

/// `gc config show --json` of `city` with `whole` in the fragment's place.
pub(super) fn config(
    city: &Path,
    fragment: &Path,
    whole: &str,
    env: &Env,
) -> Result<String, String> {
    let shadow = Shadow::make(city, fragment, whole)?;
    gc_apply(&shadow.path, env, &["config", "show", "--json"]).map(|output| output.stdout)
}

/// The shadow while it stands; dropping it removes it.
struct Shadow {
    path: PathBuf,
}

impl Shadow {
    /// Every entry of `city` but `city.toml` is linked into the shadow, so
    /// that a name relative to the city reaches the same file, and one
    /// relative to its parent the same, since the shadow stands beside the
    /// city's directory itself. Its `city.toml` is the city's, with each
    /// include that names `fragment` naming the shadow's provider sections
    /// instead.
    fn make(city: &Path, fragment: &Path, bare: &str) -> Result<Self, String> {
        let city = real(city)?;
        let toml = city.join("city.toml");
        let text = fs::read_to_string(&toml)
            .map_err(|error| format!("cannot read {}: {error}", toml.display()))?;
        let mut config: toml::Table = toml::from_str(&text)
            .map_err(|error| format!("cannot parse {}: {error}", toml.display()))?;
        let path = path(&city)?;
        let bare_path = path.join(FRAGMENT);
        let mut named = 0;
        let includes = config
            .get_mut("include")
            .and_then(toml::Value::as_array_mut);
        for name in includes.into_iter().flatten() {
            if name
                .as_str()
                .is_some_and(|name| resolve::names_fragment(&city, name, fragment))
            {
                *name = toml::Value::String(bare_path.display().to_string());
                named += 1;
            }
        }
        if named == 0 {
            return Err(format!(
                "{} does not include the fragment {}, so the fragment is not what stops the city",
                toml.display(),
                fragment.display()
            ));
        }
        let shadow_text = toml::to_string(&config)
            .map_err(|error| format!("cannot write the shadow's city.toml: {error}"))?;

        // Whatever stands at the shadow's name, a shadow a killed mend left
        // among them, is left as it is: its shape alone cannot tell who made
        // it.
        fs::create_dir(&path).map_err(|error| match error.kind() {
            std::io::ErrorKind::AlreadyExists => format!(
                "{} is in the way of the mend's shadow; a mend killed before it removed \
                 its shadow leaves one there; look at it, remove it and run the mend again",
                path.display()
            ),
            _ => format!("cannot make the shadow {}: {error}", path.display()),
        })?;
        let shadow = Self { path };
        let write = |file: &Path, text: &str| {
            fs::write(file, text)
                .map_err(|error| format!("cannot write {}: {error}", file.display()))
        };
        write(&bare_path, bare)?;
        let entries = fs::read_dir(&city)
            .map_err(|error| format!("cannot read {}: {error}", city.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("cannot read {}: {error}", city.display()))?;
            let name = entry.file_name();
            if name == "city.toml" {
                continue;
            }
            if name == FRAGMENT {
                return Err(format!(
                    "{} holds {FRAGMENT}, the name the shadow gives the provider sections",
                    city.display()
                ));
            }
            std::os::unix::fs::symlink(city.join(&name), shadow.path.join(&name)).map_err(
                |error| format!("cannot link {} into the shadow: {error}", name.display()),
            )?;
        }
        write(&shadow.path.join("city.toml"), &shadow_text)?;
        Ok(shadow)
    }
}

impl Drop for Shadow {
    fn drop(&mut self) {
        // `remove_dir_all` removes a link and never what it reaches.
        let _ = fs::remove_dir_all(&self.path);
    }
}
