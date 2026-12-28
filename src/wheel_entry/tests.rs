use std::time::Instant;

use serde_json::Value;

use super::*;
use crate::city::City as Reach;

const BLOB: &str = "db8334e41b0f12973d797a714a0d871aa6261e20";

/// What a run of the case would tell: a key, its reader and its line.
type Said = (String, String, String);

#[test]
fn field_notes_close_belongs_to_the_public_draft() {
    assert!(!notes_closed(None, None));
    assert!(!notes_closed(Some("none\n"), Some(BLOB)));
    assert!(notes_closed(Some("none\n"), None));
    assert!(notes_closed(Some(&format!("{BLOB}\n")), Some(BLOB)));
    assert!(!notes_closed(Some(&format!("{BLOB}\n")), None));
    assert!(!notes_closed(Some("other\n"), Some(BLOB)));
    assert!(!notes_closed(Some("none\nother\n"), None));
}

#[test]
fn one_named_package_identifies_the_sealing() {
    let member = "sitting-20261217T092543Z/packages/salt-and-void.apk";
    assert_eq!(archive_face(member), Some("salt-and-void"));
    assert_eq!(face_slug("Salt & Void"), "salt-and-void");
    assert_eq!(face_slug(" Two___Words "), "two-words");
    assert_eq!(archive_face(&format!("{member}\n{member}")), None);
    assert_eq!(archive_face("other/packages/salt-and-void.apk"), None);
    assert_eq!(
        archive_face("sitting-20261217T092543Z/packages/../a.apk"),
        None
    );
}

#[test]
fn ignore_unfinished_uploads_and_unrecognized_names() {
    assert!(archive_name("sealing-20261217T092543Z-9c060f201ab8.tar"));
    assert!(!archive_name(
        "sealing-20261217T092543Z-9c060f201ab8.tar.part"
    ));
    assert!(!archive_name("sealing-not-a-time-9c060f201ab8.tar"));
    assert!(!archive_name("sealing-20261217T092543Z-9c060f201zx8.tar"));
}

#[test]
fn sweep_reminds_then_resumes_one_charge_from_the_pushed_close() {
    reminds_then_resumes(None, false);
}

/// A minimal table for `takes_kind`.
const POLICY_TABLE: &str = r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"

[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "medium" }

[policy]
speed = "standard"
second = "none"

[kinds.implement]
tier = "middleweight"
why = "After a detailed plan, a middleweight model is plenty."
"#;

#[test]
fn sweep_names_the_kind_only_in_a_city_with_a_policy() {
    reminds_then_resumes(Some(POLICY_TABLE), true);
}

/// Look, from a reminder to a started hand in a city whose
/// `capacity.toml` is `table`, or which has none; `policy` is whether that
/// gives the hand command a policy, and so whether it needs `--kind`.
fn reminds_then_resumes(table: Option<&str>, policy: bool) {
    use std::process::Command;

    let temp = tempfile::tempdir().unwrap();
    let city = temp.path();
    if let Some(table) = table {
        fs::write(city.join("capacity.toml"), table).unwrap();
    }
    assert_eq!(crate::hand::takes_kind(city).unwrap(), policy);
    // The stub hand command answers as the real one does in such a city.
    if policy {
        fs::write(city.join("policy"), "").unwrap();
    }
    let repo = city.join("record");
    let working = repo.join("workings/5-trial");
    fs::create_dir_all(&working).unwrap();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(&repo)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    git(&["init", "-q"]);
    git(&["config", "user.name", "Fixture"]);
    git(&["config", "user.email", "fixture@example.invalid"]);
    fs::write(working.join("working.toml"), "face = \"Trial\"\n").unwrap();
    let publish_record = || {
        git(&["add", "workings"]);
        git(&["commit", "-qm", "Update the synthetic working"]);
        git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&["update-ref", "refs/remotes/rad/main", "HEAD"]);
    };
    publish_record();

    let inbox = city.join("in");
    fs::create_dir(&inbox).unwrap();
    let archive = inbox.join("sealing-20261217T092543Z-9c060f201ab8.tar");
    fs::write(&archive, "").unwrap();

    let bin = city.join("bin");
    fs::create_dir(&bin).unwrap();
    let script = |name: &str, body: &str| {
        crate::stand_in::stand_in(&bin.join(name), &format!("#!/bin/sh\nset -eu\n{body}"));
    };
    script(
        "tar",
        r#"
case "$4" in
*-ffffffffffff.tar) printf '%s\n' sitting-20261217T092543Z/packages/broken.apk ;;
*) printf '%s\n' sitting-20261217T092543Z/packages/trial.apk ;;
esac
"#,
    );
    script(
        "gc",
        r#"
shift 2
case "$1 $2" in
'bd list')
    # Two beads for the broken casting, so that its charge cannot be made.
    broken='{"id":"wf-broken","status":"open","labels":["wheel-entry","wheel-entry-broken"]}'
    printf '[%s,%s,' "$broken" "$broken"
    if test -f assigned; then
        printf '{"id":"wf-test","status":"open","assignee":"weforge-method.wheel-entry-trial","labels":["wheel-entry","wheel-entry-trial"]}'
    elif test -f created; then
        printf '{"id":"wf-test","status":"open","labels":["wheel-entry","wheel-entry-trial"]}'
    else
        printf '{}'
    fi
    printf ']\n'
    ;;
