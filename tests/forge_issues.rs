//! Issue contract tests; the adapter harnesses also exercise the CLI.
mod support;
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use support::Harness;
use weforge_method::process::run;

use serde_json::json;
use weforge_method::forge::issues::{Issue, IssueComment, add_resolutions, resolve_ids, taken_up};

fn comment(text: &str, factory: bool) -> IssueComment {
    IssueComment {
        id: "1".into(),
        author: "author".into(),
        at: json!(1),
        text: text.into(),
        factory,
        counts: factory,
    }
}

#[test]
fn a_proposal_names_what_it_resolves_once() {
    let body = add_resolutions(
        "Body.\n\nResolves #2.",
        &["2".into(), "3".into(), "3".into()],
        "",
        true,
    )
    .unwrap();
    assert_eq!(body, "Body.\n\nResolves #2.\n\nResolves #3.");
}

#[test]
fn state_reports_what_it_resolves() {
    assert_eq!(
        resolve_ids("Body. Resolves #2. Resolves #3. Fixes #4.", true),
        vec!["2", "3"]
    );
}

#[test]
fn an_update_keeps_the_sentences() {
    let body = add_resolutions("New body", &["3".into()], "Old. Resolves #2.", true).unwrap();
    assert_eq!(body, "New body\n\nResolves #2. Resolves #3.");
}

#[test]
fn resolution_text_must_be_a_whole_sentence() {
    assert!(resolve_ids("Do not say Resolves #2.\n> Resolves #3.", true).is_empty());
}

struct World {
    _h: Harness,
    repo: PathBuf,
    fixture: PathBuf,
    answers: BTreeMap<String, Vec<serde_json::Value>>,
    env: HashMap<String, String>,
}
impl World {
    fn new(github: bool) -> Self {
        let h = Harness::new();
        let root = h.root.path().canonicalize().unwrap();
        let repo = root.join("repo");
        fs::create_dir_all(repo.join(".git")).unwrap();
        let fixture = root.join("answers.json");
        h.link("rad");
        h.link("git");
        h.link("gh");
        let mut env = h.env();
        env.insert("STUB_LOG".into(), h.log.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert(
            "WEFORGE_RADICLE_SETTINGS".into(),
            root.join("no-settings").display().to_string(),
        );
        if github {
            fs::create_dir(repo.join(".weforge")).unwrap();
            fs::write(
                repo.join(".weforge/config.toml"),
                "[forge]\nname = \"github\"\n",
            )
            .unwrap();
            let token = root.join("token");
            let settings = root.join("github.toml");
            fs::write(&token, "ghs_not-a-real-token\n2026-11-12T01:00:00Z\n").unwrap();
            fs::write(&settings, format!("client_id = \"Iv23liSCRATCH\"\ninstallation_id = 880001\nslug = \"octo-owner-weforge\"\nbot_login = \"octo-owner-weforge[bot]\"\nbot_id = 990001\nowner_id = 770001\nowner_login = \"octo-owner\"\nkey_path = \"/nonexistent/app-key.pem\"\ntoken_file = {:?}\n", token.display().to_string())).unwrap();
            env.insert(
                "WEFORGE_GITHUB_SETTINGS".into(),
                settings.display().to_string(),
            );
            env.insert("WEFORGE_NOW".into(), "2026-11-12T00:00:00Z".into());
        }
        let mut world = Self {
            _h: h,
            repo,
            fixture,
            answers: BTreeMap::new(),
            env,
        };
        if github {
            world.answer(
                "git",
                &["config", "--get", "remote.origin.url"],
                "https://github.com/octo-owner/scratch.git\n",
                "",
                0,
            );
        }
        world
    }
    fn answer(&mut self, tool: &str, args: &[&str], out: &str, err: &str, code: i32) {
        let args: Vec<String> = args.iter().map(|arg| (*arg).into()).collect();
        self.answers
            .entry(serde_json::to_string(&(tool, args)).unwrap())
            .or_default()
            .push(json!({"stdout":out,"stderr":err,"code":code}));
    }
    fn rad_list(&mut self, repo: &str, out: &str) {
        self.answer(
            "rad",
            &["cob", "list", "--repo", repo, "--type", "xyz.radicle.issue"],
            out,
            "",
            0,
        );
    }
    fn rad_show(&mut self, repo: &str, id: &str, out: &str, err: &str, code: i32) {
        self.answer(
            "rad",
            &[
                "cob",
                "show",
                "--repo",
                repo,
                "--type",
                "xyz.radicle.issue",
                "--object",
                id,
            ],
            out,
            err,
            code,
        );
    }
    fn api(&mut self, path: &str, body: &serde_json::Value) {
        self.answer("gh", &["api", "-X", "GET", path], &body.to_string(), "", 0);
    }
    fn pages(&mut self, path: &str, body: &serde_json::Value) {
        self.answer(
            "gh",
            &["api", "-X", "GET", path, "--paginate", "--slurp"],
            &body.to_string(),
            "",
            0,
        );
    }
    fn exec(&mut self, args: &[&str]) -> (i32, serde_json::Value) {
        fs::write(&self.fixture, serde_json::to_string(&self.answers).unwrap()).unwrap();
        let mut argv: Vec<OsString> = vec!["--repo".into(), self.repo.clone().into()];
        argv.extend(args.iter().map(OsString::from));
        let env: HashMap<OsString, OsString> =
            self.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
        let result = run(
            env!("CARGO_BIN_EXE_weforge-forge").as_ref(),
            &argv,
            &self.repo,
            &env,
            &(1..=255).collect::<Vec<_>>(),
        )
        .unwrap();
        (result.status, serde_json::from_str(&result.stdout).unwrap())
    }
}
const REPO: &str = "repos/octo-owner/scratch";
fn gh_issue(number: u64, login: &str, id: u64) -> serde_json::Value {
    let mut issue: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/github/issue-open.json")).unwrap();
    issue["number"] = json!(number);
    issue["created_at"] = json!("2026-01-01T00:00:00Z");
    issue["user"] = json!({"login":login,"id":id,"type":"User"});
    issue
}
#[test]
fn a_pull_request_is_not_an_issue() {
    let mut w = World::new(true);
    let mut value = gh_issue(5, "bot", 990001);
    value["pull_request"] = json!({});
    w.api(&format!("{REPO}/issues/5"), &value);
    let (status, answer) = w.exec(&["issue", "5"]);
    assert_eq!(status, 1);
    assert_eq!(answer["error"], "5 is a pull request, not an issue");
}
#[test]
fn issues_leaves_pull_requests_out() {
    let mut w = World::new(true);
    let mut pr = gh_issue(6, "bot", 990001);
    pr["pull_request"] = json!({});
    w.pages(
        &format!("{REPO}/issues?state=open&per_page=100"),
        &json!([[gh_issue(5, "bot", 990001), pr]]),
    );
    let (status, answer) = w.exec(&["issues"]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["issues"].as_array().unwrap().len(), 1);
}
#[test]
fn issues_reads_every_page() {
    let mut w = World::new(true);
    w.pages(
        &format!("{REPO}/issues?state=all&per_page=100"),
        &json!([[gh_issue(5, "bot", 990001)], [gh_issue(6, "bot", 990001)]]),
    );
    let (status, answer) = w.exec(&["issues", "--all"]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["issues"].as_array().unwrap().len(), 2);
}
#[test]
fn issues_turned_off_is_refused() {
    let mut w = World::new(true);
    w.answer(
        "gh",
        &["api", "-X", "GET", &format!("{REPO}/issues/5")],
        "{\"message\":\"Gone\",\"status\":\"410\"}",
        "gh: Gone (HTTP 410)",
        1,
    );
    let (status, answer) = w.exec(&["issue", "5"]);
    assert_eq!(status, 3);
    assert_eq!(answer["refused"], "issues-off");
}
#[test]
fn another_repository_is_read_by_in() {
    let mut w = World::new(true);
    let path = "repos/other/project";
    w.api(&format!("{path}/issues/5"), &gh_issue(5, "person", 20));
    w.api(
        &format!("{path}/collaborators/person/permission"),
        &json!({"permission":"write"}),
    );
    w.pages(
        &format!("{path}/issues/5/comments?per_page=100"),
        &json!([[]]),
    );
    let (status, answer) = w.exec(&["issue", "5", "--in", "other/project"]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["reference"], "other/project#5");
    assert_eq!(answer["counts"], true);
}
#[test]
fn a_stranger_does_not_count_and_the_owner_does() {
    let mut w = World::new(true);
    w.api(&format!("{REPO}/issues/5"), &gh_issue(5, "stranger", 20));
    w.api(
        &format!("{REPO}/collaborators/stranger/permission"),
        &json!({"permission":"none"}),
    );
    w.api(
        &format!("{REPO}/collaborators/owner/permission"),
        &json!({"permission":"write"}),
    );
    w.pages(&format!("{REPO}/issues/5/comments?per_page=100"), &json!([[{"id":22,"user":{"login":"owner","id":30,"type":"User"},"body":"hello","created_at":"today"}]]));
    let (status, a) = w.exec(&["issue", "5"]);
    assert_eq!(status, 0, "{a}");
    assert_eq!(a["counts"], false);
    assert_eq!(a["comments"][0]["counts"], true);
}
#[test]
fn closed_as_not_planned_duplicate_or_without_a_reason_is_closed() {
    for reason in [json!("not_planned"), json!("duplicate"), json!(null)] {
        let mut w = World::new(true);
        let mut value = gh_issue(5, "bot", 990001);
        value["state"] = json!("closed");
        value["state_reason"] = reason;
        w.api(&format!("{REPO}/issues/5"), &value);
        w.pages(
            &format!("{REPO}/issues/5/comments?per_page=100"),
            &json!([[]]),
        );
        let (status, a) = w.exec(&["issue", "5"]);
        assert_eq!(status, 0, "{a}");
        assert_eq!(a["status"], "closed");
    }
}
const RID: &str = "rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY";
const DID: &str = "did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD";
const ISSUE: &str = "47b66747b277eee71bff4d0af973a2cbf304b80d";
fn rad_context(w: &mut World, rid: &str, name: &str, delegate: &str) {
    w.answer("rad", &["inspect", "--rid"], &format!("{RID}\n"), "", 0);
    w.answer(
        "rad",
        &["inspect", rid, "--payload"],
        &json!({"xyz.radicle.project":{"name":name}}).to_string(),
        "",
        0,
    );
    w.answer("rad", &["self", "--did"], &format!("{DID}\n"), "", 0);
    w.answer(
        "rad",
        &["inspect", rid, "--delegates"],
        &format!("{delegate}\n"),
        "",
        0,
    );
}
fn rad_object() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/radicle/issue.json")).unwrap()
}
#[test]
fn an_edited_text_is_read_as_last_edited() {
    let mut w = World::new(false);
    rad_context(&mut w, RID, "weforge-commons", DID);
    let mut issue = rad_object();
    issue["thread"]["comments"][ISSUE]["edits"]
        .as_array_mut()
        .unwrap()
        .push(json!({"body":"edited","timestamp":999}));
    w.rad_show(RID, ISSUE, &issue.to_string(), "", 0);
    let (status, a) = w.exec(&["issue", ISSUE]);
    assert_eq!(status, 0, "{a}");
    assert_eq!(a["text"], "edited");
    assert_eq!(a["at"], "2026-12-17T09:56:23Z");
}
#[test]
fn a_deleted_radicle_issue_is_passed_over() {
    let mut w = World::new(false);
    rad_context(&mut w, RID, "weforge-commons", DID);
    let missing = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";
    w.rad_list(RID, &format!("{ISSUE}\n{missing}\n"));
    w.rad_show(RID, ISSUE, &rad_object().to_string(), "", 0);
    w.rad_show(
        RID,
        missing,
        "",
        &format!("object `{missing}` of type `xyz.radicle.issue` was not found"),
        1,
    );
    let (status, a) = w.exec(&["issues"]);
    assert_eq!(status, 0, "{a}");
    assert_eq!(a["issues"].as_array().unwrap().len(), 1);
}

