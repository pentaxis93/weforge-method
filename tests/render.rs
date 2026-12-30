//! What a session is given: every prompt, rendered by Gas City's own renderer
//! from the packs as a city imports them. `gc prime --strict` succeeds past a
//! missing passage and past a call it left unexpanded, so both are looked for
//! in what it prints.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The shared passages every session that hands work on reads.
const SHARED: [&str; 5] = [
    "what-and-how",
    "to-a-person",
    "nothing-checks-itself",
    "reason-sets-reach",
    "unequal-clocks",
];

/// The places a person's own pack fills. Gas City renders nothing for a slot
/// nobody defines, so a prompt that misspells one drops the person's text.
const SLOTS: [&str; 5] = [
    "mayor-charter",
    "city-facts",
    "liaison-charter",
    "hand-design-research",
    "strategy-tool",
];

fn marker(slot: &str) -> String {
    format!("the person's own {slot}")
}

/// What a fragment's file renders after its last action: the text a session
/// that is given the fragment reads.
fn passage(fragment: &str) -> String {
    let text = fs::read_to_string(Path::new(ROOT).join(fragment)).unwrap();
    let body = text.trim_end().strip_suffix("{{- end }}").unwrap();
    let mut body = body.split_once("}}").unwrap().1.trim_start();
    if body.starts_with("{{- /*") {
        body = body.split_once("*/ -}}").unwrap().1.trim_start();
    }
    assert!(
        !body.contains("{{"),
        "{fragment}: passage has template actions"
    );
    body.trim().to_owned()
}

fn shared(name: &str) -> String {
    passage(&format!(
        "template-fragments/weforge-method-{name}.template.md"
    ))
}

struct City {
    home: tempfile::TempDir,
    path: PathBuf,
}

impl City {
    /// A city with one rig that imports the pack, and Superpowers beside it
    /// where the source of Gas City's packs is at hand.
    fn new(upstream: Option<&str>) -> City {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("city");
        let rig = home.path().join("rig");
        fs::create_dir_all(path.join(".gc")).unwrap();
        fs::create_dir_all(&rig).unwrap();
        let mut packs = vec![("weforge-method", ROOT.to_owned())];
        if let Some(upstream) = upstream {
            packs.push(("superpowers", format!("{upstream}/superpowers")));
            packs.push((
                "weforge-superpowers",
                format!("{ROOT}/methodologies/superpowers"),
            ));
        }
        let imports = |prefix: &str| -> String {
            packs
                .iter()
                .map(|(name, source)| format!("\n[{prefix}.{name}]\nsource = {source:?}\n"))
                .collect()
        };
        fs::write(
            path.join("pack.toml"),
            format!(
                "[pack]\nname = \"fixture\"\nschema = 2\n{}",
                imports("imports")
            ),
        )
        .unwrap();
        fs::write(
            path.join("city.toml"),
            format!(
                "[workspace]\nprovider = \"claude\"\n\n[providers.claude]\nbase = \"builtin:claude\"\n\n[providers.codex]\nbase = \"builtin:codex\"\n\n[[rigs]]\nname = \"rig\"\n{}",
                imports("rigs.imports")
            ),
        )
        .unwrap();
        fs::write(
            path.join(".gc/site.toml"),
            format!("workspace_name = \"fixture\"\n\n[[rig]]\nname = \"rig\"\npath = {rig:?}\n"),
        )
        .unwrap();
        City { home, path }
    }

    fn fill_the_slots(&self) {
        let fragments = self.path.join("template-fragments");
        fs::create_dir(&fragments).unwrap();
        let defines: String = SLOTS
            .iter()
            .map(|slot| format!("{{{{ define \"{slot}\" }}}}{}{{{{ end }}}}\n", marker(slot)))
            .collect();
        fs::write(fragments.join("own.template.md"), defines).unwrap();
    }

    /// The prompt a session of `agent` is given, with no call left in it.
    fn prime(&self, agent: &str) -> String {
        let home = self.home.path();
        let out = Command::new("gc")
            .arg("--city")
            .arg(&self.path)
            .args(["prime", "--strict", agent])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", home)
            .env("GC_HOME", home.join("gc"))
            .output()
            .expect("gc runs");
        let printed = String::from_utf8(out.stdout).unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            out.status.success()
                && !printed.is_empty()
                && !printed.contains("{{")
                && !printed.contains("<no value>")
                && !stderr.lines().any(|line| [
                    "gc: shared template ",
                    "gc: prompt template ",
                    "gc: inject_fragment "
                ]
                .iter()
                .any(|prefix| line.starts_with(prefix))),
            "gc cannot render {agent}: {stderr}"
        );
        printed
    }
}

