//! The city's settings file, `weforge.toml`: its tables and keys, what an
//! invalid one turns off, the factory's example, and `weforge-settings`.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;
use weforge_method::settings::{self, KEYS, Settings};

const EXAMPLE: &str = "factory/weforge.example.toml";

fn city(text: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("weforge.toml"), text).unwrap();
    dir
}

fn env(pairs: &[(&str, &str)]) -> HashMap<OsString, OsString> {
    pairs
        .iter()
        .map(|(key, value)| (OsString::from(key), OsString::from(value)))
        .collect()
}

fn refused(text: &str) -> String {
    let dir = city(text);
    settings::load(dir.path())
        .expect_err("the file is invalid")
        .to_string()
}

fn example() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(EXAMPLE)).unwrap()
}

#[test]
fn an_absent_file_sets_nothing() {
    let dir = TempDir::new().unwrap();
    let settings = settings::load(dir.path()).unwrap();
    assert_eq!(settings, Settings::default());
    assert!(!settings.autonomy.merge);
    assert!(settings.autonomy.proposal_deadline.is_none());
    assert!(settings.autonomy.publish_stores.is_empty());
}

#[test]
fn the_whole_table_is_read() {
    let dir = city(concat!(
        "[autonomy]\nmerge = \"factory\"\nproposal_deadline = \"3d\"\npublish_stores = [\"one\", \"two\"]\n",
        "[watchdog]\ncity_ping = \"/p/city\"\nliaison_bound = \"20m\"\n",
        "[channel]\nescalation_ping = \"/p/escalation\"\n",
        "[wake]\nquiet = \"2h\"\nchecks_key = \"/p/key\"\n",
    ));
    let settings = settings::load(dir.path()).unwrap();
    assert!(settings.autonomy.merge);
    let deadline = settings.autonomy.proposal_deadline.unwrap();
    assert_eq!((deadline.text.as_str(), deadline.secs), ("3d", 259_200));
    assert_eq!(settings.autonomy.publish_stores, ["one", "two"]);
    assert_eq!(settings.watchdog.city_ping, Some(PathBuf::from("/p/city")));
    assert_eq!(settings.watchdog.liaison_bound.unwrap().secs, 1200);
    assert_eq!(
        settings.channel.escalation_ping,
        Some(PathBuf::from("/p/escalation"))
    );
    assert_eq!(settings.wake.quiet.unwrap().variable(), "7200s");
    assert_eq!(settings.wake.checks_key, Some(PathBuf::from("/p/key")));
}

#[test]
fn the_variable_wins_over_the_file_for_an_integration() {
    let from_file = PathBuf::from("/from/file");
    let both = env(&[("WEFORGE_X", "/from/variable")]);
    assert_eq!(
        settings::integration(&both, "WEFORGE_X", Some(&from_file)),
        Some(PathBuf::from("/from/variable"))
    );
    for unset in [env(&[]), env(&[("WEFORGE_X", "")])] {
        assert_eq!(
            settings::integration(&unset, "WEFORGE_X", Some(&from_file)),
            Some(from_file.clone())
        );
        assert_eq!(
            settings::integration::<PathBuf>(&unset, "WEFORGE_X", None),
            None
        );
    }
}