#[test]
fn each_forge_rejects_the_wrong_repository_form() {
    let mut github = World::new(true);
    let (status, answer) = github.exec(&["issues", "--in", "rad:z2LuffJQq988nTwt4xePkdaD8kpYE"]);
    assert_eq!(status, 1);
    assert!(answer["error"].as_str().unwrap().contains("<owner>/<name>"));
    let mut radicle = World::new(false);
    let (status, answer) = radicle.exec(&["issues", "--in", "owner/repo"]);
    assert_eq!(status, 1);
    assert!(answer["error"].as_str().unwrap().contains("rad:z"));
}

#[test]
fn issue_reads_every_comment_page() {
    let mut w = World::new(true);
    w.api(&format!("{REPO}/issues/5"), &gh_issue(5, "bot", 990001));
    let comment = |id| json!({"id":id,"user":{"login":"bot","id":990001,"type":"Bot"},"body":"hello","created_at":"today"});
    w.pages(
        &format!("{REPO}/issues/5/comments?per_page=100"),
        &json!([[comment(1)], [comment(2)]]),
    );
    let (status, answer) = w.exec(&["issue", "5"]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["comments"].as_array().unwrap().len(), 2);
}

#[test]
fn the_newest_take_up_by_the_factory_is_read_and_a_quoted_one_is_not() {
    let mut w = World::new(true);
    w.api(&format!("{REPO}/issues/5"), &gh_issue(5, "bot", 990001));
    w.api(
        &format!("{REPO}/collaborators/person/permission"),
        &json!({"permission":"write"}),
    );
    let comment = |id, login, user_id, kind, body| {
        json!({
            "id": id, "user": {"login": login, "id": user_id, "type": kind},
            "body": body, "created_at": "today"
        })
    };
    w.pages(
        &format!("{REPO}/issues/5/comments?per_page=100"),
        &json!([[
            comment(
                1,
                "factory",
                990001,
                "Bot",
                "Taken up as `first`; it closes when the work lands."
            ),
            comment(
                2,
                "factory",
                990001,
                "Bot",
                "Taken up as `last`; it closes when the work lands."
            ),
            comment(
                3,
                "person",
                20,
                "User",
                "Taken up as `person`; it closes when the work lands."
            ),
            comment(
                4,
                "other-bot",
                21,
                "Bot",
                "Taken up as `other`; it closes when the work lands."
            ),
            comment(
                5,
                "factory",
                990001,
                "Bot",
                "> Taken up as `quoted`; it closes when the work lands."
            )
        ]]),
    );
    let (status, answer) = w.exec(&["issue", "5"]);
    assert_eq!(status, 0, "{answer}");
    let factories: Vec<_> = answer["comments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|comment| comment["factory"].as_bool().unwrap())
        .collect();
    assert_eq!(factories, [true, true, false, false, true]);
    assert_eq!(answer["taken_up"], "last");
}

#[test]
fn factory_take_up_words_match_the_reader() {
    assert_eq!(
        weforge_method::forge::issues::take_up_words("my-change"),
        "Taken up as `my-change`; it closes when the work lands."
    );
    let mut issue = Issue {
        id: "1".into(),
        reference: "r".into(),
        title: "t".into(),
        author: "a".into(),
        factory: false,
        counts: false,
        at: json!(1),
        text: "".into(),
        status: "open".into(),
        labels: vec![],
        comments: vec![],
    };
    issue.comments.push(comment(
        &weforge_method::forge::issues::take_up_words("my-change"),
        true,
    ));
    assert_eq!(taken_up(&issue).as_deref(), Some("my-change"));
}

#[test]
fn completed_issue_is_solved() {
    let mut w = World::new(true);
    let value: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/github/issue-closed.json")).unwrap();
    w.api(
        &format!("{REPO}/collaborators/pentaxis93/permission"),
        &json!({"permission":"admin"}),
    );
    w.api(&format!("{REPO}/issues/5"), &value);
    w.pages(
        &format!("{REPO}/issues/5/comments?per_page=100"),
        &json!([[]]),
    );
    let (status, a) = w.exec(&["issue", "5"]);
    assert_eq!(status, 0, "{a}");
    assert_eq!(a["status"], "solved");
}

#[test]
fn radicle_counts_delegates_and_recognizes_the_newest_factory_take_up() {
    let mut w = World::new(false);
    let delegate = "did:key:z6MkDelegate";
    rad_context(&mut w, RID, "weforge-commons", delegate);
    let mut issue = rad_object();
    let second = issue["thread"]["timeline"][1].as_str().unwrap().to_string();
    issue["thread"]["comments"][ISSUE]["author"] = json!("z6MkStranger");
    issue["thread"]["comments"][&second]["author"] = json!(delegate);
    issue["thread"]["comments"][&second]["edits"][0]["body"] =
        json!("Taken up as `first`; it closes when the work lands.");
    let new_id = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    issue["thread"]["comments"][new_id] = json!({"author":DID,"body":"ignored","edits":[{"timestamp":1798265231000_u64,"body":"Taken up as `last`; it closes when the work lands."}]});
    issue["thread"]["timeline"]
        .as_array_mut()
        .unwrap()
        .push(json!(new_id));
    w.rad_show(RID, ISSUE, &issue.to_string(), "", 0);
    let (status, a) = w.exec(&["issue", ISSUE]);
    assert_eq!(status, 0, "{a}");
    assert_eq!(a["counts"], false);
    assert_eq!(a["comments"][0]["counts"], true);
    assert_eq!(a["taken_up"], "last");
}

#[test]
fn radicle_closed_reasons_and_issue_fields_match_the_contract() {
    for (reason, expected) in [("solved", "solved"), ("other", "closed")] {
        let mut w = World::new(false);
        rad_context(&mut w, RID, "weforge-commons", DID);
        let mut issue = rad_object();
        issue["state"] = json!({"status":"closed", "reason":reason});
        w.rad_show(RID, ISSUE, &issue.to_string(), "", 0);
        let (status, answer) = w.exec(&["issue", ISSUE]);
        assert_eq!(status, 0, "{answer}");
        assert_eq!(answer["status"], expected);
        let mut keys: Vec<_> = answer
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "at",
                "author",
                "comments",
                "counts",
                "id",
                "labels",
                "reference",
                "status",
                "taken_up",
                "text",
                "title"
            ]
        );
    }
}

