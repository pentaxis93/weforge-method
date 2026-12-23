//! The template a city is made from and WeForge's defaults it includes: one
//! source, a copy for Claude and one for Codex, and nothing in either that an
//! owner would have to take out.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};
use weforge_method::capacity::routes::State;
use weforge_method::capacity::table as capacity;
use weforge_method::policy::fragment::{self, Providers};
use weforge_method::policy::resolve::resolve_with;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PROVIDERS: [&str; 2] = ["claude", "codex"];
const BINDINGS: [&str; 3] = ["weforge-method.mayor", "weforge-method.liaison", "bd.dog"];

fn factory() -> PathBuf {
    Path::new(ROOT).join("factory")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn parse(text: &str) -> Table {
    text.parse().unwrap_or_else(|e| panic!("{e}: {text}"))
}

fn files(dir: &Path, under: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, under, found);
        } else {
            found.push(path.strip_prefix(under).unwrap().to_owned());
        }
    }
}

/// A provider's copy of the template, composed as `nix/template.nix` composes
/// it: each file of `factory/template/` with `@provider@` named and the lines
/// `@capacity@` and `@routes@` replaced by the provider's.
fn copy(provider: &str) -> BTreeMap<String, String> {
    let template = factory().join("template");
    let lines = parse(&read(&factory().join(format!("providers/{provider}.toml"))));
    let line = |key: &str| lines[key].as_str().unwrap().to_owned();
    let mut found = Vec::new();
    files(&template, &template, &mut found);
    found
        .into_iter()
        .map(|name| {
            let text = read(&template.join(&name))
                .replace("@provider@", provider)
                .replace("@capacity@\n", &line("capacity"))
                .replace("@routes@\n", &line("routes"));
            assert!(!text.contains('@') || !text.contains("@\n"), "{text}");
            (name.to_string_lossy().into_owned(), text)
        })
        .collect()
}

fn defaults(name: &str) -> Table {
    parse(&read(&factory().join(format!("defaults/{name}.toml"))))
}

fn names(files: &BTreeMap<String, String>) -> Vec<&str> {
    files.keys().map(String::as_str).collect()
}

#[test]
fn the_copies_differ_only_in_the_provider_s_lines() {
    let [claude, codex] = PROVIDERS.map(copy);
    assert_eq!(
        names(&claude),
        [
            ".gitignore",
            "capacity.toml",
            "city.toml",
            "overrides.toml",
            "pack.toml",
            "routes.toml",
            "template-fragments/README.md",
        ]
    );
    assert_eq!(names(&claude), names(&codex));
    for name in [
        ".gitignore",
        "overrides.toml",
        "pack.toml",
        "template-fragments/README.md",
    ] {
        assert_eq!(claude[name], codex[name], "{name}");
    }
    // city.toml differs in the provider's name alone.
    assert_eq!(
        claude["city.toml"].replace("claude", "codex"),
        codex["city.toml"]
    );
    // Outside the provider's own lines, capacity.toml and routes.toml have one
    // source, which names no provider.
    for name in ["city.toml", "capacity.toml", "routes.toml"] {
        let source = read(&factory().join("template").join(name));
        for provider in PROVIDERS {
            assert!(!source.contains(provider), "{name} names {provider}");
        }
    }
}

#[test]
fn city_toml_holds_no_orders_session_patch_or_named_session() {
    for provider in PROVIDERS {
        let city = parse(&copy(provider)["city.toml"]);
        for table in ["orders", "session", "daemon", "named_session", "providers"] {
            assert!(!city.contains_key(table), "{provider}: {table}");
        }
        // Its one patch is of the provider, which routes.toml declares.
        let patches = city["patches"].as_table().unwrap();
        assert_eq!(patches.keys().collect::<Vec<_>>(), ["providers"]);
        assert_eq!(patches["providers"][0]["name"].as_str(), Some(provider));
        assert_eq!(
            city["include"].as_array().unwrap(),
            &[
                "factory/defaults/city.toml".to_owned(),
                format!("factory/defaults/{provider}.toml"),
                "routes.toml".to_owned(),
                "overrides.toml".to_owned(),
            ]
            .map(Value::from)
        );
        assert_eq!(city["workspace"]["provider"].as_str(), Some(provider));
    }
}

#[test]
fn every_import_is_a_path_with_no_version() {
    let files = copy("claude");
    let pack = parse(&files["pack.toml"]);
    let city = parse(&files["city.toml"]);
    let imports = pack["imports"].as_table().unwrap();
    let rigs = city["defaults"]["rig"]["imports"].as_table().unwrap();
    assert_eq!(imports.len(), 6);
    assert_eq!(rigs.len(), 4);
    for (name, import) in imports.iter().chain(rigs) {
        let import = import.as_table().unwrap();
        assert_eq!(import.keys().collect::<Vec<_>>(), ["source"], "{name}");
        assert!(
            import["source"]
                .as_str()
                .unwrap()
                .starts_with("./factory/packs/"),
            "{name}"
        );
    }
}

