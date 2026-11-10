//! The neutral pack's `prepare-review` for the convoy review: it shadows the
//! base's step at its path, does the base's duties on a passing drain and holds
//! on a failed one.

use std::fs;
use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HOLD: &str = "assets/workflows/build-from-convoy-base/prepare-review.md";

fn root() -> PathBuf {
    PathBuf::from(ROOT)
}

fn squash(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("{} is missing", path.display()))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_hold_shadows_the_bases_step_at_its_path() {
    assert!(root().join(HOLD).is_file(), "{HOLD} is missing");
    assert!(
        !root()
            .join("methodologies/superpowers/assets/workflows/build-from-convoy-base")
            .exists(),
        "the integration pack ships nothing under build-from-convoy-base"
    );
}

#[test]
fn a_passing_drain_does_the_bases_duties() {
    let text = squash(&root().join(HOLD));
    for rule in [
        "`gc.implementation.summary_path`",
        "`gc.build.implementation_summary_path`",
        "`build-from-review-base`",
        "Do not review or fix code",
        "`gc.kind=drain`",
        "`gc.build.implementation_drain_outcome`",
        "closed `gc.outcome=pass`",
        "and the drain has not failed",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
}

#[test]
fn a_failed_drain_holds_and_mails_once() {
    let text = squash(&root().join(HOLD));
    for rule in [
        "`gc.drain_manifest.v1`",
        "`weforge.build.failed_items`",
        "`weforge.build.failed_reasons`",
        "--status blocked",
        "--assignee \"\"",
        "gc.work_outcome=blocked",
        "drain_failed: <n> of <m> items",
        "gc mail send mayor --notify --dedup weforge.build.drain_failed:<build root id>",
        "or the drain failed",
        "neither its `gc.outcome` nor `gc.build.implementation_drain_outcome` is `fail`",
        "An aggregate failure holds the step even when every item root says pass",
        "one label other than `member:*`",
        "gc weforge-method stop <build root>",
        "Never close the step",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    assert!(
        !text.contains("gc.outcome=fail"),
        "a held step never records a failed outcome"
    );
}