#[test]
fn adapters_return_the_same_issue_and_list_shapes() {
    let mut gh = World::new(true);
    gh.api(&format!("{REPO}/issues/5"), &gh_issue(5, "bot", 990001));
    gh.pages(
        &format!("{REPO}/issues/5/comments?per_page=100"),
        &json!([[]]),
    );
    gh.pages(
        &format!("{REPO}/issues?state=open&per_page=100"),
        &json!([[gh_issue(5, "bot", 990001)]]),
    );
    let mut rad = World::new(false);
    rad_context(&mut rad, RID, "weforge-commons", DID);
    rad.rad_list(RID, &format!("{ISSUE}\n"));
    rad.rad_show(RID, ISSUE, &rad_object().to_string(), "", 0);
    let (a, gi) = gh.exec(&["issue", "5"]);
    let (b, ri) = rad.exec(&["issue", ISSUE]);
    assert_eq!((a, b), (0, 0), "{gi} {ri}");
    assert_eq!(
        gi.as_object().unwrap().keys().collect::<Vec<_>>(),
        ri.as_object().unwrap().keys().collect::<Vec<_>>()
    );
    assert_eq!(gi["status"], ri["status"]);
    let (a, gl) = gh.exec(&["issues"]);
    let (b, rl) = rad.exec(&["issues"]);
    assert_eq!((a, b), (0, 0), "{gl} {rl}");
    assert_eq!(
        gl["issues"][0]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        rl["issues"][0]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>()
    );
    assert_eq!(gl["issues"][0]["status"], rl["issues"][0]["status"]);
}

#[test]
fn radicle_issue_list_filters_closed_and_all_includes_it() {
    for all in [false, true] {
        let mut w = World::new(false);
        rad_context(&mut w, RID, "weforge-commons", DID);
        let mut issue = rad_object();
        issue["state"] = json!({"status":"closed", "reason":"solved"});
        w.rad_list(RID, &format!("{ISSUE}\n"));
        w.rad_show(RID, ISSUE, &issue.to_string(), "", 0);
        let (status, answer) = w.exec(if all {
            &["issues", "--all"]
        } else {
            &["issues"]
        });
        assert_eq!(status, 0, "{answer}");
        assert_eq!(answer["issues"].as_array().unwrap().len(), usize::from(all));
        if all {
            assert_eq!(answer["issues"][0]["status"], "solved");
        }
    }
}

#[test]
fn radicle_short_issue_ids_require_exactly_one_match() {
    for (listing, expected) in [
        (format!("{ISSUE}\n"), 0),
        (String::new(), 1),
        (
            format!("{ISSUE}\n47b6000000000000000000000000000000000000\n"),
            1,
        ),
    ] {
        let mut w = World::new(false);
        rad_context(&mut w, RID, "weforge-commons", DID);
        w.rad_list(RID, &listing);
        w.rad_show(RID, ISSUE, &rad_object().to_string(), "", 0);
        let (status, answer) = w.exec(&["issue", "47b6"]);
        assert_eq!(status, expected, "{answer}");
        if status == 0 {
            assert_eq!(answer["id"], ISSUE);
        }
    }
}