#[test]
fn the_template_s_pack_toml_says_where_an_owner_s_pack_is_imported() {
    for provider in PROVIDERS {
        let text = &copy(provider)["pack.toml"];
        // A comment after the factory's last import names the README, where an
        // owner reads how a pack of their own is imported.
        let (_, after) = text.rsplit_once("\nsource = ").expect("an import");
        assert!(
            after
                .lines()
                .skip(1)
                .any(|line| line.starts_with('#') && line.contains("README")),
            "{provider}: {after}"
        );
    }
}

#[test]
fn the_gitignore_names_the_link_the_lock_and_the_projections_and_not_the_settings_file() {
    let text = &copy("claude")[".gitignore"];
    let lines: Vec<&str> = text.lines().collect();
    for line in [
        ".gc/",
        ".beads/*",
        "!.beads/identity.toml",
        ".beads/proxieddb/",
        ".beads-credential-key",
        ".dolt/",
        ".dolt-backup/",
        "*.db",
        "*.gate.lock*",
        ".claude/",
        ".agents/",
        "/.config/",
        "/.cache/",
        "/factory",
        "/packs.lock",
        "/.mcp.json",
        "/.codex/",
    ] {
        assert!(lines.contains(&line), "{line}");
    }
    for name in ["weforge.toml", "routes.toml", "capacity.toml"] {
        assert!(!text.contains(name), "{name} is the city's to keep");
    }
}

#[test]
fn the_overrides_file_says_where_an_override_and_a_setting_go() {
    let text = copy("claude")["overrides.toml"].clone();
    assert!(parse(&text).is_empty(), "comments only: {text}");
    for phrase in [
        "included last",
        "capacity.toml",
        "never\n# here",
        "[orders], [daemon] and [session]",
        "restates the whole table",
        "weforge.toml",
        "factory/weforge.example.toml",
    ] {
        assert!(text.contains(phrase), "{phrase}");
    }
}

#[test]
fn the_defaults_turn_no_setting_on() {
    let city = defaults("city");
    for order in city["orders"]["overrides"].as_array().unwrap() {
        let Some(env) = order.get("env").and_then(Value::as_table) else {
            continue;
        };
        for (variable, value) in env {
            assert!(!variable.starts_with("WEFORGE_"), "{variable}");
            assert!(!value.as_str().unwrap().contains('/'), "{variable}");
        }
    }
    for name in ["city", "claude", "codex"] {
        let text = read(&factory().join(format!("defaults/{name}.toml")));
        assert!(!text.contains("WEFORGE_"), "{name}");
        assert!(!text.contains("[autonomy]"), "{name}");
    }
}

#[test]
fn the_patches_name_the_agents_by_their_bindings() {
    for provider in PROVIDERS {
        let file = defaults(provider);
        let patched: Vec<&str> = file["patches"]["agent"]
            .as_array()
            .unwrap()
            .iter()
            .map(|patch| patch["name"].as_str().unwrap())
            .collect();
        // A rig's roles are not patched here: Gas City refuses to load a city
        // whose patch names an agent it lacks, and a new city has no rig.
        assert_eq!(patched, BINDINGS, "{provider}");
    }
    let sessions = defaults("city")["named_session"].clone();
    let pairs: Vec<(&str, &str)> = sessions
        .as_array()
        .unwrap()
        .iter()
        .map(|session| {
            (
                session["name"].as_str().unwrap(),
                session["template"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        pairs,
        [
            ("mayor", "weforge-method.mayor"),
            ("liaison", "weforge-method.liaison")
        ]
    );
}

fn table(provider: &str) -> capacity::Table {
    let city = tempfile::tempdir().unwrap();
    fs::write(
        city.path().join("capacity.toml"),
        &copy(provider)["capacity.toml"],
    )
    .unwrap();
    capacity::load(city.path()).unwrap_or_else(|e| panic!("{provider}: {e}"))
}

#[test]
fn each_copy_s_capacity_table_loads() {
    for provider in PROVIDERS {
        let table = table(provider);
        assert_eq!(table.dir, Path::new(".gc/weforge-capacity"));
        assert_eq!(table.providers.keys().collect::<Vec<_>>(), [provider]);
        assert!(table.warnings.is_empty(), "{:?}", table.warnings);
    }
}

#[test]
fn the_starting_routes_are_the_policy_s_provider_sections() {
    for provider in PROVIDERS {
        let written = fragment::render(
            &table(provider),
            &State::default(),
            &[],
            &Providers::new(provider, []),
        )
        .unwrap();
        assert_eq!(copy(provider)["routes.toml"], written, "{provider}");
    }
}

#[test]
fn the_defaults_give_each_city_agent_its_kind_s_route() {
    for provider in PROVIDERS {
        let table = table(provider);
        let file = defaults(provider);
        for (patch, kind) in file["patches"]["agent"].as_array().unwrap().iter().zip([
            "orchestrate",
            "orchestrate",
            "upkeep",
        ]) {
            let route = resolve_with(
                &table,
                || Ok(provider.to_owned()),
                kind,
                Some(provider),
                None,
            )
            .unwrap();
            let options = &patch["option_defaults"];
            assert_eq!(options["model"].as_str(), Some(route.model.as_str()));
            assert_eq!(options["effort"].as_str(), Some(route.effort.as_str()));
        }
    }
}