fn given_once(agent: &str, printed: &str, passages: &[String]) {
    for passage in passages {
        assert_eq!(
            printed.matches(passage.as_str()).count(),
            1,
            "{agent} is not given, once, the passage that opens {passage:.80?}"
        );
    }
}

/// The package's check (`nix flake check`) builds in a sandbox that names
/// itself and provides gc and the source of Gas City's packs, so there a
/// missing one fails. A run elsewhere without it says what it left out.
fn at_hand<T>(found: Option<T>, what: &str) -> Option<T> {
    if found.is_none() {
        assert!(
            std::env::var_os("NIX_BUILD_TOP").is_none(),
            "the package's check has no {what}"
        );
        eprintln!("skipped: no {what}");
    }
    found
}

#[test]
fn every_prompt_is_given_whole_with_its_passages_and_the_person_s_own_text() {
    if at_hand(Command::new("gc").arg("version").output().ok(), "gc").is_none() {
        return;
    }
    let upstream = at_hand(
        std::env::var("GASCITY_PACKS_SRC").ok(),
        "GASCITY_PACKS_SRC to render the Superpowers roles",
    );
    // A city without either optional pack or its own slots renders too.
    let plain = City::new(None);
    for agent in [
        "weforge-method.mayor",
        "weforge-method.liaison",
        "weforge-method.hand",
    ] {
        plain.prime(agent);
    }
    let city = City::new(upstream.as_deref());
    city.fill_the_slots();

    for entry in fs::read_dir(Path::new(ROOT).join("agents")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let (hand, scopes): (bool, &[&str]) = match name.as_str() {
            "mayor" | "liaison" => (false, &[""]),
            _ => (true, &["", "rig/"]),
        };
        let mut passages: Vec<String> = SHARED.into_iter().map(shared).collect();
        passages.push(shared("operator-intent"));
        let slots: &[&str] = match name.as_str() {
            "mayor" => {
                passages.extend([shared("kinds"), shared("charge-record")]);
                if upstream.is_some() {
                    passages.push(passage(
                        "methodologies/superpowers/template-fragments/weforge-methodology.template.md",
                    ));
                }
                &["mayor-charter", "city-facts", "strategy-tool"]
            }
            "liaison" => {
                passages.push(shared("kinds"));
                &["liaison-charter", "strategy-tool"]
            }
            _ => {
                passages.push(shared("charge-record"));
                &["hand-design-research"]
            }
        };
        passages.extend(slots.iter().map(|slot| marker(slot)));

        for scope in scopes {
            let agent = format!("{scope}weforge-method.{name}");
            let printed = city.prime(&agent);
            given_once(&agent, &printed, &passages);
            // The shared passages come first in the list, in the order a
            // prompt gives them.
            let shared = passages[..SHARED.len()].iter();
            assert!(
                shared
                    .map(|passage| printed.find(passage.as_str()))
                    .is_sorted(),
                "{agent}: the shared passages are out of order"
            );
            // What a city renders holds no machine's path of the pack's and
            // no pointer to a file the factory does not ship.
            let given = printed
                .replace(&city.home.path().display().to_string(), "")
                .replace(ROOT, "");
            for private in [
                "/var/mnt/",
                "/var/home/",
                "/home/",
                "/run/secrets",
                "babbie",
                "rad:z",
                "CONTRIBUTING",
            ] {
                assert!(!given.contains(private), "{agent}: renders {private:?}");
            }
            if !hand {
                continue;
            }
            assert!(
                printed.contains(&format!("gc bd --city {}", city.path.display())),
                "{agent}: the city's path is not rendered"
            );
            let claim = printed.find("gc hook --claim --json").unwrap();
            for later in ["gc bd show", "gc mail", "weforge-method.loop"] {
                let at = printed
                    .find(later)
                    .unwrap_or_else(|| panic!("{agent}: missing {later}"));
                assert!(claim < at, "{agent}: {later} comes before the claim");
            }
        }
    }

    // A pool worker's prompt is upstream's, which calls the worker role this
    // pack's fragment replaces.
    if upstream.is_some() {
        let agent = "rig/superpowers.code-reviewer";
        let printed = city.prime(agent);
        let worker = fs::read_to_string(
            Path::new(ROOT)
                .join("methodologies/superpowers/template-fragments/gc-role-worker.template.md"),
        )
        .unwrap();
        let body = worker.trim_end().strip_suffix("{{- end }}").unwrap();
        let body = body.split_once("}}").unwrap().1;
        let mut rest = printed.as_str();
        for part in body
            .split("{{ .AgentName }}")
            .flat_map(|part| part.split("{{ .TemplateName }}"))
        {
            assert!(
                !part.contains("{{"),
                "worker fragment has an unchecked action"
            );
            let part = part.trim();
            rest = rest
                .split_once(part)
                .unwrap_or_else(|| panic!("{agent}: missing worker passage {part:.80?}"))
                .1;
        }
    }
}