#[test]
fn radicle_rejects_unknown_or_missing_issue_status() {
    for state in [json!({"status":"future"}), json!({})] {
        let mut w = World::new(false);
        rad_context(&mut w, RID, "weforge-commons", DID);
        let mut issue = rad_object();
        issue["state"] = state;
        w.rad_show(RID, ISSUE, &issue.to_string(), "", 0);
        let (status, answer) = w.exec(&["issue", ISSUE]);
        assert_eq!(status, 1, "{answer}");
    }
}

#[test]
fn another_repositorys_issue_is_read_by_in_on_radicle() {
    let mut w = World::new(false);
    let other_rid = "rad:z2LuffJQq988nTwt4xePkdaD8kpYE";
    let other_delegate = "did:key:z6MkOtherDelegate";
    rad_context(&mut w, other_rid, "other-project", other_delegate);
    w.answer(
        "rad",
        &["inspect", RID, "--delegates"],
        &format!("{DID}\n"),
        "",
        0,
    );
    let mut issue = rad_object();
    issue["thread"]["comments"][ISSUE]["author"] = json!(other_delegate);
    w.rad_show(other_rid, ISSUE, &issue.to_string(), "", 0);
    let (status, answer) = w.exec(&["issue", ISSUE, "--in", other_rid]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["reference"], format!("other-project issue {ISSUE}"));
    assert_eq!(answer["counts"], true);
}

// The loop's acts: `open-issue`, `take-up-issue` and `close-issue`.

const OTHER: &str = "octo-owner/other";
const OTHER_RID: &str = "rad:z2LuffJQq988nTwt4xePkdaD8kpYE";
const PATCH: &str = "1111111111111111111111111111111111111111";
const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const MERGED: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const TITLE: &str = "A request";
const BODY: &str = "- what must change\n";
const REASON: &str = "It is answered in the guide.\n";
const SLUG: &str = "a-slug";
/// The node that is a Radicle repository's home.
const SEED: &str = "z6MkusZXALaFL46hkVKbJEXNV3VHz3yd2qNBdD6t6rt8RHo2";

#[derive(Clone, Copy, Debug)]
enum Act {
    Open,
    TakeUp,
    Solve,
    Answer,
}
const ACTS: [Act; 4] = [Act::Open, Act::TakeUp, Act::Solve, Act::Answer];

/// One write the program makes at a forge.
#[derive(Clone, Debug)]
enum Write {
    Open,
    Comment(String),
    Label,
    End(bool),
    Announce,
}

/// What a forge holds of one issue.
#[derive(Clone, Debug)]
struct Thread {
    status: &'static str,
    /// Each comment's text, and whether the factory wrote it.
    comments: Vec<(String, bool)>,
    labels: Vec<String>,
}

impl Thread {
    fn open() -> Self {
        Thread {
            status: "open",
            comments: Vec::new(),
            labels: Vec::new(),
        }
    }
    fn apply(&mut self, write: &Write) {
        match write {
            Write::Comment(text) => self.comments.push((text.trim().into(), true)),
            Write::Label => self.labels.push(SLUG.into()),
            Write::End(solved) => self.status = if *solved { "solved" } else { "closed" },
            Write::Open | Write::Announce => {}
        }
    }
}

fn taken(slug: &str) -> String {
    format!("Taken up as `{slug}`; it closes when the work lands.")
}

/// A world on one forge, acting on the checkout's repository or, with
/// `other`, on a second one named by `--in`.
#[derive(Clone, Copy, Debug)]
struct Place {
    github: bool,
    other: bool,
}

const PLACES: [Place; 4] = [
    Place {
        github: true,
        other: false,
    },
    Place {
        github: true,
        other: true,
    },
    Place {
        github: false,
        other: false,
    },
    Place {
        github: false,
        other: true,
    },
];

