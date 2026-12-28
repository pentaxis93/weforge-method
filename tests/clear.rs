//! `weforge-clear` over real Git repositories, with a false `gc`, forge and
//! `systemd-run`: a small city whose beads and sessions are one JSON file.

mod support;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use support::{Harness, stand_in};

const GC: &str = r#"
D=${0%/bin/*}; S=$D/state.json
edit() { jq "$@" "$S" >"$S.new" && mv "$S.new" "$S"; }
bead() { edit --arg id "$id" "$@"; }
B='(.beads[]|select(.id==$id))'
shift 2
rig=
case $1 in bd|convoy)
  verb=$1; shift
  if [ "$1" = --rig ]; then rig=$2; shift 2; fi
  set -- "$verb" "$@";;
esac
case "$1 $2" in
"rig list") jq -c '{rigs}' "$S";;
"session list") jq -c '{sessions}' "$S";;
"session close")
  edit --arg id "$3" '(.sessions[]|select(.id==$id)).closed=true'
  if [ -f "$D/on-close" ]; then . "$D/on-close"; fi;;
"trace show") cat "$D/trace.json";;
"mail send") echo "$*" >>"$D/mail";;
"convoy close") id=$3; bead "$B.status=\"closed\"";;
"bd show") jq -c --arg id "$3" '[.beads[]|select(.id==$id)]' "$S";;
"bd list")
  shift 2; q='.beads[] | select(.rig==$rig)'; status=; all=
  while [ $# -gt 0 ]; do case $1 in
    --assignee) q="$q | select(.assignee==\"$2\")"; shift;;
    --label) q="$q | select(.labels|index(\"$2\"))"; shift;;
    --parent) q="$q | select(.parent==\"$2\")"; shift;;
    --metadata-field) q="$q | select(.metadata[\"${2%%=*}\"]==\"${2#*=}\")"; shift;;
    --status) status=$2; shift;;
    --all) all=1;;
  esac; shift; done
  if [ -n "$status" ]; then q="$q | .status as \$s | select(\"$status\"|split(\",\")|index(\$s))"
  elif [ -z "$all" ]; then q="$q | select(.status!=\"closed\")"; fi
  jq -c --arg rig "$rig" "[$q]" "$S";;
"bd comments") id=$4; bead --arg c "$5" "$B.comments += [\$c]";;
"bd close") id=$3
  have=$(jq -r --arg id "$id" "$B.assignee" "$S")
  case " $* " in *" --actor $have "*) ;; *) [ -z "$have" ] || exit 1;; esac
  [ -z "$(jq -r --arg id "$id" '.beads[]|select(.parent==$id and .status!="closed").id' "$S")" ] || exit 1
  bead --arg r "$5" "$B |= (.status=\"closed\" | .reason=\$r)";;
"bd update")
  id=$3; shift 3
  have=$(jq -r --arg id "$id" "$B.assignee" "$S"); last=
  for word; do
    if [ "$last" = --if-assignee ] && [ "$word" != "$have" ]; then exit 1; fi
    last=$word
  done
  while [ $# -gt 0 ]; do case $1 in
    --set-metadata) bead --arg k "${2%%=*}" --arg v "${2#*=}" "$B.metadata[\$k]=\$v";;
    --unset-metadata) bead --arg k "$2" "del($B.metadata[\$k])";;
    --status) bead --arg v "$2" "$B.status=\$v";;
    --assignee) bead --arg v "$2" "$B.assignee=\$v";;
  esac; shift 2; done;;
*) echo "no such gc: $*" >&2; exit 9;;
esac
"#;

const FORGE: &str = r#"
D=${0%/bin/*}; repo=$2; shift 2
bare=$(git -C "$repo" remote get-url origin)
case $1 in
default-branch) printf '{"branch":"main","head":"%s"}' "$(git -C "$bare" rev-parse main)";;
branches) git -C "$bare" for-each-ref --format='{"name":"%(refname:lstrip=2)","head":"%(objectname)"}' refs/heads | jq -sc '{branches:.}';;
delete-ref) git -C "$bare" update-ref -d "$2" "$4" && echo '{}';;
push-ref) git -C "$repo" push -q origin "$2:$2" && echo '{}';;
state) cat "$D/proposal-$2.json";;
delete) rm "$D/proposal-$2.json"; [ ! -f "$D/half" ] && echo '{}';;
esac
"#;

// The unit, run in front: nothing of the caller's environment but what is set.
const SYSTEMD: &str = r#"
D=${0%/bin/*}; set_env=; post=
while [ "$1" != -- ]; do case $1 in
  --setenv=*) set_env="$set_env ${1#--setenv=}";;
  --property=ExecStopPost=*) post=${1#--property=ExecStopPost=};;
esac; shift; done; shift
result=success
env -i $set_env WEFORGE_CLEAR_POLL=0 WEFORGE_CLOSE_PROC="$D/proc" \
  GIT_CONFIG_GLOBAL=/dev/null "$@" >>"$D/unit" 2>&1 || result=exit-code
env -i $set_env SERVICE_RESULT=$result $post >>"$D/unit" 2>&1
"#;

const ALIAS: &str = "r/weforge-method.s";

struct City {
    h: Harness,
    env: HashMap<String, String>,
    rig: PathBuf,
}

/// One pass of the controller, begun after anything a test does.
fn passes() -> Value {
    json!({"records": [
        {"record_type": "cycle_start", "tick_id": "t", "ts": "2999-01-01T00:00:00Z"},
        {"record_type": "cycle_result", "tick_id": "t", "completion_status": "completed",
         "fields": {"phase": "tick"}},
    ]})
}

fn bead(id: &str, rig: &str, status: &str, assignee: &str, more: Value) -> Value {
    let mut bead = json!({"id": id, "rig": rig, "status": status, "assignee": assignee,
        "issue_type": "task", "labels": [], "metadata": {}});
    for (key, value) in more.as_object().into_iter().flatten() {
        bead[key] = value.clone();
    }
    bead
}

impl City {
    /// A city with one rig, its forge and a scratch directory.
    fn new() -> City {
        let h = Harness::new();
        for (name, script) in [
            ("gc", GC),
            ("weforge-forge", FORGE),
            ("systemd-run", SYSTEMD),
        ] {
            stand_in(&h.bin.join(name), script);
        }
        let root = fs::canonicalize(h.root.path()).unwrap();
        let (city, rig) = (root.join("city"), root.join("rig"));
        for dir in ["city", "rig", "scratch", "proc"] {
            fs::create_dir(root.join(dir)).unwrap();
        }
        let settings = root.join("workspace.toml");
        let scratch = root.join("scratch");
        let text = format!("format_version = 1\nscratch = {scratch:?}\n");
        fs::write(&settings, text).unwrap();
        let mut env = h.env();
        let path = |p: &Path| p.display().to_string();
        env.extend(
            [
                ("GC_CITY", path(&city)),
                ("WEFORGE_WORKSPACE_SETTINGS", path(&settings)),
                ("WEFORGE_CLOSE_PROC", path(&root.join("proc"))),
                ("WEFORGE_CLEAR_POLL", "0".into()),
                ("GIT_CONFIG_GLOBAL", "/dev/null".into()),
                ("GIT_AUTHOR_NAME", "a".into()),
                ("GIT_AUTHOR_EMAIL", "a@example.invalid".into()),
                ("GIT_COMMITTER_NAME", "a".into()),
                ("GIT_COMMITTER_EMAIL", "a@example.invalid".into()),
            ]
            .map(|(key, value)| (key.to_string(), value)),
        );
        let it = City { h, env, rig };
        it.git(&root, &["init", "-q", "--bare", "-b", "main", "forge.git"]);
        it.git(&it.rig, &["init", "-q", "-b", "main"]);
        let forge = it.at("forge.git").display().to_string();
        it.git(&it.rig, &["remote", "add", "origin", &forge]);
        it.commit(&it.rig, "file", "a\nb\nc\nd\ne\nf\ng\n");
        it.git(&it.rig, &["push", "-q", "origin", "main"]);
        it.put("trace.json", &passes().to_string());
        let rigs = json!([
            {"hq": true, "name": "city", "prefix": "wf", "path": city},
            {"name": "r", "prefix": "wm", "path": it.rig},
        ]);
        let state = json!({"rigs": rigs, "beads": [], "sessions": []});
        it.put("state.json", &state.to_string());
        it
    }

    fn at(&self, path: &str) -> PathBuf {
        fs::canonicalize(self.h.root.path()).unwrap().join(path)
    }

    fn put(&self, path: &str, text: &str) {
        let path = self.at(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.at(path)).unwrap_or_default()
    }

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let run = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env_clear()
            .envs(&self.env)
            .output()
            .expect("git");
        assert!(
            run.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        String::from_utf8_lossy(&run.stdout).trim().to_string()
    }

    fn commit(&self, dir: &Path, file: &str, text: &str) -> String {
        fs::write(dir.join(file), text).unwrap();
        self.git(dir, &["add", file]);
        self.git(dir, &["commit", "-qm", file]);
        self.git(dir, &["rev-parse", "HEAD"])
    }

    /// Whether the rig has the branch here and on its forge.
    fn branch(&self, name: &str) -> (bool, bool) {
        let has = |dir: &Path| !self.git(dir, &["branch", "--list", name]).is_empty();
        (has(&self.rig), has(&self.at("forge.git")))
    }

    fn edit(&self, change: impl FnOnce(&mut Value)) {
        let mut state: Value = serde_json::from_str(&self.read("state.json")).unwrap();
        change(&mut state);
        self.put("state.json", &state.to_string());
    }

    fn add(&self, list: &str, item: Value) {
        self.edit(|state| state[list].as_array_mut().unwrap().push(item));
    }

    fn found(&self, list: &str, id: &str) -> Value {
        let state: Value = serde_json::from_str(&self.read("state.json")).unwrap();
        let items = state[list].as_array().unwrap().iter();
        items
            .into_iter()
            .find(|item| item["id"] == id)
            .unwrap()
            .clone()
    }

    fn session(&self, id: &str, alias: &str, dir: &Path) {
        let session = json!({"id": id, "alias": alias, "work_dir": dir, "closed": false,
            "created_at": "2026-02-01T00:00:00Z"});
        self.add("sessions", session);
    }

    /// A worktree of the rig at `worktrees/<name>`, on a new branch.
    fn folder(&self, name: &str, branch: &str, from: &str, owner: &str) -> PathBuf {
        let path = self.rig.join("worktrees").join(name);
        let at = path.display().to_string();
        let reason = format!("piece {owner}");
        let mut args = vec!["worktree", "add", "-q"];
        if !owner.is_empty() {
            args.extend(["--lock", "--reason", &reason]);
        }
        args.extend(["-b", branch, &at, from]);
        self.git(&self.rig, &args);
        path
    }

    /// The hand `r/weforge-method.s`: its folder, bead `wm-1` and session `s1`.
    fn hand(&self) -> PathBuf {
        let folder = self.folder("weforge-method.s", "s", "main", ALIAS);
        self.add("beads", bead("wm-1", "r", "in_progress", ALIAS, json!({})));
        self.session("s1", ALIAS, &folder);
        folder
    }

    /// Move the rig's main to `commit`, here and on the forge.
    fn land(&self, commit: &str) {
        self.git(&self.rig, &["merge", "-q", "--ff-only", commit]);
        self.git(&self.rig, &["push", "-q", "origin", "main"]);
    }

    fn run(&self, caller: &[(&str, &str)], args: &[&str]) -> (i32, String) {
        let run = Command::new(env!("CARGO_BIN_EXE_weforge-clear"))
            .args(args)
            .current_dir(self.at("city"))
            .env_clear()
            .envs(&self.env)
            .envs(caller.iter().copied())
            .output()
            .expect("weforge-clear");
        let mut said = String::from_utf8_lossy(&run.stdout).into_owned();
        said += &String::from_utf8_lossy(&run.stderr);
        (run.status.code().unwrap_or(-1), said)
    }

    /// The hand's own word, which ends in the unit; what the unit said.
    fn own(&self, args: &[&str]) -> String {
        let me = [("GC_ALIAS", ALIAS), ("GC_SESSION_ID", "s1")];
        let (code, said) = self.run(&me, args);
        assert_eq!(code, 0, "{said}");
        self.read("unit")
    }

    /// Someone else's word on the hand.
    fn other(&self, args: &[&str]) -> (i32, String) {
        let mut words = vec!["wm-1", "--session", "s1"];
        words.extend(args);
        self.run(&[], &words)
    }

    /// The forge's open proposal `id` of `branch` at `head`.
    fn proposal(&self, id: u8, head: &str, branch: &str) {
        let state = json!({"status": "open", "head": head, "branch": branch});
        self.put(&format!("proposal-{id}.json"), &state.to_string());
    }

    /// The hand's bead, closed at `at`.
    fn closed(&self, at: &str) {
        self.edit(|state| {
            state["beads"][0]["status"] = json!("closed");
            state["beads"][0]["closed_at"] = json!(at);
        });
    }

    /// A hand whose tracked settings file Gas City has written its hooks into.
    fn hooked(&self) -> PathBuf {
        fs::create_dir(self.rig.join(".claude")).unwrap();
        let head = self.commit(&self.rig, ".claude/settings.json", "{}\n");
        self.land(&head);
        let folder = self.hand();
        fs::write(folder.join(".claude/settings.json"), "{\"hooks\":1}\n").unwrap();
        folder
    }

    fn comment(&self, id: &str) -> String {
        self.found("beads", id)["comments"].to_string()
    }
}

#[test]
fn a_hand_that_ends_itself_leaves_nothing_of_its_work() {
    let city = City::new();
    let folder = city.hand();
    let head = city.commit(&folder, "new", "x\n");
    city.git(&folder, &["push", "-q", "origin", "s"]);
    city.git(
        &city.at("."),
        &["clone", "-q", "forge.git", "scratch/s/clone"],
    );
    city.land(&head);

    let me = [("GC_ALIAS", ALIAS), ("GC_SESSION_ID", "s1")];
    let (code, said) = city.run(&me, &["--done", "it works"]);

    assert_eq!(code, 0, "{said}");
    // The line the hand reads names the log the unit writes.
    let log = "city/.gc/runtime/packs/weforge-method/clear-wm-1.log";
    assert!(said.contains(&city.at(log).display().to_string()), "{said}");
    assert!(city.read(log).contains("removed:"), "{said}");
    let said = city.read("unit");
    assert!(!folder.exists(), "{said}");
    assert_eq!(city.branch("s"), (false, false), "{said}");
    assert!(!city.at("scratch/s").exists(), "{said}");
    assert_eq!(city.found("sessions", "s1")["closed"], true);
    let bead = city.found("beads", "wm-1");
    assert_eq!(bead["status"], "closed", "{said}");
    assert_eq!(bead["reason"], "it works");
    assert_eq!(city.read("mail"), "", "nothing was left to tell");
}

#[test]
fn what_has_not_landed_is_pushed_kept_and_named_with_its_reason() {
    let city = City::new();
    let folder = city.hand();
    let head = city.commit(&folder, "new", "x\n");

    let (code, said) = city.other(&["--done", "half"]);

    assert_eq!(code, 1, "{said}");
    assert!(!folder.exists());
    assert_eq!(city.branch("s"), (true, true), "{said}");
    let bead = city.found("beads", "wm-1");
    assert_eq!(
        (&bead["status"], &bead["assignee"]),
        (&json!("open"), &json!("mayor"))
    );
    let comment = city.comment("wm-1");
    for line in [
        "Cleared as done by a person: half".into(),
        format!("left: branch s of {}: kept at {head}", city.rig.display()),
    ] {
        assert!(comment.contains(&line), "{line}: {comment}");
    }
}

#[test]
fn work_set_down_keeps_what_has_not_landed_and_sends_no_letter() {
    let city = City::new();
    let folder = city.hand();
    city.commit(&folder, "new", "x\n");

    // The alias given in so many words.
    let me = [("GC_ALIAS", ALIAS), ("GC_SESSION_ID", "s1")];
    let (code, said) = city.run(&me, &[ALIAS, "--set-down", "later"]);

    assert_eq!(code, 0, "{said}");
    let log = "city/.gc/runtime/packs/weforge-method/clear-r-weforge-method.s.log";
    assert!(said.contains(&city.at(log).display().to_string()), "{said}");
    assert!(city.read(log).contains("removed:"), "{said}");
    let said = city.read("unit");

    assert!(!folder.exists(), "{said}");
    assert_eq!(city.branch("s"), (true, true), "{said}");
    assert_eq!(city.read("mail"), "", "the word keeps the branch");
    assert_eq!(city.found("beads", "wm-1")["status"], "open");
    let comment = city.comment("wm-1");
    assert!(comment.contains(&format!("Cleared as set down by {ALIAS}: later")));
    assert!(comment.contains("kept: branch s: kept at"), "{comment}");
}

#[test]
fn a_closed_bead_with_something_left_is_open_with_the_mayor_again() {
    let city = City::new();
    let folder = city.hand();
    city.commit(&folder, "new", "x\n");
    city.closed("2026-03-01T00:00:00Z");

    let (code, said) = city.other(&[]);

    assert_eq!(code, 1, "{said}");
    let bead = city.found("beads", "wm-1");
    assert_eq!(
        (&bead["status"], &bead["assignee"]),
        (&json!("open"), &json!("mayor"))
    );
}

#[test]
fn a_hand_takes_no_other_repositorys_branch_and_gives_up_no_other_piece() {
    let city = City::new();
    city.git(&city.at("."), &["clone", "-q", "forge.git", "other"]);
    let other = city.at("other");
    city.git(&other, &["branch", "s"]);
    city.edit(|state| {
        let rig = json!({"name": "q", "prefix": "qq", "path": other});
        state["rigs"].as_array_mut().unwrap().push(rig);
    });
    // The hand's commit, merged as a proposal here, and in a second folder there.
    let head = city.commit(&city.hand(), "new", "x\n");
    city.git(&city.rig, &["push", "-q", "origin", "s"]);
    city.git(&other, &["fetch", "-q", "origin", "s"]);
    let second = other.join("worktrees/review").display().to_string();
    let reason = format!("piece {ALIAS}");
    let add = ["worktree", "add", "-q", "--lock", "--reason", &reason];
    city.git(&other, &[&add[..], &["-b", "t", &second, &head]].concat());
    let merged = json!({"status": "merged", "head": head, "merged_commit": head, "branch": "s"});
    city.put("proposal-7.json", &merged.to_string());

    let another = [("GC_ALIAS", "r/weforge-method.t")];
    let words = ["wm-1", "--session", "s1", "--given-up", "no"];
    let (code, said) = city.run(&another, &words);

    assert_eq!(code, 2, "{said}");
    assert!(said.contains("by the Mayor or a person alone"), "{said}");

    let (code, said) = city.other(&["--done", "x", "--proposal", "7"]);

    assert_eq!(code, 1, "{said}");
    assert!(!city.branch("s").0, "{said}");
    for branch in ["s", "t"] {
        assert!(
            !city.git(&other, &["branch", "--list", branch]).is_empty(),
            "{said}"
        );
    }
}

#[test]
fn a_clearing_that_withdrew_the_proposal_and_stopped_can_be_run_again() {
    let city = City::new();
    let folder = city.hand();
    let head = city.git(&folder, &["rev-parse", "HEAD"]);
    city.proposal(7, &head, "s");
    let late = format!(
        "git -C {} commit -q --allow-empty -m late",
        folder.display()
    );
    city.put("on-close", &format!("rm \"$D/on-close\"; {late}"));
    let (code, said) = city.other(&["--given-up", "no", "--proposal", "7"]);
    assert_eq!(code, 1, "{said}");
    assert!(!city.at("proposal-7.json").exists(), "{said}");

    let (code, said) = city.run(&[], &["wm-1", "--proposal", "8"]);

    assert_eq!(code, 2, "{said}");

    let (code, said) = city.run(&[], &["wm-1", "--proposal", "7"]);

    assert_eq!(code, 1, "{said}");
    assert!(!folder.exists(), "{said}");
}

#[test]
fn a_withdrawal_that_only_half_happened_is_not_taken_as_done() {
    let city = City::new();
    let head = city.git(&city.hand(), &["rev-parse", "HEAD"]);
    city.proposal(7, &head, "s");
    city.put("half", "");
    let (code, said) = city.other(&["--given-up", "no", "--proposal", "7"]);
    assert_eq!(code, 1, "{said}");

    let (code, said) = city.run(&[], &["wm-1"]);

    assert_eq!(code, 2, "{said}");
    assert_eq!(city.found("beads", "wm-1")["status"], "open");
}

#[test]
fn a_proposal_that_is_not_the_pieces_work_is_not_withdrawn() {
    let city = City::new();
    let folder = city.hand();
    let theirs = city.commit(&folder, "theirs", "x\n");
    city.commit(&folder, "mine", "x\n");
    // A Radicle patch names no branch.
    let patch = json!({"status": "open", "head": theirs});
    city.put("proposal-7.json", &patch.to_string());

    let (code, said) = city.other(&["--given-up", "no", "--proposal", "7"]);

    assert_eq!(code, 2, "{said}");
    assert!(said.contains("where nothing of the piece stands"), "{said}");
    assert!(city.at("proposal-7.json").exists());
}

#[test]
fn a_word_with_no_bead_is_written_before_anything_goes() {
    let city = City::new();
    let alias = "r/weforge-method.t";
    let folder = city.folder("weforge-method.t", "t", "main", alias);
    let head = city.commit(&folder, "new", "x\n");
    let log = "city/.gc/runtime/packs/weforge-method/clear-r-weforge-method.t.log";
    fs::create_dir_all(city.at(log)).unwrap();

    let (code, said) = city.run(&[], &[alias, "--given-up", "no"]);

    assert_eq!(code, 2, "{said}");
    assert!(folder.exists());
    fs::remove_dir(city.at(log)).unwrap();

    let (code, said) = city.run(&[], &[alias, "--given-up", "no"]);

    assert_eq!(code, 0, "{said}");
    assert!(!city.branch("t").0, "{said}");
    assert!(city.read(log).contains(&head), "{said}");
}

#[test]
fn a_given_up_word_names_who_gave_it_through_the_unit_and_covers_what_stood() {
    let city = City::new();
    let folder = city.hand();
    let head = city.commit(&folder, "new", "x\n");
    city.git(&folder, &["push", "-q", "origin", "s"]);
    city.proposal(7, &head, "s");

    let said = city.own(&["--given-up", "not wanted", "--proposal", "7"]);

    assert_eq!(city.branch("s"), (false, false), "{said}");
    assert!(!city.at("proposal-7.json").exists(), "{said}");
    let comment = city.comment("wm-1");
    assert!(
        comment.contains(&format!("Cleared as given up by {ALIAS}: not wanted")),
        "{comment}"
    );
    let record = &city.found("beads", "wm-1")["metadata"]["weforge.clear"];
    assert!(record.as_str().unwrap().contains(&head), "{record}");
}

#[test]
fn a_resumed_given_up_word_leaves_a_proposal_that_has_moved_on() {
    let city = City::new();
    let head = city.git(&city.hand(), &["rev-parse", "HEAD"]);
    city.proposal(7, &head, "s");
    city.put("on-close", "rm \"$D/on-close\"; kill -9 $PPID");
    city.own(&["--given-up", "not wanted", "--proposal", "7"]);
    // Where a parked attempt stood, which the word covers too.
    let kept = "2222";
    city.edit(|state| {
        let record = &mut state["beads"][0]["metadata"]["weforge.clear"];
        let mut said: Value = serde_json::from_str(record.as_str().unwrap()).unwrap();
        said["given"].as_array_mut().unwrap().push(json!(kept));
        *record = json!(said.to_string());
    });
    city.proposal(7, kept, "s");
    city.proposal(8, &head, "s");

    // Nor is another proposal withdrawn at the head the word was given on.
    for id in ["8", "7"] {
        let (code, said) = city.run(&[], &["wm-1", "--proposal", id]);

        assert_eq!(code, 1, "{said}");
        assert!(said.contains("its head has moved"), "{said}");
        assert!(city.at(&format!("proposal-{id}.json")).exists());
    }
}

#[test]
fn every_reason_against_is_named_and_nothing_changes() {
    let city = City::new();
    let folder = city.hand();
    fs::write(folder.join("file"), "unsaved\n").unwrap();
    city.add("beads", bead("wm-2", "r", "open", ALIAS, json!({})));
    city.session("s2", "r/other", &folder);
    fs::create_dir_all(city.at("proc/77")).unwrap();
    symlink(&folder, city.at("proc/77/cwd")).unwrap();
    let trial = city.at("scratch/s/clone");
    city.git(
        &city.at("."),
        &["clone", "-q", "forge.git", "scratch/s/clone"],
    );
    city.commit(&trial, "only-here", "x\n");
    // The remote had it at the last push and has it no longer.
    city.git(&trial, &["push", "-q", "origin", "HEAD:gone"]);
    city.git(
        &city.at("forge.git"),
        &["update-ref", "-d", "refs/heads/gone"],
    );
    // A checkout set to fetch into its own branches keeps the one it has.
    let spec = "+refs/heads/exp/*:refs/heads/exp/*";
    city.git(&trial, &["config", "--add", "remote.origin.fetch", spec]);
    city.git(&trial, &["branch", "exp/mine"]);
    city.proposal(9, "1", "theirs");
    let before = city.read("state.json");

    // Two beads are held, so the piece is named; no session is.
    let (code, said) = city.run(&[], &["wm-1", "--done", "x", "--proposal", "9"]);

    assert_eq!(code, 2, "{said}");
    assert!(
        !city
            .git(&trial, &["branch", "--list", "exp/mine"])
            .is_empty()
    );
    for reason in [
        "proposal 9 is of branch theirs, which is not the piece's",
        "has a change no commit has",
        "the hand also holds wm-2",
        "session s2 works in",
        "has a commit no remote of it has",
        "pass --session s1",
    ] {
        assert!(said.contains(reason), "{reason}: {said}");
    }
    city.edit(|state| state["sessions"][1]["closed"] = json!(true));
    fs::create_dir(city.at("proc/77/fd")).unwrap();
    fs::rename(city.at("proc/77/cwd"), city.at("proc/77/fd/3")).unwrap();
    let (_, said) = city.run(&[], &["wm-1", "--done", "x"]);
    assert!(said.contains("process 77 works in"), "{said}");
    fs::remove_dir_all(city.at("proc/77")).unwrap();
    // An argument that leads there through a link.
    symlink(city.rig.join("worktrees"), city.rig.join("to")).unwrap();
    city.put("proc/78/cmdline", "less\0to/weforge-method.s/file\0");
    symlink(&city.rig, city.at("proc/78/cwd")).unwrap();
    let (_, said) = city.run(&[], &["wm-1", "--done", "x"]);
    assert!(said.contains("process 78 works in"), "{said}");
    assert!(folder.exists());
    city.edit(|state| state["sessions"][1]["closed"] = json!(false));
    assert_eq!(city.read("state.json"), before);
}

#[test]
fn a_new_hand_under_a_dead_ones_alias_is_left_alone() {
    let city = City::new();
    let folder = city.hand();
    city.closed("2026-01-01T00:00:00Z");

    let (code, said) = city.other(&[]);

    assert_eq!(code, 2, "{said}");
    assert!(said.contains("newer than the closed bead"), "{said}");
    assert!(folder.exists());
}

#[test]
fn a_change_of_the_tracked_settings_alone_is_logged_and_passed_over() {
    let city = City::new();
    let folder = city.hooked();

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 0, "{said}");
    assert!(said.contains("+{\"hooks\":1}"), "{said}");
    assert!(!folder.exists());

    let city = City::new();
    let folder = city.hooked();
    let log = "city/.gc/runtime/packs/weforge-method/clear-wm-1.log";
    fs::create_dir_all(city.at(log)).unwrap();

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 2, "{said}");
    assert!(folder.exists());

    let city = City::new();
    let folder = city.hooked();
    city.put("rig/.git/info/attributes", ".claude/settings.json -diff\n");
    city.git(&folder, &["add", ".claude/settings.json"]);
    fs::write(folder.join(".claude/settings.json"), "{}\n").unwrap();

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 0, "{said}");
    assert!(said.contains("GIT binary patch"), "{said}");

    let city = City::new();
    let folder = city.hooked();
    fs::write(folder.join(".claude/settings.json"), b"caf\xe9\n").unwrap();

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 2, "{said}");
    assert!(folder.exists());
}

#[test]
fn a_session_closed_by_another_is_still_waited_for_and_its_folder_kept() {
    let city = City::new();
    let folder = city.hand();
    city.edit(|state| state["sessions"][0]["closed"] = json!(true));
    // A pass under way, which does not end.
    let started = json!({"record_type": "cycle_start", "tick_id": "t",
        "ts": "2000-01-01T00:00:00Z"});
    city.put("trace.json", &json!({"records": [started]}).to_string());

    let (code, said) = city.run(&[], &["wm-1", "--done", "x"]);

    assert_eq!(code, 1, "{said}");
    assert!(folder.exists());
    assert!(said.contains("Gas City had not let go of it"), "{said}");
    assert!(said.contains("not reached") && city.branch("s").0, "{said}");
    // A second run counts from the same time.
    let record = city.found("beads", "wm-1")["metadata"]["weforge.clear"].to_string();
    assert!(!record.contains("\\\"closed\\\":null"), "{record}");
}

#[test]
fn a_session_that_comes_back_is_closed_again() {
    let city = City::new();
    let folder = city.hand();
    city.put(
        "on-close",
        &format!(
            "edit '.sessions += if .sessions|length == 1 then \
             [{{id:\"s2\",alias:\"{ALIAS}\",closed:false}}] else [] end'"
        ),
    );

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 0, "{said}");
    assert_eq!(city.found("sessions", "s2")["closed"], true, "{said}");
    assert!(!folder.exists());
}

#[test]
fn a_branch_that_moves_as_the_session_closes_stops_the_clearing_which_says_so() {
    let city = City::new();
    let folder = city.hand();
    city.put("scratch/s/notes", "x");
    city.put(
        "on-close",
        &format!(
            "git -C {} commit -q --allow-empty -m late",
            folder.display()
        ),
    );

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 1, "{said}");
    assert!(folder.exists() && city.at("scratch/s/notes").exists());
    assert!(said.contains("its commit has moved"), "{said}");
    assert!(
        said.contains("scratch") && said.contains("not reached"),
        "{said}"
    );
    assert!(city.branch("s").0);
}

#[test]
fn a_unit_that_is_killed_tells_the_mayor_and_the_bead_finishes_it() {
    let city = City::new();
    let folder = city.hand();
    city.put("on-close", "rm \"$D/on-close\"; kill -9 $PPID");

    city.own(&["--done", "x"]);

    let mail = city.read("mail");
    assert!(
        mail.contains("clearing wm-1") && mail.contains("cut off"),
        "{mail}"
    );
    assert!(folder.exists());
    assert_eq!(city.found("beads", "wm-1")["assignee"], "mayor");

    let (code, said) = city.run(&[], &["wm-1"]);

    assert_eq!(code, 0, "{said}");
    assert!(!folder.exists());
    assert_eq!(city.found("beads", "wm-1")["status"], "closed");
    assert!(city.comment("wm-1").contains(ALIAS), "the first word holds");
}

#[test]
fn a_branch_another_folder_stands_on_stays() {
    let city = City::new();
    city.hand();
    let second = city.at("elsewhere").display().to_string();
    city.git(&city.rig, &["worktree", "add", "-qf", &second, "s"]);

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 1, "{said}");
    assert!(said.contains("another folder stands on it"), "{said}");
    assert!(city.branch("s").0);
}

#[test]
fn scratch_that_another_alias_uses_stays() {
    let city = City::new();
    city.hand();
    city.put("scratch/s/notes", "x");
    city.session("s2", "other/weforge-method.s", &city.at("city"));

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 0, "{said}");
    assert!(city.at("scratch/s/notes").exists());
    assert!(said.contains("other/weforge-method.s uses it"), "{said}");
}

#[test]
fn only_the_pieces_own_directory_is_its_scratch() {
    let city = City::new();
    city.hand();
    city.put("elsewhere/kept", "x");
    symlink(city.at("elsewhere"), city.at("scratch/s")).unwrap();

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 0, "{said}");
    assert!(city.at("elsewhere/kept").exists(), "{said}");
    let (code, said) = city.run(&[], &["r/weforge-method..", "--done", "x"]);
    assert_eq!(code, 2, "{said}");
}

#[test]
fn a_scratch_checkout_is_trusted_no_further_than_it_and_its_remote_show() {
    let city = City::new();
    city.hand();
    for clone in ["scratch/s/hidden", "scratch/s/moved"] {
        city.git(&city.at("."), &["clone", "-q", "forge.git", clone]);
    }
    let hidden = city.at("scratch/s/hidden");
    city.git(&hidden, &["config", "status.showUntrackedFiles", "no"]);
    city.put("scratch/s/hidden/notes", "x");
    // A remote whose refs change between one look and the next.
    let moving = r#"f() { git upload-pack "$@"; git -C "$1" branch n$$ main; }; f"#;
    let moved = city.at("scratch/s/moved");
    city.git(&moved, &["config", "remote.origin.uploadpack", moving]);

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 2, "{said}");
    for reason in [
        "hidden has a change no commit has",
        "moved has a remote that cannot be read",
    ] {
        assert!(said.contains(reason), "{reason}: {said}");
    }
}

#[test]
fn only_the_same_change_by_the_same_author_at_the_same_second_has_landed() {
    const AT: &str = "2026-03-01T00:00:00Z";
    let lines = |d: &str| format!("a\nb\nc\n{d}\ne\nf\ng\n");
    // What main gets in place of the branch's commit, and whether that is it.
    for (there, at, landed) in [
        (lines("one two"), AT, true),
        (lines("onetwo"), AT, false),
        (lines("one two"), "2026-03-01T00:00:01Z", false),
        ("a\none two\nc\nd\ne\nf\ng\n".into(), AT, false),
    ] {
        let mut city = City::new();
        let folder = city.hand();
        city.env.insert("GIT_AUTHOR_DATE".into(), AT.into());
        city.commit(&folder, "file", &lines("one two"));
        city.env.insert("GIT_AUTHOR_DATE".into(), at.into());
        city.commit(&city.rig, "other", "x\n");
        let main = city.commit(&city.rig, "file", &there);
        city.land(&main);

        let (code, said) = city.other(&["--done", "x"]);

        assert_eq!(code, i32::from(!landed), "{there} {at}: {said}");
        assert_eq!(city.branch("s").0, !landed, "{there} {at}: {said}");
    }

    // Made, undone and made again, with main holding the first two.
    let mut city = City::new();
    let folder = city.hand();
    city.env.insert("GIT_AUTHOR_DATE".into(), AT.into());
    for d in ["x", "d", "x"] {
        city.commit(&folder, "file", &lines(d));
    }
    city.commit(&city.rig, "other", "x\n");
    city.commit(&city.rig, "file", &lines("x"));
    let main = city.commit(&city.rig, "file", &lines("d"));
    city.land(&main);

    let (code, said) = city.other(&["--done", "x"]);

    assert_eq!(code, 1, "{said}");
    assert!(city.branch("s").0, "{said}");
}

/// A build of rig `r`: part `wm-5`, its closed task `wm-6` with a folder and
/// branch, and publish's record of the delivery. `shape` makes the task's
/// commits and gives the source, which is rebased on a default branch that
/// moved meanwhile, next to the line a task may change, and merged.
fn build(city: &City, shape: impl FnOnce(&City, &Path) -> String) -> PathBuf {
    let base = city.git(&city.rig, &["rev-parse", "main"]);
    let task = city.folder("wm-6", "wm-6", "main", "");
    let source = shape(city, &task);
    city.commit(&city.rig, "file", "a\nB\nc\nd\ne\nf\ng\n");
    let rebase = ["rebase", "-q", "--onto", "main", &base, &source];
    city.git(&city.rig, &rebase);
    let tested = city.git(&city.rig, &["rev-parse", "HEAD"]);
    city.git(&city.rig, &["checkout", "-q", "main"]);
    city.git(&city.rig, &["merge", "-q", "--no-ff", &tested]);
    city.git(&city.rig, &["push", "-q", "origin", "main"]);
    let part = json!({"issue_type": "epic", "labels": ["s", "member:r"]});
    city.add("beads", bead("wm-5", "r", "open", "", part));
    city.add(
        "beads",
        bead("wm-6", "r", "closed", "", json!({"parent": "wm-5"})),
    );
    let helper = json!({"metadata": {"weforge.publish.part": "wm-5",
        "weforge.publish.source_head": source, "weforge.publish.tested_commit": tested,
        "weforge.publish.base": base}});
    city.add("beads", bead("wm-8", "r", "closed", "", helper));
    task
}

#[test]
fn a_build_lands_through_its_delivery_and_names_what_did_not() {
    let city = City::new();
    let task = build(&city, |city, task| {
        city.commit(task, "file", "a\nb\nc\nD\ne\nf\ng\n");
        city.commit(task, "two", "2\n")
    });
    let parked = city.commit(&city.rig, "attempt", "x\n");
    city.git(&city.rig, &["reset", "-q", "--hard", "HEAD~1"]);
    let kept = "refs/weforge/parked/wm-6/1";
    city.git(&city.rig, &["update-ref", kept, &parked]);

    let (code, said) = city.run(&[], &["wm-5", "--set-down", "x"]);

    assert_eq!(code, 2, "{said}");
    assert!(said.contains("a build is not set down"), "{said}");

    let (code, said) = city.run(&[], &["wm-5", "--done", "x"]);

    assert_eq!(code, 1, "{said}");
    assert!(!task.exists(), "{said}");
    assert!(!city.branch("wm-6").0, "{said}");
    assert_eq!(city.git(&city.rig, &["rev-parse", kept]), parked);
    assert!(city.comment("wm-5").contains("parked attempt"), "{said}");
}

#[test]
fn a_given_up_build_closes_the_task_a_worker_holds_and_not_over_an_open_child() {
    for child in [false, true] {
        let city = City::new();
        build(&city, |city, task| city.commit(task, "one", "1\n"));
        city.edit(|state| {
            state["beads"][1]["status"] = json!("in_progress");
            state["beads"][1]["assignee"] = json!("r/worker");
        });
        if child {
            let under = json!({"parent": "wm-6"});
            city.add("beads", bead("wm-7", "r", "open", "", under));
        }

        let (code, said) = city.run(&[], &["wm-5", "--given-up", "no"]);

        assert_eq!(code, i32::from(child), "{said}");
        let closed = city.found("beads", "wm-6")["status"] == "closed";
        assert_eq!(closed, !child, "{said}");
    }
}

#[test]
fn a_commit_added_after_publish_tested_the_delivery_stays() {
    // The second is what a publish stopped between recording a new source and
    // testing it leaves.
    for recorded in [false, true] {
        let mut city = City::new();
        let task = build(&city, |city, task| city.commit(task, "one", "1\n"));
        let at = "2026-03-01T00:00:00Z";
        city.env.insert("GIT_AUTHOR_DATE".into(), at.into());
        let later = city.commit(&task, "later", "x\n");
        if recorded {
            city.edit(|state| {
                state["beads"][2]["metadata"]["weforge.publish.source_head"] = json!(later);
            });
        }

        let (code, said) = city.run(&[], &["wm-5", "--done", "x"]);

        assert_eq!(code, 1, "{recorded}: {said}");
        assert_eq!(city.branch("wm-6"), (true, true), "{recorded}: {said}");
    }
}

#[test]
fn a_merge_among_a_builds_tasks_is_not_proved_by_the_delivery() {
    let city = City::new();
    build(&city, |city, task| {
        // A second folder of the task, which its lock alone ties to it.
        let side = city.folder("side", "side", "main", "wm-6");
        city.commit(&side, "two", "2\n");
        city.commit(task, "one", "1\n");
        city.git(task, &["merge", "-q", "--no-edit", "side"]);
        city.git(task, &["rev-parse", "HEAD"])
    });

    let (code, said) = city.run(&[], &["wm-5", "--done", "x"]);

    assert_eq!(code, 1, "{said}");
    assert!(!city.rig.join("worktrees/side").exists(), "{said}");
    assert!(city.branch("wm-6").0, "{said}");
}

#[test]
fn a_feature_is_cleared_once_every_piece_is_closed_and_not_before() {
    let city = City::new();
    city.git(&city.rig, &["branch", "s"]);
    city.git(&city.rig, &["push", "-q", "origin", "s"]);
    city.put("scratch/s/notes", "x");
    let evidence = "city/.gc/runtime/packs/weforge-method/evidence/s/log";
    city.put(evidence, "x");
    let labels = json!({"issue_type": "epic", "labels": ["s"]});
    city.add("beads", bead("wf-1", "", "open", "", labels));
    let phase = json!({"labels": ["s"]});
    city.add("beads", bead("wm-1", "r", "open", "", phase));

    let (code, said) = city.run(&[], &["wf-1", "--done", "shipped"]);

    assert_eq!(code, 2, "{said}");
    assert!(said.contains("wm-1 is not closed"), "{said}");
    city.edit(|state| state["beads"][1]["status"] = json!("closed"));
    fs::create_dir_all(city.at("proc/9")).unwrap();
    symlink(city.at(evidence), city.at("proc/9/cwd")).unwrap();

    let (code, said) = city.run(&[], &["wf-1", "--done", "shipped"]);

    assert_eq!(code, 1, "{said}");
    assert!(city.at(evidence).exists(), "{said}");
    fs::remove_dir_all(city.at("proc/9")).unwrap();

    let (code, said) = city.run(&[], &["wf-1"]);

    assert_eq!(code, 0, "{said}");
    assert_eq!(city.branch("s"), (false, false), "{said}");
    assert!(!city.at("scratch/s").exists() && !city.at(evidence).exists());
    assert_eq!(city.found("beads", "wf-1")["status"], "closed");
}

#[test]
fn a_hand_under_its_features_slug_leaves_the_branch_and_the_scratch_for_the_next() {
    let city = City::new();
    let folder = city.hand();
    city.commit(&folder, "design", "x\n");
    city.put("scratch/s/notes", "x");
    city.edit(|state| state["beads"][0]["labels"] = json!(["s"]));

    let (code, said) = city.other(&["--done", "designed"]);

    assert_eq!(code, 0, "{said}");
    assert!(!folder.exists());
    assert_eq!(city.branch("s"), (true, true), "{said}");
    assert!(city.at("scratch/s/notes").exists());
    assert_eq!(city.found("beads", "wm-1")["status"], "closed");
}

#[test]
fn a_feature_finds_the_branch_a_hand_left_where_no_rig_is() {
    let city = City::new();
    city.git(&city.at("."), &["clone", "-q", "forge.git", "home"]);
    let home = city.at("home");
    city.git(&home, &["checkout", "-qb", "s"]);
    city.commit(&home, "design", "x\n");
    city.git(&home, &["checkout", "-q", "main"]);
    let epic = json!({"issue_type": "epic", "labels": ["s"]});
    city.add("beads", bead("wf-1", "", "open", "", epic));
    let gone = json!({"repo": city.at("gone"), "name": "s"});
    city.git(&home, &["branch", "review", "s"]);
    city.git(&home, &["branch", "pushed", "s"]);
    city.git(&home, &["push", "-q", "origin", "pushed"]);
    let tip = city.git(&home, &["rev-parse", "s"]);
    let pushed = json!({"repo": home, "name": "pushed", "local": tip});
    let taken = json!({"repo": home, "name": "review", "local": "1111"});
    let record =
        json!({"branches": [{"repo": home, "name": "s"}, gone, taken, pushed]}).to_string();
    let phase = json!({"labels": ["s"], "metadata": {"weforge.clear": record}});
    city.add("beads", bead("wm-1", "r", "closed", "", phase));

    let (code, said) = city.run(&[], &["wf-1", "--given-up", "dropped"]);

    assert_eq!(code, 1, "{said}");
    for left in [
        "gone: the repository is gone",
        "has moved since it was recorded",
    ] {
        assert!(city.comment("wf-1").contains(left), "{left}: {said}");
    }
    assert!(
        !city.git(&home, &["branch", "--list", "review"]).is_empty(),
        "{said}"
    );
    for branch in ["s", "pushed"] {
        let listed = city.git(&home, &["branch", "--list", branch]);
        assert!(listed.is_empty(), "{branch}: {said}");
    }
    // Run again, it still names the one that is gone, and once.
    city.run(&[], &["wf-1"]);
    let record = city.found("beads", "wf-1")["metadata"]["weforge.clear"].to_string();
    let gone = city.at("gone").display().to_string();
    assert_eq!(record.matches(&gone).count(), 1, "{record}");
}
