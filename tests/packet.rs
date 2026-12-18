//! `weforge-packet`'s frame: the command line, its `packets.toml` reader and the
//! launcher `commands/packet/run.sh`. Every scenario runs the built program or
//! the launcher over a city of its own in a temporary directory; none reads the
//! operator's home or runs a model. The repositories' names are invented.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use support::{Harness, stand_in};
use weforge_method::packet::config::sha256_hex;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// A city with a `packets.toml`, and a place to run the program from.
struct Cut {
    harness: Harness,
    city: PathBuf,
    question: PathBuf,
}

impl Cut {
    fn new(packets_toml: &str) -> Cut {
        let harness = Harness::new();
        let city = harness.root.path().join("city");
        fs::create_dir(&city).unwrap();
        fs::write(city.join("packets.toml"), packets_toml).unwrap();
        let question = harness.root.path().join("question.md");
        fs::write(&question, "How should the site's pages be named?\n").unwrap();
        Cut {
            harness,
            city,
            question,
        }
    }

    /// The program with the test's own `HOME`, no `XDG_STATE_HOME`, and the
    /// harness's environment, so that nothing of the operator's is read.
    fn command(&self) -> Command {
        let home = self.harness.root.path().join("home");
        fs::create_dir_all(&home).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-packet"));
        command
            .current_dir(self.harness.root.path())
            .env_clear()
            .envs(self.harness.env())
            .env("HOME", home)
            .env("WEFORGE_PACK_DIR", env!("CARGO_MANIFEST_DIR"))
            .env_remove("XDG_STATE_HOME");
        command
    }

    /// `scan` over the invented `site` repository, whatever `packets.toml` says.
    fn scan(&self) -> Output {
        self.command()
            .arg("--city")
            .arg(&self.city)
            .args(["scan", "--kind", "design-change", "--dest", "site"])
            .args(["--repo", "site", "--question"])
            .arg(&self.question)
            .output()
            .unwrap()
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const SITE: &str = r#"
dir = "/unused/ledger"

[repos.site]
path = "/unused/site"
public = true
"#;

#[test]
fn the_sha256_matches_known_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn packets_toml_refuses_unknown_keys_and_model_keys() {
    for extra in [
        "model = \"model-mid\"\n",
        "unknown_key = true\n",
        "[selector]\nmodel = \"model-mid\"\n",
    ] {
        let cut = Cut::new(&format!("{extra}{SITE}"));
        let output = cut.scan();
        assert_eq!(
            output.status.code(),
            Some(2),
            "{extra:?}: {}",
            stderr(&output)
        );
        assert!(output.stdout.is_empty(), "{extra:?}");
        assert!(stderr(&output).contains("packets.toml"), "{extra:?}");
    }
    // A repository's table refuses unknown keys too.
    let cut = Cut::new(&SITE.replace("public = true", "public = true\nmodel = \"model-mid\""));
    assert_eq!(cut.scan().status.code(), Some(2));
}

#[test]
fn a_configuration_error_exits_2_whichever_subcommand_was_asked() {
    let cut = Cut::new(&format!("model = \"model-mid\"\n{SITE}"));
    let question = cut.question.to_string_lossy().into_owned();
    for args in [
        vec![
            "scan",
            "--kind",
            "design-change",
            "--dest",
            "site",
            "--repo",
            "site",
            "--question",
            question.as_str(),
        ],
        vec!["deps", "--repo", "site", "pattern"],
        vec!["audit", "pkt-1", "--spec", "spec.md"],
        vec!["miss", "list"],
        vec!["stats"],
    ] {
        let output = cut
            .command()
            .arg("--city")
            .arg(&cut.city)
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("packets.toml"),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_name_in_repos_and_app_reachable_is_refused() {
    let cut = Cut::new(&format!(
        "{SITE}\n[privacy.app_reachable.site]\npath = \"/unused/site\"\nlocal_dep_scan = true\n"
    ));
    let output = cut.scan();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("site"), "{}", stderr(&output));
}

#[test]
fn a_missing_city_or_packets_toml_is_a_usage_error() {
    let cut = Cut::new(SITE);
    // No --city and no GC_CITY.
    let output = cut
        .command()
        .args([
            "scan",
            "--kind",
            "design-change",
            "--dest",
            "site",
            "--repo",
            "site",
            "--question",
        ])
        .arg(&cut.question)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("GC_CITY"), "{}", stderr(&output));
    // A city without a packets.toml.
    fs::remove_file(cut.city.join("packets.toml")).unwrap();
    assert_eq!(cut.scan().status.code(), Some(2));
    // --config names the file, wherever it is.
    let elsewhere = cut.harness.root.path().join("elsewhere.toml");
    fs::write(&elsewhere, "unknown_key = true\n").unwrap();
    let output = cut
        .command()
        .arg("--city")
        .arg(&cut.city)
        .arg("--config")
        .arg(&elsewhere)
        .args(["stats"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn a_subcommand_not_built_yet_says_so_and_exits_1() {
    let cut = Cut::new(SITE);
    let output = cut.scan();
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains("scan is not built yet"));
}

#[test]
fn the_command_passes_the_pack_root() {
    let harness = Harness::new();
    stand_in(
        &harness.bin.join("weforge-packet"),
        "printf '%s\\n' \"$WEFORGE_PACK_DIR\"\n",
    );
    let launcher = root().join("commands/packet/run.sh");
    let run = |pack_dir: Option<&str>| {
        let mut command = Command::new("sh");
        command
            .arg(&launcher)
            .current_dir(harness.root.path())
            .env_clear()
            .envs(harness.env());
        if let Some(dir) = pack_dir {
            command.env("WEFORGE_PACK_DIR", dir);
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    };

    // Unset, the launcher prints the repository's own root.
    let printed = fs::canonicalize(run(None)).unwrap();
    assert_eq!(printed, fs::canonicalize(root()).unwrap());
    // Set, it keeps the value it was given.
    assert_eq!(run(Some("/given/pack/dir")), "/given/pack/dir");

    let mode = fs::metadata(&launcher).unwrap().permissions().mode();
    assert_eq!(mode & 0o111, 0o111, "run.sh is executable: {mode:o}");
    let text = fs::read_to_string(&launcher).unwrap();
    assert!(text.starts_with("#!/bin/sh\n"));
    assert!(text.trim_end().ends_with("exec weforge-packet \"$@\""));
}

#[test]
fn the_help_names_every_subcommand_and_exit_code() {
    let help = fs::read_to_string(root().join("commands/packet/help.md")).unwrap();
    for name in [
        "scan",
        "deps",
        "build",
        "assemble",
        "audit",
        "miss add",
        "miss close",
        "miss list",
        "stats",
    ] {
        assert!(help.contains(name), "help.md names {name}");
    }
    for code in ["`0`", "`1`", "`2`", "`3`"] {
        assert!(help.contains(code), "help.md names the exit code {code}");
    }
}

#[test]
fn the_program_reports_its_version_and_lists_its_subcommands() {
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-packet"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    for name in [
        "scan", "deps", "build", "assemble", "audit", "miss", "stats",
    ] {
        assert!(help.contains(name), "--help names {name}: {help}");
    }
    for flag in ["--city", "--config"] {
        assert!(help.contains(flag), "--help names {flag}: {help}");
    }
}