impl Place {
    fn api(self) -> String {
        if self.other {
            format!("repos/{OTHER}")
        } else {
            REPO.into()
        }
    }
    fn rid(self) -> &'static str {
        if self.other { OTHER_RID } else { RID }
    }
    fn id(self) -> &'static str {
        if self.github { "7" } else { ISSUE }
    }
    fn reference(self) -> String {
        match (self.github, self.other) {
            (true, false) => "octo-owner/scratch#7".into(),
            (true, true) => format!("{OTHER}#7"),
            (false, _) => format!("project issue {ISSUE}"),
        }
    }
    fn resolved(self) -> String {
        let (proposal, commit) = match (self.github, self.other) {
            (true, false) => ("#4".to_string(), MERGED.to_string()),
            (true, true) => (
                "octo-owner/scratch#4".into(),
                format!("octo-owner/scratch@{MERGED}"),
            ),
            (false, _) => (format!("patch {PATCH}"), MERGED.into()),
        };
        format!("Resolved as `{SLUG}` by {proposal}, merged as {commit}.")
    }
    fn args(self, act: Act) -> Vec<String> {
        let proposal = if self.github { "4" } else { PATCH };
        let mut args: Vec<&str> = match act {
            Act::Open => vec!["open-issue", "--title", TITLE, "--body-file", "body"],
            Act::TakeUp => vec!["take-up-issue", self.id(), "--slug", SLUG],
            Act::Solve => vec![
                "close-issue",
                self.id(),
                "--solved",
                "--slug",
                SLUG,
                "--proposal",
                proposal,
            ],
            Act::Answer => vec![
                "close-issue",
                self.id(),
                "--answered",
                "--body-file",
                "reason",
            ],
        };
        if self.other {
            args.extend(["--in", if self.github { OTHER } else { OTHER_RID }]);
        }
        args.into_iter().map(String::from).collect()
    }
    /// The writes one run of `act` makes on an open, untouched issue.
    fn writes(self, act: Act) -> Vec<Write> {
        let mut writes = match act {
            Act::Open => vec![Write::Open],
            Act::TakeUp => vec![Write::Comment(taken(SLUG)), Write::Label],
            Act::Solve => vec![Write::Comment(self.resolved()), Write::End(true)],
            Act::Answer => vec![Write::Comment(REASON.into()), Write::End(false)],
        };
        writes.push(Write::Announce);
        writes.retain(|write| self.command(write).is_some());
        writes
    }
    /// The call that makes `write`, or none where the forge needs none.
    fn command(self, write: &Write) -> Option<(&'static str, Vec<String>)> {
        let strings = |args: &[&str]| args.iter().map(|arg| arg.to_string()).collect();
        if self.github {
            let issues = format!("{}/issues", self.api());
            let one = format!("{issues}/7");
            let args: Vec<String> = match write {
                Write::Open => strings(&[
                    "api",
                    "-X",
                    "POST",
                    &issues,
                    "-f",
                    &format!("title={TITLE}"),
                    "-f",
                    &format!("body={BODY}"),
                ]),
                Write::Comment(text) => strings(&[
                    "api",
                    "-X",
                    "POST",
                    &format!("{one}/comments"),
                    "-f",
                    &format!("body={text}"),
                ]),
                Write::End(solved) => strings(&[
                    "api",
                    "-X",
                    "PATCH",
                    &one,
                    "-f",
                    "state=closed",
                    "-f",
                    if *solved {
                        "state_reason=completed"
                    } else {
                        "state_reason=not_planned"
                    },
                ]),
                Write::Label | Write::Announce => return None,
            };
            return Some(("gh", args));
        }
        let rid = self.rid();
        let args: Vec<String> = match write {
            Write::Open => strings(&[
                "issue",
                "open",
                "--repo",
                rid,
                &format!("--title={TITLE}"),
                &format!("--description={BODY}"),
                "--no-announce",
            ]),
            Write::Comment(text) => strings(&[
                "issue",
                "comment",
                ISSUE,
                "--repo",
                rid,
                &format!("--message={text}"),
                "--no-announce",
            ]),
            Write::Label => strings(&[
                "issue",
                "label",
                ISSUE,
                "--repo",
                rid,
                "--add",
                SLUG,
                "--no-announce",
            ]),
            Write::End(solved) => strings(&[
                "issue",
                "state",
                ISSUE,
                "--repo",
                rid,
                if *solved { "--solved" } else { "--closed" },
                "--no-announce",
            ]),
            Write::Announce => {
                // The checkout's repository is private and the other is public.
                let replicas = if self.other { "1000" } else { "1" };
                let asked = ["--announce", "--replicas", replicas, "--timeout", "30s"];
                self.naming(&["sync"], &asked)
            }
        };
        Some(("rad", args))
    }

    /// `before` and `after`, with the repository between them where it is not
    /// the checkout's, which `rad` takes unnamed.
    fn naming(self, before: &[&str], after: &[&str]) -> Vec<String> {
        let other = self.other.then(|| self.rid());
        let words = before.iter().copied().chain(other);
        words
            .chain(after.iter().copied())
            .map(str::to_string)
            .collect()
    }

    /// A world whose forge holds `thread` as issue 7, by a person, and no
    /// other; with no thread, it holds none.
    fn world(self, thread: Option<&Thread>) -> World {
        self.world_by(thread, false)
    }

    fn world_by(self, thread: Option<&Thread>, factory: bool) -> World {
        let mut w = World::new(self.github);
        fs::write(w.repo.join("body"), BODY).unwrap();
        fs::write(w.repo.join("reason"), REASON).unwrap();
        // Each reading is answered more often than one run asks for it.
        for _ in 0..3 {
            if self.github {
                self.github_holds(&mut w, thread, factory);
            } else {
                self.radicle_holds(&mut w, thread, factory);
            }
        }
        w
    }

    fn github_holds(self, w: &mut World, thread: Option<&Thread>, factory: bool) {
        let path = self.api();
        w.pages(
            "installation/repositories",
            &json!([{"repositories":[
                {"full_name":"octo-owner/scratch"}, {"full_name": OTHER}]}]),
        );
        w.api(
            &format!("{path}/collaborators/reporter/permission"),
            &json!({"permission":"write"}),
        );
        let bot = json!({"login":"octo-owner-weforge[bot]","id":990001,"type":"Bot"});
        let person = json!({"login":"reporter","id":20,"type":"User"});
        let mut listed = Vec::new();
        if let Some(thread) = thread {
            let mut issue = gh_issue(7, "reporter", 20);
            if factory {
                issue["user"] = bot.clone();
            }
            issue["title"] = json!(TITLE);
            issue["state"] = json!(if thread.status == "open" {
                "open"
            } else {
                "closed"
            });
            issue["state_reason"] = match thread.status {
                "solved" => json!("completed"),
                "closed" => json!("not_planned"),
                _ => json!(null),
            };
            w.api(&format!("{path}/issues/7"), &issue);
            let comments: Vec<_> = thread
                .comments
                .iter()
                .enumerate()
                .map(|(n, (text, ours))| {
                    json!({"id": n + 1, "body": text, "created_at": "2026-01-02T00:00:00Z",
                        "user": if *ours { &bot } else { &person }})
                })
                .collect();
            w.pages(
                &format!("{path}/issues/7/comments?per_page=100"),
                &json!([comments]),
            );
            if thread.status == "open" {
                listed.push(issue);
            }
        }
        w.pages(
            &format!("{path}/issues?state=open&per_page=100"),
            &json!([listed]),
        );
    }

    fn radicle_holds(self, w: &mut World, thread: Option<&Thread>, factory: bool) {
        let rid = self.rid();
        rad_context(w, rid, "project", "did:key:z6MkDelegate");
        // What says where the repository's home is.
        let nid = DID.strip_prefix("did:key:").unwrap();
        let url = format!("rad://z4AwmzGV2fgzyck7sCvy8cwNqeJpY/{nid}\n");
        w.answer(
            "git",
            &["config", "--get", "remote.rad.pushurl"],
            &url,
            "",
            0,
        );
        let visibility = if self.other {
            let seeds = format!("{SEED}@seed.example:8776\n");
            w.answer("rad", &["config", "get", "preferredSeeds"], &seeds, "", 0);
            json!({"type": "public"})
        } else {
            json!({"type": "private", "allow": [format!("did:key:{SEED}")]})
        };
        let identity = json!({"delegates": [DID], "visibility": visibility}).to_string();
        let inspect = self.naming(&["inspect"], &["--identity"]);
        let inspect: Vec<&str> = inspect.iter().map(String::as_str).collect();
        w.answer("rad", &inspect, &identity, "", 0);
        let Some(thread) = thread else {
            w.rad_list(rid, "");
            return;
        };
        w.rad_list(rid, &format!("{ISSUE}\n"));
        let entry = |ours: bool, text: &str| {
            let author = if ours { DID } else { "did:key:z6MkReporter" };
            json!({"author": author, "body": text,
                "edits": [{"body": text, "timestamp": 1_797_501_383_000_u64}]})
        };
        let mut comments = serde_json::Map::new();
        comments.insert(ISSUE.into(), entry(factory, "What must change."));
        let mut timeline = vec![ISSUE.to_string()];
        for (n, (text, ours)) in thread.comments.iter().enumerate() {
            let id = format!("{:040x}", n + 1);
            comments.insert(id.clone(), entry(*ours, text));
            timeline.push(id);
        }
        let state = match thread.status {
            "open" => json!({"status":"open"}),
            "solved" => json!({"status":"closed","reason":"solved"}),
            _ => json!({"status":"closed","reason":"other"}),
        };
        let issue = json!({"title": TITLE, "state": state, "labels": thread.labels,
            "thread": {"comments": comments, "timeline": timeline}});
        w.rad_show(rid, ISSUE, &issue.to_string(), "", 0);
    }
}