'bd create')
    test ! -f created
    touch created
    printf '%s\n' wf-test
    ;;
'bd comments')
    if test "$3" = add; then
        test ! -f charge
        printf '%s\n' "$5" > charge
    elif test -f charge; then
        printf '%s%s%s\n' '[{"text":"Charge for weforge-method.wheel-entry-trial\nWorks: alone\nCharge: below\nArchive: ' "$WEFORGE_WAKE_SEALING_INBOX/sealing-20261217T092543Z-9c060f201ab8.tar" '","created_at":"2026-12-17T09:30:00Z"}]'
    else
        printf '%s\n' '[]'
    fi
    ;;
'bd update')
    test -f charge && test ! -f assigned
    touch assigned
    ;;
'weforge-method hand')
    test -f assigned
    # The hand command refuses --kind without a policy, and the entry bead
    # carries no phase, so with one it needs the kind.
    case "$*" in
    *' --kind implement '*) test -f policy || { echo 'hand: --kind and --move need a policy' >&2; exit 2; } ;;
    *--kind*) exit 8 ;;
    *) test ! -f policy || { echo 'hand: pass --kind' >&2; exit 2; } ;;
    esac
    printf '%s\n' launch >> attempts
    if ! test -f first_attempt; then
        touch first_attempt
        exit 1
    fi
    touch started
    ;;