/// Each of the three, with variables named like the integrations' set.
#[test]
fn no_variable_sets_an_autonomy_setting() {
    let dir = TempDir::new().unwrap();
    let out = settings_program(
        dir.path(),
        "check",
        &[
            ("WEFORGE_AUTONOMY_MERGE", "factory"),
            ("WEFORGE_AUTONOMY_PROPOSAL_DEADLINE", "72h"),
            ("WEFORGE_AUTONOMY_PUBLISH_STORES", "one"),
            ("WEFORGE_BRIDGE_PUSH", "one"),
        ],
    );
    assert!(out.status.success());
    let out = autonomy(
        dir.path(),
        &[
            ("WEFORGE_AUTONOMY_MERGE", "factory"),
            ("WEFORGE_AUTONOMY_PROPOSAL_DEADLINE", "72h"),
            ("WEFORGE_AUTONOMY_PUBLISH_STORES", "one"),
            ("WEFORGE_BRIDGE_PUSH", "one"),
        ],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(stdout.matches(": off (").count(), 3, "{stdout}");
    // The library reads the file alone: it takes no environment.
    let settings = settings::load(dir.path()).unwrap();
    assert_eq!(settings.autonomy, Default::default());
}

#[test]
fn an_unknown_table_or_key_is_an_error_named() {
    for (text, named) in [
        ("[autonomy]\nmrege = \"factory\"\n", "[autonomy] mrege"),
        ("[chanel]\nescalation_ping = \"/p\"\n", "[chanel]"),
        ("merge = \"factory\"\n", "merge"),
        ("[autonomy]\nmerge = \"operator\"\n", "[autonomy] merge"),
        ("[autonomy]\nmerge = true\n", "[autonomy] merge"),
        (
            "[autonomy]\npublish_stores = \"one\"\n",
            "[autonomy] publish_stores",
        ),
        ("[wake]\nquiet = \"15s\"\n", "[wake] quiet"),
        ("[watchdog]\ncity_ping = \"\"\n", "[watchdog] city_ping"),
        ("[autonomy\n", "line 1"),
    ] {
        let error = refused(text);
        assert!(error.contains("weforge.toml"), "{text:?}: {error}");
        assert!(error.contains(named), "{text:?}: {error}");
    }
    let both = refused("[autonomy]\none = 1\n[wake]\ntwo = 2\n");
    assert!(both.contains("[autonomy] one"), "{both}");
    assert!(both.contains("[wake] two"), "{both}");
}

#[test]
fn a_deadline_under_24_hours_is_an_error() {
    for short in ["23h", "1439m", "0d"] {
        let error = refused(&format!("[autonomy]\nproposal_deadline = \"{short}\"\n"));
        assert!(error.contains("[autonomy] proposal_deadline"), "{error}");
        assert!(error.contains("24h"), "{error}");
    }
    for long_enough in ["24h", "1440m", "1d"] {
        let dir = city(&format!(
            "[autonomy]\nproposal_deadline = \"{long_enough}\"\n"
        ));
        assert!(settings::load(dir.path()).is_ok(), "{long_enough}");
    }
}

#[test]
fn an_invalid_file_turns_no_setting_on() {
    let dir = city(
        "[autonomy]\nmerge = \"factory\"\nproposal_deadline = \"72h\"\npublish_stores = [\"one\"]\n[channel]\nescalation_ping = \"/p\"\nextra = 1\n",
    );
    assert_eq!(settings::load_or_report(dir.path()), Settings::default());
}

#[test]
fn the_example_parses_and_sets_nothing() {
    let text = example();
    for line in text.lines() {
        assert!(
            line.is_empty() || line.starts_with('#'),
            "not commented: {line}"
        );
    }
    let dir = city(&text);
    assert_eq!(settings::load(dir.path()).unwrap(), Settings::default());

    // Its values are ones the factory takes once their lines are uncommented.
    let uncommented: String = text
        .lines()
        .filter_map(|line| line.strip_prefix("# "))
        .filter(|line| {
            line.starts_with('[')
                || KEYS
                    .iter()
                    .flat_map(|(_, keys)| keys.iter())
                    .any(|key| line.starts_with(&format!("{key} = ")))
        })
        .map(|line| format!("{line}\n"))
        .collect();
    let dir = city(&uncommented);
    let settings = settings::load(dir.path()).unwrap();
    assert!(settings.autonomy.merge, "{uncommented}");
    assert!(settings.wake.checks_key.is_some(), "{uncommented}");
}

#[test]
fn the_example_shows_every_key_the_factory_knows() {
    let text = example();
    for (table, keys) in KEYS {
        assert!(text.contains(&format!("\n# [{table}]\n")), "[{table}]");
        for key in keys {
            assert!(text.contains(&format!("\n# {key} = ")), "{table}.{key}");
        }
    }
}

fn settings_program(city: &Path, verb: &str, vars: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-settings"));
    command.arg(verb).env_clear();
    for (key, value) in vars {
        command.env(key, value);
    }
    command.arg("--city").arg(city).output().unwrap()
}

#[test]
fn check_exits_zero_for_a_valid_or_absent_file_and_one_for_an_invalid_one() {
    let absent = TempDir::new().unwrap();
    assert_eq!(
        settings_program(absent.path(), "check", &[]).status.code(),
        Some(0)
    );
    let valid = city("[autonomy]\nmerge = \"factory\"\n");
    assert_eq!(
        settings_program(valid.path(), "check", &[]).status.code(),
        Some(0)
    );
    let invalid = city("[autonomy]\nmrege = 1\nproposal_deadline = \"1h\"\n");
    let out = settings_program(invalid.path(), "check", &[]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(stdout.lines().count(), 2, "{stdout}");
    assert!(stdout.contains("[autonomy] mrege"), "{stdout}");
    assert!(stdout.contains("[autonomy] proposal_deadline"), "{stdout}");
}

#[test]
fn check_takes_the_city_from_gc_s_variables_and_refuses_none() {
    let invalid = city("nonsense = 1\n");
    for variable in ["GC_CITY", "GC_CITY_PATH"] {
        let out = Command::new(env!("CARGO_BIN_EXE_weforge-settings"))
            .arg("check")
            .env_clear()
            .env(variable, invalid.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{variable}");
    }
    let out = Command::new(env!("CARGO_BIN_EXE_weforge-settings"))
        .arg("check")
        .env_clear()
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

/// `autonomy` run for `city` by the pack's command.
fn autonomy(city: &Path, vars: &[(&str, &str)]) -> Output {
    let built = Path::new(env!("CARGO_BIN_EXE_weforge-settings"))
        .parent()
        .unwrap();
    let path = format!(
        "{}:{}",
        built.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut command = Command::new("sh");
    command
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/autonomy/run.sh"))
        .env_clear()
        .env("PATH", path)
        .env("GC_CITY", city);
    for (key, value) in vars {
        command.env(key, value);
    }
    command.output().unwrap()
}

#[test]
fn the_autonomy_command_prints_each_setting_and_the_file() {
    const OFF: &str = "merge: off (the operator merges each proposal)\n\
proposal_deadline: off (every proposal waits for the operator)\n\
publish_stores: off (no store is published)\n";

    let absent = TempDir::new().unwrap();
    let out = autonomy(absent.path(), &[]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{OFF}file: none\n")
    );

    let set = city(
        "[autonomy]\nmerge = \"factory\"\nproposal_deadline = \"72h\"\npublish_stores = [\"one\", \"two\"]\n",
    );
    let out = autonomy(set.path(), &[]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!(
            "merge: on\nproposal_deadline: 72h\npublish_stores: one, two\nfile: {}\n",
            set.path().join("weforge.toml").display()
        )
    );

    let invalid = city("[autonomy]\nmerge = \"factory\"\nmrege = 1\n");
    let out = autonomy(invalid.path(), &[]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let error = stdout.strip_prefix(OFF).expect("every setting is off");
    assert!(error.starts_with("error: "), "{stdout}");
    assert!(error.contains("[autonomy] mrege"), "{stdout}");
}
