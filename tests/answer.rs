//! `gc weforge-method answer` writes the factory's answer on a proposal, and
//! only then the entries it covers. Each scenario runs through the launcher
//! `commands/answer/run.sh`, which finds the program by name, with shell
//! stand-ins for the stores and the forge.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};
use support::{Harness, stand_in};

const PROPOSAL: &str = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";
const HELD: &str = "comment:1@2026-12-01T00:00:00.000Z";
const NEW: &str = "comment:2@2026-12-02T00:00:00.000Z";
const REVIEW: &str = "review:3@2026-12-02T00:00:00.000Z";

/// A city of one rig, `wm`, whose stores and forge are files that the
/// stand-ins read; every call is a line of `calls`.
struct Answer {
    h: Harness,
    city: PathBuf,
    d: PathBuf,
}

impl Answer {
    fn new() -> Self {
        let h = Harness::new();
        let city = h.root.path().join("city");
        let d = h.root.path().join("fake");
        fs::create_dir(&city).unwrap();
        fs::create_dir(&d).unwrap();
        let dir = d.display().to_string();
        let gc = format!(
            r#"shift 2
printf 'gc %s\n' "$(printf '%s ' "$@" | tr '\n' ' ')" >>'{dir}/calls'
case "$*" in
  "rig list --json") echo '{{"rigs":[{{"name":"weforge-method","prefix":"wm","hq":false}}]}}' ;;
  *" show wm-part --json") cat '{dir}/part' ;;
  *" update wm-part "*) [ -f '{dir}/refuse' ] && exit 1; exit 0 ;;
  "mail send "*) [ -f '{dir}/unsent' ] && exit 1; echo '{{"id":"notice","notified":true}}' ;;
  *) : ;;
esac
"#
        );
        let forge = format!(
            r#"printf 'forge %s\n' "$*" >>'{dir}/calls'
cat '{dir}/forge'
exit "$(cat '{dir}/status')"
"#
        );
        stand_in(&h.bin.join("gc"), &gc);
        stand_in(&h.bin.join("weforge-forge"), &forge);
        let answer = Self { h, city, d };
        answer.file("body", "The factory will do it.\n");
        answer.waits(&[("weforge.wait.read", HELD)]);
        answer.forge(json!({"id": "c-9", "announced": true}), 0);
        answer
    }

    fn file(&self, name: &str, text: impl AsRef<str>) {
        fs::write(self.d.join(name), text.as_ref()).unwrap();
    }

    /// The bead `wm-part`, with a wait's record and `more` among its keys.
    fn waits(&self, more: &[(&str, &str)]) {
        let mut metadata = json!({
            "weforge.wait.proposal": PROPOSAL,
            "weforge.wait.repository": "/repo",
            "weforge.wait.since": "2026-12-01T00:00:00Z",
        });
        for (key, value) in more {
            metadata[*key] = json!(value);
        }
        self.part(metadata);
    }

    fn part(&self, metadata: Value) {
        let part = json!([{
            "id": "wm-part",
            "status": "open",
            "labels": ["a-feature"],
            "metadata": metadata,
        }]);
        self.file("part", part.to_string());
    }

    fn forge(&self, said: Value, status: i32) {
        self.file("forge", said.to_string());
        self.file("status", status.to_string());
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("HOME".into(), "/home/someone".into());
        let built = Path::new(env!("CARGO_BIN_EXE_weforge-wait"))
            .parent()
            .unwrap();
        let path = env["PATH"].clone();
        env.insert("PATH".into(), format!("{path}:{}", built.display()));
        let mut command = Command::new("sh");
        command
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/answer/run.sh"))
            .args(args)
            .current_dir(&self.d)
            .env_clear()
            .envs(env);
        command
    }

    /// Answer with `entries`, and give the run and its calls.
    fn answer(&self, entries: &str, exit: i32) -> (Output, Vec<String>) {
        let _ = fs::remove_file(self.d.join("calls"));
        let output = self
            .command(&["wm-part", "--body-file", "body", "--entries", entries])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(exit), "{output:?}");
        let calls = fs::read_to_string(self.d.join("calls"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect();
        (output, calls)
    }
}

fn mails(calls: &[String]) -> Vec<&String> {
    calls
        .iter()
        .filter(|call| call.starts_with("gc mail send "))
        .collect()
}

fn writes(calls: &[String]) -> Vec<&String> {
    calls
        .iter()
        .filter(|call| call.contains(" update "))
        .collect()
}

fn at(calls: &[String], words: &str) -> usize {
    calls
        .iter()
        .position(|call| call.contains(words))
        .unwrap_or_else(|| panic!("no {words:?} in {calls:?}"))
}