impl World {
    /// Answer the reading of proposal 4, or of the patch, as merged or open.
    fn proposal(&mut self, github: bool, merged: bool) {
        if !github {
            let revision = json!({"base": HEAD, "oid": HEAD, "description": "A change.",
                "author": {"id": DID}});
            let state = if merged {
                json!({"status":"merged","commit":MERGED,"revision":PATCH})
            } else {
                json!({"status":"open"})
            };
            let patch = json!({"title":"A change","author":{"id":DID},"state":state,
                "revisions":{PATCH: revision},"timeline":[PATCH]});
            self.answer("rad", &["inspect", "--rid"], &format!("{RID}\n"), "", 0);
            self.answer(
                "rad",
                &[
                    "cob",
                    "show",
                    "--repo",
                    RID,
                    "--type",
                    "xyz.radicle.patch",
                    "--object",
                    PATCH,
                ],
                &patch.to_string(),
                "",
                0,
            );
            self.answer("rad", &["self", "--did"], &format!("{DID}\n"), "", 0);
            return;
        }
        let pull = json!({"number":4,"state": if merged { "closed" } else { "open" },
            "merged": merged, "title":"A change", "body":"A change.", "user":{"id":990001},
            "head":{"sha":HEAD,"ref":"topic","repo":{"full_name":"octo-owner/scratch"}},
            "base":{"ref":"main"}, "merge_commit_sha": merged.then_some(MERGED),
            "updated_at":"2026-11-12T00:00:00Z"});
        self.answer(
            "gh",
            &["api", "-X", "GET", &format!("{REPO}/pulls/4"), "--include"],
            &format!("HTTP/2.0 200 OK\r\nDate: Thu, 12 Nov 2026 00:10:00 GMT\r\n\r\n{pull}"),
            "",
            0,
        );
        self.api(REPO, &json!({"default_branch":"main"}));
        self.answer(
            "git",
            &[
                "config",
                "--show-scope",
                "--name-only",
                "--get-regexp",
                r"^(url|http|credential)\.|^core\.askpass$",
            ],
            "",
            "",
            1,
        );
        self.answer(
            "git",
            &[
                "-c",
                "credential.helper=",
                "-c",
                "credential.helper=!gh auth git-credential",
                "-c",
                "core.askPass=",
                "-c",
                "protocol.allow=never",
                "-c",
                "protocol.https.allow=always",
                "-c",
                "http.extraHeader=",
                "-c",
                "core.hooksPath=/dev/null",
                "fetch",
                "--no-tags",
                "https://github.com/octo-owner/scratch.git",
                "refs/heads/main:refs/weforge/default-branch/main",
            ],
            "",
            "",
            0,
        );
        self.answer(
            "git",
            &[
                "rev-parse",
                "--verify",
                "refs/weforge/default-branch/main^{commit}",
            ],
            &format!("{HEAD}\n"),
            "",
            0,
        );
        self.answer(
            "git",
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{HEAD}^{{commit}}"),
            ],
            &format!("{HEAD}\n"),
            "",
            0,
        );
        let other = if merged {
            format!("{MERGED}^1")
        } else {
            HEAD.to_string()
        };
        self.answer(
            "git",
            &["merge-base", HEAD, &other],
            &format!("{HEAD}\n"),
            "",
            0,
        );
        self.pages(
            &format!("{REPO}/actions/runs?head_sha={HEAD}&per_page=100"),
            &json!([{"workflow_runs":[]}]),
        );
        self.pages(
            &format!("{REPO}/commits/{HEAD}/statuses?per_page=100"),
            &json!([[]]),
        );
        self.api(
            &format!("{REPO}/actions/workflows?per_page=1"),
            &json!({"total_count":0}),
        );
    }

    /// Answer `write` as the forge does when it takes it, or refuse it.
    fn takes(&mut self, place: Place, write: &Write, takes: bool) {
        let Some((tool, args)) = place.command(write) else {
            return;
        };
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        if matches!(write, Write::Announce) {
            // `rad sync` exits 0 also where the home took nothing: the status
            // alone says what arrived.
            let mark = if takes { "✓" } else { "✗" };
            self.answer(tool, &args, "", "", 0);
            let status = place.naming(&["sync", "-v", "status"], &[]);
            let status: Vec<&str> = status.iter().map(String::as_str).collect();
            let row = format!("│ {SEED}   seed   {mark}   7702726   1 hour ago   │\n");
            self.answer(tool, &status, &row, "", 0);
            return;
        }
        let out = match write {
            _ if !takes => String::new(),
            Write::Open if place.github => json!({"number":7}).to_string(),
            // As `rad` 1.10.3 prints a new issue.
            Write::Open => format!(
                "╭──────╮\n│ Title   {TITLE} │\n│ Issue   {ISSUE} │\n│ Author  scratch (you) │\n│ Status  open │\n╰──────╯\n"
            ),
            _ => "{}".into(),
        };
        let err = if takes { "" } else { "the forge said no" };
        self.answer(tool, &args, &out, err, i32::from(!takes));
    }

    fn act(&mut self, place: Place, act: Act) -> (i32, serde_json::Value) {
        let args = place.args(act);
        self.exec(&args.iter().map(String::as_str).collect::<Vec<_>>())
    }

    /// Every call that writes, in order.
    fn written(&self) -> Vec<(String, Vec<String>)> {
        self._h
            .calls()
            .iter()
            .filter_map(|call| {
                let tool = call["tool"].as_str()?.to_string();
                let argv: Vec<String> = serde_json::from_value(call["argv"].clone()).ok()?;
                let writes = match tool.as_str() {
                    "gh" => matches!(argv.get(2).map(String::as_str), Some("POST" | "PATCH")),
                    "rad" => argv[0] == "issue" || argv.iter().any(|arg| arg == "--announce"),
                    _ => false,
                };
                writes.then_some((tool, argv))
            })
            .collect()
    }
}

fn commands(place: Place, writes: &[Write]) -> Vec<(String, Vec<String>)> {
    writes
        .iter()
        .filter_map(|write| place.command(write))
        .map(|(tool, args)| (tool.to_string(), args))
        .collect()
}

/// Run `act` on an issue `thread` describes, every write being taken, and hold
/// it to `writes` and `answer`.
fn does(
    place: Place,
    act: Act,
    thread: Option<&Thread>,
    writes: &[Write],
    answer: (i32, serde_json::Value),
) {
    let mut w = place.world(thread);
    w.proposal(place.github, true);
    for write in writes {
        w.takes(place, write, true);
    }
    let got = w.act(place, act);
    assert_eq!(got, answer, "{place:?} {act:?} {thread:?}");
    assert_eq!(
        w.written(),
        commands(place, writes),
        "{place:?} {act:?} {thread:?}"
    );
}

fn done(place: Place, act: Act) -> (i32, serde_json::Value) {
    let answer = match act {
        Act::Open => {
            json!({"id": place.id(), "reference": place.reference(), "announced": true})
        }
        Act::TakeUp => json!({"announced": true}),
        Act::Solve => json!({"status": "solved", "announced": true}),
        Act::Answer => json!({"status": "closed", "announced": true}),
    };
    (0, answer)
}

fn exists(place: Place) -> (i32, serde_json::Value) {
    (3, json!({"refused": "exists", "id": place.id()}))
}

/// The thread an act starts from: none for `open-issue`.
fn untouched(act: Act) -> Option<Thread> {
    (!matches!(act, Act::Open)).then(Thread::open)
}

fn announcing(place: Place, writes: &[Write]) -> Vec<Write> {
    let mut writes = writes.to_vec();
    writes.push(Write::Announce);
    writes.retain(|write| place.command(write).is_some());
    writes
}

