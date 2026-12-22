//! loop-in-city: check evidence through the CLI and strict local gc answers.
mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;
use weforge_method::state::evidence_dir;

struct Case {
    h: Harness,
    city: PathBuf,
    file: PathBuf,
    rigs: Value,
    step: Value,
    root: Value,
}

impl Case {
    fn new(text: &str) -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        let directory = evidence_dir(&city, "loop-in-city", "hq-build");
        fs::create_dir_all(&directory).unwrap();
        let file = directory.join("evidence with spaces.md");
        fs::write(&file, text).unwrap();
        let root = json!({"metadata": {"weforge.publish.evidence_path": file}});
        Self {
            h,
            city,
            file,
            root,
            rigs: json!({"rigs": [
                {"name": "city", "prefix": "hq"},
                {"name": "method", "prefix": "wm"},
                {"name": "commons", "prefix": "wc"}
            ]}),
            step: json!([{"metadata": {"gc.root_bead_id": "hq-build"}}]),
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap()
    }

    fn command(&self) -> Command {
        let mut answers = Map::new();
        for (rest, value) in [
            (vec!["rig", "list", "--json"], &self.rigs),
            (
                vec!["bd", "--rig", "method", "show", "wm-step", "--json"],
                &self.step,
            ),
            (
                vec!["bd", "--rig", "city", "show", "hq-build", "--json"],
                &self.root,
            ),
        ] {
            let mut args = vec!["--city".to_string(), self.city.display().to_string()];
            args.extend(rest.into_iter().map(String::from));
            let key = serde_json::to_string(&json!(["gc", args])).unwrap();
            answers.insert(key, json!([{"stdout": value.to_string(), "code": 0}]));
        }
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(answers).to_string()).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-evidence-check"));
        command
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(self.h.env())
            .env("GC_CITY", &self.city)
            .env("STUB_FIXTURE", fixture)
            .env("STUB_LOG", &self.h.log);
        command
    }

    fn file(&self) -> Output {
        self.run(&[self.file.to_str().unwrap()])
    }
}