#[test]
fn the_entries_are_added_only_once_the_comment_is_written() {
    let answer = Answer::new();
    let both = format!("{NEW},{REVIEW}");

    let (output, calls) = answer.answer(&both, 0);

    let comment = format!("forge --repo /repo comment {PROPOSAL} --body-file ");
    assert!(at(&calls, &comment) < at(&calls, " update "), "{calls:?}");
    let writes = writes(&calls);
    assert_eq!(writes.len(), 1, "{calls:?}");
    assert!(
        writes[0].contains(&format!("weforge.wait.read={HELD} {NEW} {REVIEW}")),
        "{}",
        writes[0]
    );
    assert!(!writes[0].contains("unanswered"), "{}", writes[0]);
    assert!(mails(&calls).is_empty(), "{calls:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "answered: c-9\n");
}

#[test]
fn a_refusal_gone_adds_nothing_records_unanswered_and_mails() {
    let answer = Answer::new();
    answer.forge(json!({"refused": "gone"}), 3);

    let (_, calls) = answer.answer(NEW, 2);

    let writes = writes(&calls);
    assert_eq!(writes.len(), 1, "{calls:?}");
    assert!(
        writes[0].contains("weforge.wait.unanswered=gone: "),
        "{}",
        writes[0]
    );
    assert!(!writes[0].contains("weforge.wait.read"), "{}", writes[0]);
    assert_eq!(mails(&calls).len(), 1, "{calls:?}");
    assert!(
        mails(&calls)[0].contains("a-feature in weforge-method"),
        "{calls:?}"
    );
    // The mail goes before the note that would stop it.
    assert!(
        at(&calls, "mail send") < at(&calls, " update "),
        "{calls:?}"
    );
}

#[test]
fn a_failure_of_the_forge_s_write_does_the_same() {
    let answer = Answer::new();
    answer.forge(json!({"error": "cannot read the key\nand more"}), 1);

    let (_, calls) = answer.answer(NEW, 1);

    let writes = writes(&calls);
    assert_eq!(writes.len(), 1, "{calls:?}");
    assert!(
        writes[0]
            .trim_end()
            .ends_with("weforge.wait.unanswered=failed: cannot read the key"),
        "{}",
        writes[0]
    );
    assert_eq!(mails(&calls).len(), 1, "{calls:?}");
}

#[test]
fn a_second_failure_of_the_same_kind_mails_nothing_more() {
    let answer = Answer::new();
    answer.waits(&[("weforge.wait.unanswered", "gone: it is gone")]);
    answer.forge(json!({"refused": "gone"}), 3);

    let (_, calls) = answer.answer(NEW, 2);

    assert!(mails(&calls).is_empty(), "{calls:?}");
    let writes = writes(&calls);
    assert_eq!(writes.len(), 1, "{calls:?}");
    assert!(
        writes[0].contains("weforge.wait.unanswered=gone: "),
        "{}",
        writes[0]
    );
    assert!(!writes[0].contains("weforge.wait.read"), "{}", writes[0]);
}

#[test]
fn a_mail_that_fails_leaves_no_note_so_the_next_failure_mails() {
    let answer = Answer::new();
    answer.forge(json!({"refused": "gone"}), 3);
    answer.file("unsent", "");

    let (_, calls) = answer.answer(NEW, 1);

    assert!(writes(&calls).is_empty(), "{calls:?}");
}

#[test]
fn a_success_removes_unanswered() {
    let answer = Answer::new();
    answer.waits(&[("weforge.wait.unanswered", "gone: it is gone")]);

    let (_, calls) = answer.answer(NEW, 0);

    let writes = writes(&calls);
    assert_eq!(writes.len(), 1, "{calls:?}");
    assert!(
        writes[0].contains("--unset-metadata weforge.wait.unanswered"),
        "{}",
        writes[0]
    );
    assert!(
        writes[0].contains(&format!("weforge.wait.read={NEW}")),
        "{}",
        writes[0]
    );
}

#[test]
fn a_record_that_cannot_be_written_still_says_the_comment_is() {
    let answer = Answer::new();
    answer.file("refuse", "");

    let (output, _) = answer.answer(NEW, 1);

    assert_eq!(String::from_utf8_lossy(&output.stdout), "answered: c-9\n");
}

#[test]
fn a_malformed_entry_key_refuses_before_the_comment() {
    let answer = Answer::new();

    for entries in ["comment:2", "note:2@3", ""] {
        let (output, calls) = answer.answer(&format!("{NEW},{entries}"), 2);

        assert!(calls.is_empty(), "{entries:?}: {calls:?}");
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(said.contains(&format!("{entries:?}")), "{said}");
    }
}

#[test]
fn a_bead_with_no_wait_is_refused_before_the_comment() {
    let answer = Answer::new();
    answer.part(json!({}));

    let (_, calls) = answer.answer(NEW, 2);

    assert!(at(&calls, "show wm-part --json") > 0, "{calls:?}");
    assert!(
        calls.iter().all(|call| !call.starts_with("forge ")),
        "{calls:?}"
    );
    assert!(writes(&calls).is_empty(), "{calls:?}");
}

#[test]
fn the_note_names_no_home_path() {
    let answer = Answer::new();
    answer.forge(
        json!({"error": "cannot read /home/someone/.radicle/keys"}),
        1,
    );

    let (_, calls) = answer.answer(NEW, 1);

    assert!(
        calls.iter().all(|call| !call.contains("/home/someone")),
        "{calls:?}"
    );
    assert!(at(&calls, "cannot read ~/.radicle/keys") > 0);
}

#[test]
fn the_mail_carries_no_store_id() {
    let answer = Answer::new();
    answer.forge(json!({"error": "no bead wm-other here"}), 1);

    let (_, calls) = answer.answer(NEW, 1);

    let mails = mails(&calls);
    assert_eq!(mails.len(), 1, "{calls:?}");
    assert!(!mails[0].contains("wm-"), "{}", mails[0]);
}