#[test]
fn each_act_writes_its_words_and_ends_as_it_says() {
    for place in PLACES {
        for act in ACTS {
            does(
                place,
                act,
                untouched(act).as_ref(),
                &place.writes(act),
                done(place, act),
            );
        }
    }
}

#[test]
fn each_act_stopped_after_each_write_and_run_again_leaves_what_one_run_leaves() {
    for place in PLACES {
        for act in ACTS {
            let mut writes = place.writes(act);
            writes.retain(|write| !matches!(write, Write::Announce));
            let mut thread = untouched(act);
            for stop in 0..writes.len() {
                // A run whose write after the first `stop` of them fails.
                let mut w = place.world(untouched(act).as_ref());
                w.proposal(place.github, true);
                for write in &writes[..stop] {
                    w.takes(place, write, true);
                }
                w.takes(place, &writes[stop], false);
                let (status, answer) = w.act(place, act);
                assert_eq!(status, 1, "{place:?} {act:?} {stop}: {answer}");
                assert_eq!(w.written(), commands(place, &writes[..=stop]));

                // Run again on what that left, then once more on the whole.
                let again = announcing(place, &writes[stop..]);
                does(place, act, thread.as_ref(), &again, done(place, act));
                match thread.as_mut() {
                    Some(thread) => thread.apply(&writes[stop]),
                    None => thread = Some(Thread::open()),
                }
            }
            let nothing = announcing(place, &[]);
            if matches!(act, Act::Open) {
                let mut w = place.world_by(thread.as_ref(), true);
                w.takes(place, &Write::Announce, true);
                assert_eq!(w.act(place, act), exists(place));
                assert_eq!(w.written(), commands(place, &nothing));
            } else {
                does(place, act, thread.as_ref(), &nothing, done(place, act));
            }
        }
    }
}

#[test]
fn a_merge_that_closed_the_issue_leaves_the_comment_alone_to_write() {
    for place in PLACES {
        let thread = Thread {
            status: "solved",
            ..Thread::open()
        };
        let writes = announcing(place, &[Write::Comment(place.resolved())]);
        does(
            place,
            Act::Solve,
            Some(&thread),
            &writes,
            done(place, Act::Solve),
        );
    }
}

#[test]
fn an_issue_closed_the_other_way_is_refused_and_nothing_is_written() {
    for place in PLACES {
        for (act, status) in [
            (Act::Solve, "closed"),
            (Act::Answer, "solved"),
            (Act::TakeUp, "closed"),
            (Act::TakeUp, "solved"),
        ] {
            let thread = Thread {
                status,
                ..Thread::open()
            };
            does(
                place,
                act,
                Some(&thread),
                &[],
                (3, json!({"refused": status})),
            );
        }
    }
}

#[test]
fn a_proposal_not_merged_closes_nothing() {
    for place in PLACES {
        let mut w = place.world(Some(&Thread::open()));
        w.proposal(place.github, false);
        assert_eq!(
            w.act(place, Act::Solve),
            (3, json!({"refused": "not-merged"})),
            "{place:?}"
        );
        assert!(w.written().is_empty(), "{place:?}");
    }
}

#[test]
fn an_issue_another_change_took_up_is_taken_up_too() {
    for place in PLACES {
        let with = |comments: &[(&str, bool)]| Thread {
            comments: comments
                .iter()
                .map(|(slug, ours)| (taken(slug), *ours))
                .collect(),
            labels: vec![SLUG.into()],
            ..Thread::open()
        };
        let said = announcing(place, &[Write::Comment(taken(SLUG))]);
        let nothing = announcing(place, &[]);
        for (comments, writes) in [
            (&[("other", true)][..], &said),
            (&[("other", true), (SLUG, true)][..], &nothing),
            // Taken back by the first: said once more, and no oftener.
            (&[(SLUG, true), ("other", true)][..], &said),
            (&[(SLUG, true), ("other", true), (SLUG, true)][..], &nothing),
            // A person's words take nothing up.
            (&[(SLUG, false)][..], &said),
        ] {
            let thread = with(comments);
            does(
                place,
                Act::TakeUp,
                Some(&thread),
                writes,
                done(place, Act::TakeUp),
            );
        }
    }
}

#[test]
fn an_open_issue_of_the_same_title_by_the_factory_is_refused_exists() {
    for place in PLACES {
        let mut w = place.world_by(Some(&Thread::open()), true);
        w.takes(place, &Write::Announce, true);
        assert_eq!(w.act(place, Act::Open), exists(place), "{place:?}");
        assert_eq!(w.written(), commands(place, &announcing(place, &[])));

        // A person's issue of that title is no run of the factory's.
        let writes = place.writes(Act::Open);
        does(
            place,
            Act::Open,
            Some(&Thread::open()),
            &writes,
            done(place, Act::Open),
        );
    }
}

#[test]
fn an_issue_of_another_repository_names_the_proposal_in_full() {
    for github in [true, false] {
        let place = Place {
            github,
            other: true,
        };
        let words = place.resolved();
        assert_eq!(words.contains("octo-owner/scratch#4"), github);
        does(
            place,
            Act::Solve,
            Some(&Thread::open()),
            &place.writes(Act::Solve),
            done(place, Act::Solve),
        );
    }
}

#[test]
fn an_issue_of_another_repository_counts_its_author_there() {
    let mut w = World::new(false);
    rad_context(&mut w, OTHER_RID, "other-project", "did:key:z6MkTheirs");
    w.answer(
        "rad",
        &["inspect", RID, "--delegates"],
        "did:key:z6MkReporter\n",
        "",
        0,
    );
    let mut issue = rad_object();
    issue["thread"]["comments"][ISSUE]["author"] = json!("z6MkReporter");
    w.rad_show(OTHER_RID, ISSUE, &issue.to_string(), "", 0);
    let (status, answer) = w.exec(&["issue", ISSUE, "--in", OTHER_RID]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["counts"], false);

    let mut w = World::new(true);
    let path = format!("repos/{OTHER}");
    w.api(&format!("{path}/issues/5"), &gh_issue(5, "reporter", 20));
    w.api(
        &format!("{path}/collaborators/reporter/permission"),
        &json!({"permission":"none"}),
    );
    w.api(
        &format!("{REPO}/collaborators/reporter/permission"),
        &json!({"permission":"admin"}),
    );
    w.pages(
        &format!("{path}/issues/5/comments?per_page=100"),
        &json!([[]]),
    );
    let (status, answer) = w.exec(&["issue", "5", "--in", OTHER]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["counts"], false);
}

#[test]
fn outside_the_installation_nothing_is_written() {
    let place = Place {
        github: true,
        other: true,
    };
    for act in ACTS {
        let mut w = World::new(true);
        fs::write(w.repo.join("body"), BODY).unwrap();
        fs::write(w.repo.join("reason"), REASON).unwrap();
        w.pages(
            "installation/repositories",
            &json!([{"repositories":[{"full_name":"octo-owner/scratch"}]}]),
        );
        assert_eq!(
            w.act(place, act),
            (
                3,
                json!({"refused": "not-installed", "message":
                    "octo-owner/other is not in the App's installation; add it in the App's settings"})
            ),
            "{act:?}"
        );
        let calls: Vec<_> =
            w._h.calls()
                .iter()
                .map(|call| json!([call["tool"], call["argv"]]))
                .collect();
        assert_eq!(
            calls,
            [
                json!(["git", ["config", "--get", "remote.origin.url"]]),
                json!([
                    "gh",
                    [
                        "api",
                        "-X",
                        "GET",
                        "installation/repositories",
                        "--paginate",
                        "--slurp"
                    ]
                ]),
            ],
            "{act:?}"
        );
    }
}