fn status(output: &Output, expected: i32) {
    assert_eq!(
        output.status.code(),
        Some(expected),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn an_id_of_any_scope_fails_naming_its_line() {
    let case = Case::new("# loop-in-city\nwm-a1 and wc-b2\nthen wm-c3\n");
    let output = case.file();
    status(&output, 1);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2: wm-a1\n2: wc-b2\n3: wm-c3\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn a_slug_and_a_commit_pass() {
    let output = Case::new("loop-in-city: a4c3816ef06bb1aa03250bb7a97b8634a417b2de\n").file();
    status(&output, 0);
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn a_word_that_only_looks_like_a_prefix_passes() {
    let output = Case::new("wm- wmx-1 swm-a1 _wm-a1 éwm-a1 wm-a1_ wm-a1Z WM-a1\n").file();
    status(&output, 0);
    assert!(output.stdout.is_empty());
}

#[test]
fn ids_with_children_are_found() {
    let output = Case::new("(wm-x1y2.3), wm-z9.2.17; wm-a1!wm-b2\n").file();
    status(&output, 1);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1: wm-x1y2.3\n1: wm-z9.2.17\n1: wm-a1\n1: wm-b2\n"
    );
}

#[test]
fn the_city_prefix_counts() {
    let output = Case::new("A city build hq-a1\n").file();
    status(&output, 1);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1: hq-a1\n");
}

#[test]
fn bead_mode_reads_the_root_and_names_each_store_and_city() {
    let case = Case::new("# loop-in-city\nwm-a1\n");
    let output = case.run(&["--bead", "wm-step"]);
    status(&output, 1);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "2: wm-a1\n");
    let args: Vec<_> = case
        .h
        .calls()
        .into_iter()
        .map(|call| call["argv"].clone())
        .collect();
    assert_eq!(
        args,
        vec![
            json!(["--city", case.city, "rig", "list", "--json"]),
            json!([
                "--city", case.city, "bd", "--rig", "method", "show", "wm-step", "--json"
            ]),
            json!([
                "--city", case.city, "bd", "--rig", "city", "show", "hq-build", "--json"
            ]),
        ]
    );
}

#[test]
fn missing_metadata_fails_naming_the_key() {
    for key in ["gc.root_bead_id", "weforge.publish.evidence_path"] {
        for value in [Value::Null, json!(""), json!(" "), json!(42)] {
            let mut case = Case::new("loop-in-city");
            if key == "gc.root_bead_id" {
                case.step[0]["metadata"][key] = value;
            } else {
                case.root["metadata"][key] = value;
            }
            let output = case.run(&["--bead", "wm-step"]);
            status(&output, 2);
            assert!(String::from_utf8_lossy(&output.stderr).contains(key));
            assert!(output.stdout.is_empty());
        }
    }
}

#[test]
fn the_explicit_city_overrides_the_environment() {
    let case = Case::new("loop-in-city");
    let output = case
        .command()
        .env("GC_CITY", "/wrong-city")
        .args([
            case.file.to_str().unwrap(),
            "--city",
            case.city.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    status(&output, 0);
}

#[test]
fn unreadable_files_and_bad_arguments_exit_two() {
    let case = Case::new("loop-in-city");
    fs::remove_file(&case.file).unwrap();
    status(&case.file(), 2);
    for args in [
        vec![],
        vec!["--bead"],
        vec!["--unknown"],
        vec!["--bead", "wm-step", case.file.to_str().unwrap()],
    ] {
        status(&case.run(&args), 2);
    }
    let output = case
        .command()
        .env_remove("GC_CITY")
        .arg(&case.file)
        .output()
        .unwrap();
    status(&output, 2);
    assert!(String::from_utf8_lossy(&output.stderr).contains("city"));
}

#[test]
fn malformed_prefix_evidence_is_refused() {
    for rigs in [
        json!({}),
        json!({"rigs": []}),
        json!({"rigs": [{}]}),
        json!({"rigs": [{"name": "method", "prefix": ""}]}),
    ] {
        let mut case = Case::new("loop-in-city");
        case.rigs = rigs;
        let output = case.file();
        status(&output, 2);
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn an_unknown_or_ambiguous_store_is_refused() {
    for rigs in [
        json!({"rigs": [{"name": "city", "prefix": "hq"}]}),
        json!({"rigs": [{"name": "method", "prefix": "wm"}, {"name": "other", "prefix": "wm"}]}),
    ] {
        let mut case = Case::new("loop-in-city");
        case.rigs = rigs;
        status(&case.run(&["--bead", "wm-step"]), 2);
    }
}

#[test]
fn the_shim_finds_the_checker_by_name_and_passes_the_iteration() {
    let case = Case::new("wm-a1");
    symlink(
        env!("CARGO_BIN_EXE_weforge-evidence-check"),
        case.h.bin.join("weforge-evidence-check"),
    )
    .unwrap();
    let command = case.command();
    // Build the same explicit environment for the executable POSIX shim.
    let env: Vec<_> = command
        .get_envs()
        .map(|(key, value)| (key.to_owned(), value.map(ToOwned::to_owned)))
        .collect();
    let mut shim = Command::new(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/scripts/checks/evidence.sh"),
    );
    shim.current_dir(case.h.root.path()).env_clear();
    for (key, value) in env {
        if let Some(value) = value {
            shim.env(key, value);
        }
    }
    let output = shim.env("GC_BEAD_ID", "wm-step").output().unwrap();
    status(&output, 1);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1: wm-a1\n");
    // The real checker remains read-only.
    assert_eq!(fs::read_to_string(&case.file).unwrap(), "wm-a1");
}

/// A part made by `gc weforge-method derive` may carry an artifact root in the
/// rig's checkout; its evidence is written to the pack's evidence directory.
fn derive_made(case: &mut Case, evidence: PathBuf) {
    let rig = case.h.root.path().join("rig");
    let artifact_root = rig.join("docs/superpowers/builds/loop-in-city-5");
    fs::create_dir_all(rig.join(".git")).unwrap();
    fs::create_dir_all(&artifact_root).unwrap();
    record(case, evidence);
    case.root["metadata"]["weforge.publish.artifact_root"] = json!(artifact_root);
}

/// Write a clean evidence file at `evidence` and record it on the helper root.
fn record(case: &mut Case, evidence: PathBuf) {
    fs::create_dir_all(evidence.parent().unwrap()).unwrap();
    fs::write(&evidence, "# loop-in-city\n").unwrap();
    case.root = json!({"metadata": {"weforge.publish.evidence_path": evidence}});
}

/// The place a city's evidence lies, spelled out as the publish step writes it.
fn place(city: &Path) -> PathBuf {
    city.join(".gc/runtime/packs/weforge-method/evidence")
}

fn refused(case: &Case) {
    let output = case.run(&["--bead", "wm-step"]);
    status(&output, 2);
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let named = format!("{}/", place(&case.city).display());
    assert!(stderr.contains(&named), "{stderr}");
}

#[test]
fn a_derive_made_parts_publish_gets_an_evidence_path_outside_its_checkout() {
    let mut case = Case::new("unused");
    let evidence = place(&case.city).join("loop-in-city/publish-hq-build/evidence.md");
    derive_made(&mut case, evidence);
    status(&case.run(&["--bead", "wm-step"]), 0);
}

#[test]
fn evidence_outside_the_pack_s_evidence_directory_is_refused() {
    let mut case = Case::new("unused");
    let root = case.h.root.path().to_path_buf();
    let state = case.city.join(".gc/runtime/packs/weforge-method");
    for outside in [
        root.join("scratch/loop-in-city/publish-hq-build/evidence.md"),
        root.join("rig/docs/superpowers/builds/loop-in-city-5/evidence.md"),
        case.city.join("evidence.md"),
        state.join("evidence.md"),
        state.join("evidence-old/loop-in-city/evidence.md"),
        place(&root.join("another-city")).join("loop-in-city/publish-hq-build/evidence.md"),
    ] {
        record(&mut case, outside);
        refused(&case);
    }
    // A climb back out of the directory is judged where it arrives.
    record(&mut case, state.join("climbed.md"));
    case.root["metadata"]["weforge.publish.evidence_path"] =
        json!(place(&case.city).join("../climbed.md"));
    refused(&case);
}

#[test]
fn evidence_outside_is_refused_before_the_city_has_an_evidence_directory() {
    let mut case = Case::new("unused");
    fs::remove_dir_all(place(&case.city)).unwrap();
    let outside = case.h.root.path().join("evidence.md");
    record(&mut case, outside);
    refused(&case);
}

#[test]
fn a_path_linked_out_of_the_evidence_directory_is_refused() {
    let mut case = Case::new("unused");
    let inside = case
        .h
        .root
        .path()
        .join("rig/docs/superpowers/builds/loop-in-city-5");
    fs::create_dir_all(&inside).unwrap();
    let linked = place(&case.city).join("linked");
    symlink(&inside, &linked).unwrap();
    derive_made(&mut case, linked.join("evidence.md"));
    refused(&case);
}

#[test]
fn evidence_in_it_passes() {
    let mut case = Case::new("unused");
    // A city may be a checkout of its own, which holds its runtime directory.
    fs::create_dir(case.city.join(".git")).unwrap();
    let evidence = place(&case.city).join("loop-in-city/publish-hq-build/evidence.md");
    record(&mut case, evidence);
    status(&case.run(&["--bead", "wm-step"]), 0);
    // The place is read from the city the check is given.
    let output = case
        .command()
        .env("GC_CITY", "/wrong-city")
        .args(["--bead", "wm-step", "--city", case.city.to_str().unwrap()])
        .output()
        .unwrap();
    status(&output, 0);
}

#[test]
fn evidence_passes_where_the_city_s_runtime_directory_is_a_link() {
    let mut case = Case::new("unused");
    let elsewhere = case.h.root.path().join("elsewhere");
    fs::rename(case.city.join(".gc/runtime"), &elsewhere).unwrap();
    symlink(&elsewhere, case.city.join(".gc/runtime")).unwrap();
    let evidence = place(&case.city).join("loop-in-city/publish-hq-build/evidence.md");
    record(&mut case, evidence);
    status(&case.run(&["--bead", "wm-step"]), 0);
}

#[test]
fn a_relative_evidence_path_is_refused() {
    let mut case = Case::new("loop-in-city");
    case.root["metadata"]["weforge.publish.evidence_path"] = json!("evidence.md");
    fs::write(case.h.root.path().join("evidence.md"), "loop-in-city").unwrap();
    let output = case.run(&["--bead", "wm-step"]);
    status(&output, 2);
    assert!(String::from_utf8_lossy(&output.stderr).contains("absolute"));
    refused(&case);
}

#[test]
fn a_file_named_on_the_command_line_is_checked_wherever_it_lies() {
    // Committed evidence is checked by hand, in a checkout.
    let case = Case::new("unused");
    let file = case.h.root.path().join("committed.md");
    fs::write(&file, "wm-a1\n").unwrap();
    let output = case.run(&["committed.md"]);
    status(&output, 1);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1: wm-a1\n");
}

/// A delivery tree holding the files a change commits, beside the evidence.
fn delivery_tree(case: &Case, files: &[&str]) -> PathBuf {
    let tree = case.h.root.path().join("publish-hq-build");
    for file in files {
        let path = tree.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "text\n").unwrap();
    }
    tree
}

#[test]
fn with_a_tree_a_link_that_does_not_resolve_from_docs_evidence_fails() {
    // A build's report links its own files, which no proposal commits.
    let case = Case::new(concat!(
        "# loop-in-city\n",
        "| Approved requirements | [requirements.md](requirements.md) |\n",
        "See [the record](../adr/0001-x.md#status) and [a report](reports/r.md).\n",
        "![diagram](../../img/a.png)\n",
    ));
    let tree = delivery_tree(&case, &["docs/adr/0001-x.md"]);
    let output = case.run(&[
        case.file.to_str().unwrap(),
        "--tree",
        tree.to_str().unwrap(),
    ]);
    status(&output, 1);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2: missing requirements.md\n3: missing reports/r.md\n4: missing ../../img/a.png\n"
    );
}

#[test]
fn with_a_tree_links_that_resolve_and_text_that_is_not_a_link_pass() {
    // docs/evidence/ need not exist yet: the evidence may be the tree's first.
    let case = Case::new(concat!(
        "# loop-in-city\n",
        "[the record](../adr/0001-x.md) [readme](../../README.md) [here](#risks)\n",
        "[forge](https://radicle.xyz/x.md) [mail](mailto:a@b.c)\n",
        "`requirements.md` and `[plan](plan.md)`\n",
        "```\n[tasks](tasks.md)\n```\n",
        "~~~\n[report](report.md)\n~~~\n",
    ));
    let tree = delivery_tree(&case, &["docs/adr/0001-x.md", "README.md"]);
    let output = case.run(&[
        case.file.to_str().unwrap(),
        "--tree",
        tree.to_str().unwrap(),
    ]);
    status(&output, 0);
    assert!(output.stdout.is_empty());
}

#[test]
fn a_link_that_climbs_out_of_the_tree_fails() {
    // The fixture file sits beside the tree, so only the climb can refuse it.
    let case = Case::new("[outside](../../../answers.json)\n");
    let tree = delivery_tree(&case, &["README.md"]);
    let output = case.run(&[
        case.file.to_str().unwrap(),
        "--tree",
        tree.to_str().unwrap(),
    ]);
    status(&output, 1);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1: missing ../../../answers.json\n"
    );
}

#[test]
fn without_a_tree_links_are_not_judged_but_ids_still_are() {
    // write-evidence's gate runs before the delivery tree exists.
    let output = Case::new("[requirements.md](requirements.md) wm-a1\n").file();
    status(&output, 1);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1: wm-a1\n");
}

#[test]
fn ids_and_missing_links_are_both_reported() {
    let case = Case::new("[tasks.md](tasks.md)\nwm-a1\n");
    let tree = delivery_tree(&case, &["README.md"]);
    let output = case.run(&[
        case.file.to_str().unwrap(),
        "--tree",
        tree.to_str().unwrap(),
    ]);
    status(&output, 1);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2: wm-a1\n1: missing tasks.md\n"
    );
}

#[test]
fn a_tree_that_is_not_a_directory_is_an_error_not_a_finding() {
    // A mistyped delivery worktree must not park as missing links.
    let case = Case::new("[the record](../adr/0001-x.md)\n");
    let absent = case.h.root.path().join("no-such-worktree");
    let output = case.run(&[
        case.file.to_str().unwrap(),
        "--tree",
        absent.to_str().unwrap(),
    ]);
    status(&output, 2);
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no-such-worktree"));
}