*) exit 7 ;;
esac
"#,
    );

    let mut env: Env = std::env::vars_os().collect();
    let mut command_path = vec![bin];
    command_path.extend(std::env::split_paths(env.get(OsStr::new("PATH")).unwrap()));
    env.insert("PATH".into(), std::env::join_paths(command_path).unwrap());
    env.insert(WORKINGS.into(), repo.as_os_str().into());
    env.insert(WHEEL.into(), repo.as_os_str().into());
    env.insert(INBOX.into(), inbox.as_os_str().into());
    let reach = Reach {
        city,
        env: &env,
        deadline: Instant::now() + CALL_BOUND,
    };
    // Whether a look succeeds, and whom it would tell what.
    let run = |sessions: &[Value]| {
        let mut found = Vec::new();
        let sessions = || Ok(sessions.to_vec());
        let start = Start {
            live: true,
            sessions: &sessions,
        };
        let done = look(&reach, &start, &mut found).is_ok();
        let told: Vec<(String, String)> = found
            .into_iter()
            .filter_map(|notice| notice.says.map(|says| (says.to, says.line)))
            .collect();
        (done, told)
    };
    let (done, told) = run(&[]);
    assert!(done);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].0, LIAISON);
    assert!(told[0].1.contains("no Field Notes text is on record"));
    assert!(!city.join("created").exists());

    // A close on disk does not count until the working's pushed ref advances.
    fs::create_dir(working.join("entry")).unwrap();
    let notes = "workings/5-trial/entry/field-notes.md";
    fs::write(repo.join(notes), "A public observation.\n").unwrap();
    let blob = Command::new("git")
        .current_dir(&repo)
        .args(["hash-object", notes])
        .output()
        .unwrap();
    assert!(blob.status.success());
    fs::write(working.join("field-notes.closed"), blob.stdout).unwrap();
    let (done, told) = run(&[]);
    assert!(done);
    assert_eq!(told.len(), 1);
    assert!(!city.join("created").exists());

    publish_record();
    let (done, told) = run(&[]);
    assert!(!done);
    let charge = fs::read_to_string(city.join("charge")).unwrap();
    assert!(charge.contains(archive.to_str().unwrap()));
    assert!(charge.contains("Casting: 5-trial"));
    assert!(!city.join("started").exists());
    assert_eq!(told[0].0, MAYOR);

    // A bad charge for an earlier archive cannot stop this hand's retry.
    let broken = repo.join("workings/6-broken");
    fs::create_dir(&broken).unwrap();
    fs::write(
        broken.join("working.toml"),
        "face = \"Broken\"\nwear_closed = 2026-12-17\n",
    )
    .unwrap();
    fs::write(broken.join("field-notes.closed"), "none\n").unwrap();
    publish_record();
    let bad_archive = inbox.join("sealing-20261217T102543Z-ffffffffffff.tar");
    fs::write(&bad_archive, "").unwrap();
    let (done, told) = run(&[]);
    assert!(!done);
    assert!(city.join("started").exists());
    assert_eq!(told[0].0, MAYOR);
    fs::remove_file(bad_archive).unwrap();

    let running = [
        serde_json::json!({"alias":"weforge-method.wheel-entry-trial","closed":false,"state":"active"}),
    ];
    let (done, told) = run(&running);
    assert!(done && told.is_empty());
    assert_eq!(
        fs::read_to_string(city.join("attempts")).unwrap(),
        "launch\nlaunch\n"
    );

    let newer = inbox.join("sealing-20261217T102543Z-aaaaaaaaaaaa.tar");
    fs::write(&newer, "").unwrap();
    let (done, told) = run(&running);
    assert!(done);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].0, MAYOR);
    assert!(told[0].1.contains("A different sealing"));
    assert!(archive.exists() && newer.exists());
    assert_eq!(fs::read_to_string(city.join("charge")).unwrap(), charge);
}

#[test]
fn a_titles_directory_drops_diacritics_and_writes_and() {
    assert_eq!(title_directory("Salt & Void"), "salt-and-void");
    assert_eq!(title_directory("Prāṇa"), "prana");
    // The same letters, written as a letter and its mark.
    assert_eq!(title_directory("Pra\u{304}n\u{323}a"), "prana");
    assert_eq!(title_directory("Śūnyatā's  Door!"), "sunyata-s-door");
    // A fraction is neither a letter nor a digit.
    assert_eq!(title_directory("Night ½ Light 9"), "night-light-9");
    assert_eq!(title_directory(" — Rest, and Rise… "), "rest-and-rise");
}

/// A city whose Wheel and circle checkouts are one repository, with an empty
/// sealing inbox and a `gc` that keeps one bead for each entry slug.
struct City {
    temp: tempfile::TempDir,
    env: Env,
    sessions: Vec<Value>,
}

const KEPT_BEADS: &str = r#"
shift 2
root=${0%/bin/gc}
case "$1 $2" in
'bd list')
    for bead in "$root"/*.bead; do
        test -e "$bead" || continue
        slug=${bead##*/}
        slug=${slug%.bead}
        status=open
        if test -f "$root/$slug.closed"; then status=closed; fi
        assignee=$(cat "$root/$slug.assignee" 2>/dev/null || :)
        jq -n --arg slug "$slug" --arg status "$status" --arg assignee "$assignee" \
            '{id: $slug, status: $status, assignee: $assignee, labels: ["wheel-entry", $slug]}'
    done | jq -s .
    ;;