#[test]
fn a_slug_is_checked() {
    for place in PLACES {
        for slug in ["", "A-slug", "a_slug", "a--slug", "-a", "a-", "a slug"] {
            for act in [Act::TakeUp, Act::Solve] {
                let mut args = place.args(act);
                let at = args.iter().position(|arg| arg == "--slug").unwrap();
                // Given as one word, so that `-a` is read as the value.
                args.splice(at..=at + 1, [format!("--slug={slug}")]);
                let mut w = place.world(Some(&Thread::open()));
                w.proposal(place.github, true);
                let (status, answer) = w.exec(&args.iter().map(String::as_str).collect::<Vec<_>>());
                assert_eq!(status, 1, "{slug:?}: {answer}");
                assert!(
                    answer["error"].as_str().unwrap().contains("slug"),
                    "{answer}"
                );
                assert!(w.written().is_empty());
            }
        }
    }
}

#[test]
fn close_issue_takes_one_of_its_two_forms_and_an_answer_says_something() {
    for github in [true, false] {
        for args in [
            &["close-issue", "7"][..],
            &["close-issue", "7", "--solved", "--slug", SLUG],
            &["close-issue", "7", "--solved", "--proposal", "4"],
            &[
                "close-issue",
                "7",
                "--solved",
                "--slug",
                SLUG,
                "--proposal",
                "4",
                "--body-file",
                "reason",
            ],
            &["close-issue", "7", "--answered"],
            &[
                "close-issue",
                "7",
                "--answered",
                "--body-file",
                "reason",
                "--slug",
                SLUG,
            ],
            &[
                "close-issue",
                "7",
                "--answered",
                "--body-file",
                "reason",
                "--proposal",
                "4",
            ],
            &[
                "close-issue",
                "7",
                "--solved",
                "--answered",
                "--body-file",
                "reason",
            ],
            &["close-issue", "7", "--answered", "--body-file", "blank"],
            &["open-issue", "--title", "two\nlines", "--body-file", "body"],
            &["open-issue", "--title", " ", "--body-file", "body"],
        ] {
            let mut w = World::new(github);
            fs::write(w.repo.join("body"), BODY).unwrap();
            fs::write(w.repo.join("reason"), REASON).unwrap();
            fs::write(w.repo.join("blank"), " \n").unwrap();
            let (status, answer) = w.exec(args);
            assert_eq!(status, 1, "{args:?}: {answer}");
            let said = answer["error"].as_str().unwrap();
            assert!(!said.contains("unrecognized subcommand"), "{said}");
            assert!(w.written().is_empty(), "{args:?}");
        }
    }
}

#[test]
fn a_failed_announcement_is_said_and_made_again_on_a_rerun() {
    for other in [false, true] {
        let place = Place {
            github: false,
            other,
        };
        let thread = Thread {
            comments: vec![(taken(SLUG), true)],
            labels: vec![SLUG.into()],
            ..Thread::open()
        };
        let mut w = place.world(Some(&thread));
        w.takes(place, &Write::Announce, false);
        assert_eq!(
            w.act(place, Act::TakeUp),
            (0, json!({"announced": false})),
            "{place:?}"
        );
        does(
            place,
            Act::TakeUp,
            Some(&thread),
            &[Write::Announce],
            done(place, Act::TakeUp),
        );
    }
}

/// Point `w` at a sender that answers one call with `answer`, and give the
/// thread that returns the line it was asked.
fn sender(w: &mut World, dir: &Path, answer: serde_json::Value) -> JoinHandle<String> {
    let listener = UnixListener::bind(dir.join("socket")).unwrap();
    let file = dir.join("sender");
    fs::write(&file, format!("{}\n", dir.display())).unwrap();
    w.env
        .insert("WEFORGE_GITHUB_SEND".into(), file.display().to_string());
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut line = String::new();
        BufReader::new(&stream).read_line(&mut line).unwrap();
        writeln!(stream, "{answer}").unwrap();
        line
    })
}

/// On a machine with a sender, a write names to it the repository written,
/// which `--in` may make another than the checkout's.
#[test]
fn a_write_in_another_repository_names_it_to_the_sender() {
    let place = Place {
        github: true,
        other: true,
    };
    let mut w = place.world(None);
    let dir = tempfile::tempdir().unwrap();
    let answer = json!({"status":0,"stdout":"{\"number\":7}","stderr":""});
    let sender = sender(&mut w, dir.path(), answer);
    assert_eq!(w.act(place, Act::Open), done(place, Act::Open));
    assert!(w.written().is_empty());
    let asked: serde_json::Value = serde_json::from_str(&sender.join().unwrap()).unwrap();
    assert_eq!(asked["call"]["repository"], OTHER);
    assert_eq!(asked["call"]["path"], format!("repos/{OTHER}/issues"));
}

/// A sender's failure is explained by the installation of the repository
/// written, not of the checkout's.
#[test]
fn a_senders_failure_is_judged_by_the_repository_written() {
    let place = Place {
        github: true,
        other: true,
    };
    let mut w = World::new(true);
    fs::write(w.repo.join("body"), BODY).unwrap();
    // The installation is read before the act and again after the failure.
    for _ in 0..2 {
        w.pages(
            "installation/repositories",
            &json!([{"repositories":[{"full_name": OTHER}]}]),
        );
    }
    w.pages(
        &format!("{}/issues?state=open&per_page=100", place.api()),
        &json!([[]]),
    );
    let dir = tempfile::tempdir().unwrap();
    let sender = sender(&mut w, dir.path(), json!({"error": "no check"}));
    let (status, answer) = w.act(place, Act::Open);
    sender.join().unwrap();
    assert_eq!(status, 1, "{answer}");
    assert!(
        answer["error"].as_str().unwrap().ends_with(": no check"),
        "{answer}"
    );
}

#[test]
fn an_owner_named_repos_keeps_its_name() {
    let mut w = World::new(true);
    w.pages(
        "installation/repositories",
        &json!([{"repositories":[{"full_name": "repos/project"}]}]),
    );
    w.pages(
        "repos/repos/project/issues?state=open&per_page=100",
        &json!([[]]),
    );
    w.answer(
        "gh",
        &[
            "api",
            "-X",
            "POST",
            "repos/repos/project/issues",
            "-f",
            &format!("title={TITLE}"),
            "-f",
            &format!("body={BODY}"),
        ],
        "{\"number\":7}",
        "",
        0,
    );
    fs::write(w.repo.join("body"), BODY).unwrap();
    let answer = w.exec(&[
        "open-issue",
        "--title",
        TITLE,
        "--body-file",
        "body",
        "--in",
        "repos/project",
    ]);
    assert_eq!(
        answer,
        (
            0,
            json!({"id": "7", "reference": "repos/project#7", "announced": true})
        )
    );
}
