//! Every program reports its build commit and the definition's Cargo version.

use std::process::Command;

/// Each program but the test double, by the name `--version` prints.
const PROGRAMS: [(&str, &str); 29] = [
    ("weforge-alarm", env!("CARGO_BIN_EXE_weforge-alarm")),
    ("weforge-benchmark", env!("CARGO_BIN_EXE_weforge-benchmark")),
    ("weforge-bridge", env!("CARGO_BIN_EXE_weforge-bridge")),
    ("weforge-capacity", env!("CARGO_BIN_EXE_weforge-capacity")),
    ("weforge-clear", env!("CARGO_BIN_EXE_weforge-clear")),
    ("weforge-close", env!("CARGO_BIN_EXE_weforge-close")),
    ("weforge-channel", env!("CARGO_BIN_EXE_weforge-channel")),
    ("weforge-derive", env!("CARGO_BIN_EXE_weforge-derive")),
    (
        "weforge-evidence-check",
        env!("CARGO_BIN_EXE_weforge-evidence-check"),
    ),
    ("weforge-forge", env!("CARGO_BIN_EXE_weforge-forge")),
    (
        "weforge-github-token",
        env!("CARGO_BIN_EXE_weforge-github-token"),
    ),
    (
        "weforge-github-send",
        env!("CARGO_BIN_EXE_weforge-github-send"),
    ),
    ("weforge-identity", env!("CARGO_BIN_EXE_weforge-identity")),
    ("weforge-hand", env!("CARGO_BIN_EXE_weforge-hand")),
    ("weforge-item", env!("CARGO_BIN_EXE_weforge-item")),
    ("weforge-launch", env!("CARGO_BIN_EXE_weforge-launch")),
    (
        "weforge-merged-check",
        env!("CARGO_BIN_EXE_weforge-merged-check"),
    ),
    ("weforge-models", env!("CARGO_BIN_EXE_weforge-models")),
    ("weforge-own-pack", env!("CARGO_BIN_EXE_weforge-own-pack")),
    ("weforge-pin", env!("CARGO_BIN_EXE_weforge-pin")),
    ("weforge-policy", env!("CARGO_BIN_EXE_weforge-policy")),
    ("weforge-settings", env!("CARGO_BIN_EXE_weforge-settings")),
    ("weforge-stop", env!("CARGO_BIN_EXE_weforge-stop")),
    ("weforge-wait", env!("CARGO_BIN_EXE_weforge-wait")),
    ("weforge-prompt", env!("CARGO_BIN_EXE_weforge-prompt")),
    ("weforge-wake", env!("CARGO_BIN_EXE_weforge-wake")),
    ("weforge-watch", env!("CARGO_BIN_EXE_weforge-watch")),
    ("weforge-watchdog", env!("CARGO_BIN_EXE_weforge-watchdog")),
    (
        "weforge-wheel-entry",
        env!("CARGO_BIN_EXE_weforge-wheel-entry"),
    ),
];

/// The `[[bin]]` names in `Cargo.toml`, so the list above cannot go stale.
fn declared_programs() -> Vec<String> {
    let manifest: toml::Table = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
    )
    .unwrap()
    .parse()
    .unwrap();
    manifest["bin"]
        .as_array()
        .unwrap()
        .iter()
        .map(|bin| bin["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_list_holds_every_program_but_the_double() {
    let mut listed: Vec<String> = PROGRAMS.iter().map(|(name, _)| name.to_string()).collect();
    listed.push("weforge-test-double".to_string());
    listed.sort();
    let mut declared = declared_programs();
    declared.sort();
    assert_eq!(
        listed, declared,
        "PROGRAMS must name every [[bin]] but the double"
    );
}

#[test]
fn every_program_prints_its_name_a_commit_and_the_version() {
    let commit = weforge_method::version::COMMIT;
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        commit == "unknown"
            || (commit.len() == 40
                && commit
                    .bytes()
                    .all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))),
        "the build commit must be 40 lowercase hex digits or unknown"
    );
    for (name, path) in PROGRAMS {
        let output = Command::new(path).arg("--version").output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success(),
            "{name} --version must exit 0, got {:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            stdout,
            format!("{name} {commit} {version}\n"),
            "{name} --version must print its name, build commit and Cargo version on one line"
        );
    }
}