'bd create')
    slug=${5#wheel-entry,}
    test ! -f "$root/$slug.bead"
    touch "$root/$slug.bead"
    printf '%s\n' "$slug"
    ;;
'bd comments')
    if test "$3" = add; then
        test ! -f "$root/$4.charge"
        printf '%s\n' "$5" > "$root/$4.charge"
    elif test -f "$root/$3.charge"; then
        jq -Rs '[{text: ., created_at: "2026-12-17T09:30:00Z"}]' "$root/$3.charge"
    else
        printf '%s\n' '[]'
    fi
    ;;
'bd update') printf '%s' "$5" > "$root/$3.assignee" ;;
'weforge-method hand') printf '%s\n' "$4" >> "$root/hands" ;;
*) exit 7 ;;
esac
"#;

impl City {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let city = temp.path();
        for directory in ["record/workings", "in", "bin"] {
            fs::create_dir_all(city.join(directory)).unwrap();
        }
        let script = |name: &str, body: &str| {
            crate::stand_in::stand_in(
                &city.join("bin").join(name),
                &format!("#!/bin/sh\nset -eu\n{body}"),
            );
        };
        script("gc", KEPT_BEADS);
        script(
            "tar",
            "printf '%s\\n' sitting-20261217T092543Z/packages/trial.apk\n",
        );
        let mut env: Env = std::env::vars_os().collect();
        let mut command_path = vec![city.join("bin")];
        command_path.extend(std::env::split_paths(env.get(OsStr::new("PATH")).unwrap()));
        env.insert("PATH".into(), std::env::join_paths(command_path).unwrap());
        env.insert(WORKINGS.into(), city.join("record").into_os_string());
        env.insert(WHEEL.into(), city.join("record").into_os_string());
        env.insert(INBOX.into(), city.join("in").into_os_string());
        let city = Self {
            temp,
            env,
            sessions: Vec::new(),
        };
        city.git(&["init", "-q"]);
        city.git(&["config", "user.name", "Fixture"]);
        city.git(&["config", "user.email", "fixture@example.invalid"]);
        city
    }

    fn path(&self, name: &str) -> PathBuf {
        self.temp.path().join(name)
    }

    fn git(&self, args: &[&str]) {
        let output = std::process::Command::new("git")
            .current_dir(self.path("record"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// Commit the checkout and move the refs the sweep reads to it.
    fn push(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-qm", "Update the synthetic record"]);
        self.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        self.git(&["update-ref", "refs/remotes/rad/main", "HEAD"]);
    }

    fn write(&self, file: &str, content: &str) {
        let file = self.path("record").join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }

    fn working(&self, casting: &str, metadata: &str) {
        self.write(&format!("workings/{casting}/working.toml"), metadata);
    }

    fn close_notes(&self, casting: &str) {
        self.write(&format!("workings/{casting}/field-notes.closed"), "none\n");
    }

    /// One look: its result, and whom it would tell what.
    fn run(&mut self) -> (Result<(), String>, Vec<Said>) {
        let reach = Reach {
            city: self.temp.path(),
            env: &self.env,
            deadline: Instant::now() + CALL_BOUND,
        };
        let sessions = || Ok(self.sessions.clone());
        let start = Start {
            live: true,
            sessions: &sessions,
        };
        let mut found = Vec::new();
        let result = look(&reach, &start, &mut found);
        let told = found.into_iter().filter_map(|notice| {
            let says = notice.says?;
            Some((notice.key, says.to, says.line))
        });
        (result, told.collect())
    }

    /// A run that does its work and has nothing to tell.
    fn quiet_run(&mut self) {
        let (result, told) = self.run();
        result.unwrap();
        assert!(told.is_empty(), "told: {told:?}");
    }

    /// The slugs of the hands started so far, in order.
    fn hands(&self) -> Vec<String> {
        fs::read_to_string(self.path("hands"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn running(&mut self, slugs: &[&str]) {
        self.sessions = slugs
            .iter()
            .map(|slug| {
                serde_json::json!({"alias": format!("weforge-method.{slug}"), "closed": false, "state": "active"})
            })
            .collect();
    }
}

/// An answering working whose wear is closed, as the circle writes one.
const ANSWER: &str = "number = 5\nanswers = \"Trial\"\nstage = \"wearing\"\n\
    wear_closed = 2026-12-25\n\n[song]\ntitle = \"Prāṇa & the Tide\"\n";

const WORN: &str = "number = 5\nanswers = \"Trial\"\nstage = \"wearing\"\n\n\
    [song]\ntitle = \"Prāṇa & the Tide\"\n";

#[test]
fn an_answering_working_starts_one_hand_on_its_two_closes_with_no_archive() {
    let mut city = City::new();
    city.working("5-trial-2", ANSWER);
    // A face with both closes waits for its sealing.
    city.working("5-trial", "face = \"Trial\"\nwear_closed = 2026-12-17\n");
    city.close_notes("5-trial");
    // A published answer is done with.
    city.working("5-trial-3", &ANSWER.replace("wearing", "published"));
    city.close_notes("5-trial-3");
    city.push();

    // Before the Field Notes close nothing is due, so nothing is told.
    city.quiet_run();
    city.close_notes("5-trial-2");
    // A close on disk does not count until the pushed ref advances.
    city.quiet_run();
    assert!(city.hands().is_empty());

    city.push();
    city.quiet_run();
    assert_eq!(city.hands(), ["wheel-entry-trial-2"]);
    let charge = fs::read_to_string(city.path("wheel-entry-trial-2.charge")).unwrap();
    assert!(charge.starts_with(
        "Charge for weforge-method.wheel-entry-trial-2\nWorks: alone\nCharge: below\n"
    ));
    assert!(charge.contains("Casting: 5-trial-2"));
    assert!(charge.contains("answers"));
    assert!(charge.contains("has no sealing"));
    assert!(!charge.contains("Archive:"));

    city.running(&["wheel-entry-trial-2"]);
    city.quiet_run();
    assert_eq!(city.hands().len(), 1);

    // A hand that is gone is started again on the same bead and charge, as
    // where the Mayor made them before the sweep did.
    city.running(&[]);
    city.quiet_run();
    assert_eq!(city.hands().len(), 2);

    // A closed bead ends the matter, and there is no archive to tell of.
    fs::write(city.path("wheel-entry-trial-2.closed"), "").unwrap();
    city.quiet_run();
    assert_eq!(city.hands().len(), 2);
}

#[test]
fn a_sealing_and_an_answer_each_start_their_own_hand() {
    let mut city = City::new();
    city.working("5-trial-2", ANSWER);
    city.close_notes("5-trial-2");
    city.working("5-trial", "face = \"Trial\"\nwear_closed = 2026-12-17\n");
    city.close_notes("5-trial");
    city.push();
    fs::write(
        city.path("in/sealing-20261217T092543Z-9c060f201ab8.tar"),
        "",
    )
    .unwrap();

    city.quiet_run();

    let mut hands = city.hands();
    hands.sort();
    assert_eq!(hands, ["wheel-entry-trial", "wheel-entry-trial-2"]);
    let sealed = fs::read_to_string(city.path("wheel-entry-trial.charge")).unwrap();
    assert!(sealed.contains("Archive: "));
}

#[test]
fn a_sealing_waits_only_on_the_field_notes_and_says_its_day() {
    let mut city = City::new();
    city.working("5-trial", "face = \"Trial\"\n");
    city.push();
    // The day is the archive's, not the sitting's.
    fs::write(
        city.path("in/sealing-20261218T010203Z-9c060f201ab8.tar"),
        "",
    )
    .unwrap();
    let told = |city: &mut City| {
        let (result, told) = city.run();
        result.unwrap();
        let [(key, to, line)] = &told[..] else {
            panic!("told: {told:?}");
        };
        assert_eq!(to, LIAISON);
        assert!(line.contains("workings/5-trial"), "{line}");
        assert!(line.contains("sealed on 2026-12-18"), "{line}");
        (key.clone(), line.clone())
    };

    // The run's ledger tells a key once, so each case has its own.
    let (key, unwritten) = told(&mut city);
    assert_eq!(key, "wheel:absent:trial");
    assert!(unwritten.contains("no Field Notes text is on record"));
    city.write("workings/5-trial/entry/field-notes.md", "An observation.\n");
    city.push();
    let draft = told(&mut city);
    assert_eq!(draft.0, "wheel:draft:trial");
    assert!(
        draft.1.contains("waits for the operator’s yes"),
        "{}",
        draft.1
    );

    // `none` beside a draft closes nothing.
    city.close_notes("5-trial");
    city.push();
    assert_eq!(told(&mut city), draft);
    assert!(city.hands().is_empty());

    fs::remove_file(city.path("record/workings/5-trial/entry/field-notes.md")).unwrap();
    city.push();
    city.quiet_run();
    assert_eq!(city.hands(), ["wheel-entry-trial"]);
    let charge = fs::read_to_string(city.path("wheel-entry-trial.charge")).unwrap();
    assert!(
        charge.contains("Verify the fresh intake by the routine."),
        "{charge}"
    );
}

#[test]
fn closed_notes_with_an_open_wear_tell_the_liaison_while_they_stand() {
    let mut city = City::new();
    city.working("5-trial-2", WORN);
    city.push();
    city.quiet_run();

    city.close_notes("5-trial-2");
    city.push();
    let (result, told) = city.run();
    result.unwrap();
    // One key for as long as it holds, so the run's ledger tells it once and
    // then with what else still stands.
    let [(key, to, line)] = &told[..] else {
        panic!("told: {told:?}");
    };
    assert_eq!(key, "wheel:close:trial-2");
    assert_eq!(to, LIAISON);
    assert!(line.contains("workings/5-trial-2"));
    assert!(line.contains("wear close is due"));
    assert!(city.hands().is_empty());

    // A close that no longer holds is not told.
    city.write("workings/5-trial-2/field-notes.closed", "stale\n");
    city.push();
    city.quiet_run();
}

#[test]
fn an_answer_whose_entry_the_wheel_holds_is_told_and_not_carried() {
    let mut city = City::new();
    city.working("5-trial-2", ANSWER);
    city.close_notes("5-trial-2");
    city.write("entries/5-prana-and-the-tide/entry.toml", "number = 5\n");
    city.push();

    let (result, told) = city.run();

    result.unwrap();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].1, MAYOR);
    assert!(told[0].2.contains("already has an entry"));
    assert!(told[0].2.contains("workings/5-trial-2"));
    assert!(city.hands().is_empty());
    assert!(!city.path("wheel-entry-trial-2.bead").exists());
}

#[test]
fn an_answer_the_sweep_cannot_carry_stops_no_other() {
    let mut city = City::new();
    // No song title, so no entry directory to test.
    city.working("0-bare", "answers = \"Trial\"\nwear_closed = 2026-12-25\n");
    // Two beads are labelled for it, one in each form.
    city.working("0-twice", ANSWER);
    for bead in ["wheel-entry-0-twice.bead", "wheel-entry-twice.bead"] {
        fs::write(city.path(bead), "").unwrap();
    }
    city.working("1-whole", ANSWER);
    for casting in ["0-bare", "0-twice", "1-whole"] {
        city.close_notes(casting);
    }
    city.push();

    let (result, told) = city.run();

    assert!(result.is_err());
    assert_eq!(city.hands(), ["wheel-entry-whole"]);
    assert_eq!(told.len(), 2);
    for ((_, to, line), casting) in told.iter().zip(["0-bare", "0-twice"]) {
        assert_eq!(to, MAYOR);
        assert!(line.contains(&format!("workings/{casting}")));
    }
}

#[test]
fn the_wheel_is_read_before_and_after_its_folders_lose_their_numbers() {
    let mut city = City::new();
    // A charge made before the move, labelled with its numbered folder.
    city.working("3-trial-2", ANSWER);
    city.close_notes("3-trial-2");
    fs::write(city.path("wheel-entry-3-trial-2.bead"), "").unwrap();
    // A working whose entry the Wheel holds, with no bead.
    city.working("4-kept", &ANSWER.replace("Prāṇa & the Tide", "Kept"));
    city.close_notes("4-kept");
    city.write("entries/4-kept/entry.toml", "number = 4\n");
    city.push();
    let (result, before) = city.run();
    result.unwrap();
    assert_eq!(city.hands(), ["wheel-entry-3-trial-2"]);
    assert_eq!(before.len(), 1);
    assert!(before[0].2.contains("already has an entry"));

    let record = city.path("record");
    city.running(&["wheel-entry-3-trial-2"]);
    // The two repositories move one after the other, and a run may fall between.
    let moves: [&[(&str, &str)]; 2] = [
        &[("entries/4-kept", "entries/kept")],
        &[
            ("workings/3-trial-2", "workings/trial-2"),
            ("workings/4-kept", "workings/kept"),
        ],
    ];
    for folders in moves {
        for (old, new) in folders {
            fs::rename(record.join(old), record.join(new)).unwrap();
        }
        city.push();
        let (result, after) = city.run();
        result.unwrap();
        // The same things by the same keys, and nothing started twice.
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].0, before[0].0);
        assert_eq!(city.hands().len(), 1);
    }
    assert!(!city.path("wheel-entry-trial-2.bead").exists());
}

#[test]
fn an_unreadable_inbox_holds_no_answer_back() {
    let mut city = City::new();
    city.working("5-trial-2", ANSWER);
    city.close_notes("5-trial-2");
    city.push();
    fs::remove_dir(city.path("in")).unwrap();

    let (result, _) = city.run();

    assert!(result.unwrap_err().contains("sealing inbox"));
    assert_eq!(city.hands(), ["wheel-entry-trial-2"]);
}

/// The sealing's kit names a face's package in ASCII alone, while the Wheel
/// names its entry's directory by dropping diacritics: an entry is known by
/// either, so that no second hand starts for a face already published.
#[test]
fn a_published_face_with_a_diacritic_starts_no_hand() {
    let mut city = City::new();
    crate::stand_in::stand_in(
        &city.path("bin/tar"),
        "#!/bin/sh\nprintf '%s\\n' sitting-20261217T092543Z/packages/pr-a.apk\n",
    );
    city.working("5-prana", "face = \"Prāṇa\"\nwear_closed = 2026-12-17\n");
    city.close_notes("5-prana");
    city.write("entries/prana/entry.toml", "number = 5\n");
    city.push();
    fs::write(
        city.path("in/sealing-20261217T092543Z-9c060f201ab8.tar"),
        "",
    )
    .unwrap();

    let (result, told) = city.run();

    result.unwrap();
    assert!(city.hands().is_empty());
    assert!(told[0].2.contains("already has an entry"), "{told:?}");
}

#[test]
fn a_sealing_is_not_called_unmatched_while_a_record_is_unread() {
    let mut city = City::new();
    city.working("5-trial", "face = \"Trial\"\nheld back by these words\n");
    city.push();
    fs::write(
        city.path("in/sealing-20261217T092543Z-9c060f201ab8.tar"),
        "",
    )
    .unwrap();

    let (result, told) = city.run();

    result.unwrap_err();
    let keys: Vec<&str> = told.iter().map(|(key, _, _)| key.as_str()).collect();
    assert_eq!(keys, ["wheel:record:trial"]);
}

#[test]
fn a_record_that_cannot_be_read_is_told_and_holds_no_other_back() {
    let mut city = City::new();
    city.working(
        "5-broken",
        "answers = \"Trial\"\nheld back by these words\n",
    );
    city.working("5-numbered", "answers = 5\n");
    city.working("5-trial-2", ANSWER);
    city.close_notes("5-trial-2");
    city.push();

    let (result, told) = city.run();

    let reason = result.unwrap_err();
    assert_eq!(reason, "cannot read workings/5-broken/working.toml");
    assert_eq!(city.hands(), ["wheel-entry-trial-2"]);
    for (casting, (_, to, line)) in ["broken", "numbered"].into_iter().zip(&told) {
        assert_eq!(to, MAYOR);
        assert!(line.contains(&format!("workings/5-{casting}/working.toml")));
        assert!(!line.contains("held back"), "{line}");
    }
    assert_eq!(told.len(), 2, "{told:?}");
}
