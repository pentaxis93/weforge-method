use super::*;

const BLOB: &str = "db8334e41b0f12973d797a714a0d871aa6261e20";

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

/// The tables are cut to what `takes_kind` reads: one of the new shape, and
/// one of today's, which Babbie's city held when the wake first named a kind.
const POLICY_TABLE: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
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

const TODAY_TABLE: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"

[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet" }
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus" }

[groups.implement]
roles = ["superpowers.implementer"]
min = "middleweight"
max = "heavyweight"
formula = "superpowers-build-from-convoy"
default = "claude-sonnet-5-5"
standing = ["claude-sonnet-5-5"]
effort = { claude = "high" }
"#;

#[test]
fn sweep_names_the_kind_only_in_a_city_with_a_policy() {
    reminds_then_resumes(Some(POLICY_TABLE), true);
}

#[test]
fn sweep_names_no_kind_in_a_city_of_todays_shape() {
    reminds_then_resumes(Some(TODAY_TABLE), false);
}

/// Run the sweep from a reminder to a started hand in a city whose
/// `capacity.toml` is `table`, or which has none; `policy` is whether that
/// gives the hand command a policy, and so whether it needs `--kind`.
fn reminds_then_resumes(table: Option<&str>, policy: bool) {
    use std::os::unix::fs::PermissionsExt;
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
    fs::write(
        working.join("working.toml"),
        "face = \"Trial\"\nwear_closed = 2026-12-17\n",
    )
    .unwrap();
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
        let path = bin.join(name);
        fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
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
    case "$*" in *wheel-entry-6-broken*) printf '%s\n' '[{},{}]'; exit ;; esac
    if test -f created; then
        if test -f assigned; then
            printf '%s\n' '[{"id":"wf-test","status":"open","assignee":"weforge-method.wheel-entry-5-trial"}]'
        else
            printf '%s\n' '[{"id":"wf-test","status":"open"}]'
        fi
    else
        printf '%s\n' '[]'
    fi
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
        printf '%s%s%s\n' '[{"text":"Charge for weforge-method.wheel-entry-5-trial\nWorks: alone\nCharge: below\nArchive: ' "$WEFORGE_WAKE_SEALING_INBOX/sealing-20261217T092543Z-9c060f201ab8.tar" '","created_at":"2026-12-17T09:30:00Z"}]'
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
    let wake = Wake {
        city,
        env: &env,
        deadline: Instant::now() + CALL_BOUND,
    };
    let mut sweep = Sweep {
        now: Utc::parse("2026-12-17T09:30:00Z").unwrap(),
        quiet: 900,
        rigs: Ok(Value::Null),
        sessions: Ok(Vec::new()),
        beads: Err("unused".into()),
        mail: Err("unused".into()),
        open: Ok(HashSet::new()),
        liaison_open: Ok(HashSet::new()),
        unread: HashMap::new(),
        case: Cell::new("wheel-entries"),
        due: RefCell::new(Vec::new()),
        findings: RefCell::new(None),
    };
    let mut state = State::default();
    let state_path = city.join("sweep.json");
    super::sweep(&wake, &sweep, &mut state, &state_path).unwrap();
    let mail = sweep.due.take();
    assert_eq!(mail.len(), 1);
    assert_eq!(mail[0].to, LIAISON);
    assert!(mail[0].body.contains("Field Notes close is due"));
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
    super::sweep(&wake, &sweep, &mut state, &state_path).unwrap();
    assert_eq!(sweep.due.take().len(), 1);
    assert!(!city.join("created").exists());

    publish_record();
    assert!(super::sweep(&wake, &sweep, &mut state, &state_path).is_err());
    let charge = fs::read_to_string(city.join("charge")).unwrap();
    assert!(charge.contains(archive.to_str().unwrap()));
    assert!(charge.contains("Casting: 5-trial"));
    assert!(!city.join("started").exists());
    assert_eq!(sweep.due.take()[0].to, MAYOR);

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
    assert!(super::sweep(&wake, &sweep, &mut state, &state_path).is_err());
    assert!(city.join("started").exists());
    assert_eq!(sweep.due.take()[0].to, MAYOR);
    fs::remove_file(bad_archive).unwrap();

    sweep.sessions = Ok(vec![
        serde_json::json!({"alias":"weforge-method.wheel-entry-5-trial","closed":false,"state":"active"}),
    ]);
    super::sweep(&wake, &sweep, &mut state, &state_path).unwrap();
    assert!(sweep.due.take().is_empty());
    assert_eq!(
        fs::read_to_string(city.join("attempts")).unwrap(),
        "launch\nlaunch\n"
    );

    let newer = inbox.join("sealing-20261217T102543Z-aaaaaaaaaaaa.tar");
    fs::write(&newer, "").unwrap();
    super::sweep(&wake, &sweep, &mut state, &state_path).unwrap();
    let mail = sweep.due.take();
    assert_eq!(mail.len(), 1);
    assert_eq!(mail[0].to, MAYOR);
    assert!(mail[0].body.contains("A different sealing"));
    assert!(archive.exists() && newer.exists());
    assert_eq!(fs::read_to_string(city.join("charge")).unwrap(), charge);
}
