//! Issue contract tests; the adapter harnesses also exercise the CLI.
mod support;
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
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
fn the_newest_take_up_by_the_factory_is_read_and_a_quoted_one_is_not() {
    let issue = Issue {
        id: "1".into(),
        reference: "a/b#1".into(),
        title: "test".into(),
        author: "owner".into(),
        factory: false,
        counts: true,
        at: json!(1),
        text: String::new(),
        status: "open".into(),
        labels: vec![],
        comments: vec![
            comment("Taken up as `first`; it closes when the work lands.", true),
            comment(
                "Taken up as `stranger`; it closes when the work lands.",
                false,
            ),
            comment(
                "> Taken up as `quoted`; it closes when the work lands.",
                true,
            ),
            comment(
                "Taken up as `last-work`; it closes when the work lands.",
                true,
            ),
        ],
    };
    assert_eq!(taken_up(&issue).as_deref(), Some("last-work"));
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
    w.api(&format!("{path}/issues/5"), &gh_issue(5, "bot", 990001));
    w.pages(
        &format!("{path}/issues/5/comments?per_page=100"),
        &json!([[]]),
    );
    let (status, answer) = w.exec(&["issue", "5", "--in", "other/project"]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["reference"], "other/project#5");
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
fn rad_context(w: &mut World) {
    w.answer("rad", &["inspect", "--rid"], &format!("{RID}\n"), "", 0);
    w.answer(
        "rad",
        &["inspect", RID, "--payload"],
        &json!({"xyz.radicle.project":{"name":"weforge-commons"}}).to_string(),
        "",
        0,
    );
    w.answer("rad", &["self", "--did"], &format!("{DID}\n"), "", 0);
    w.answer(
        "rad",
        &["inspect", RID, "--delegates"],
        &format!("{DID}\n"),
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
    rad_context(&mut w);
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
    rad_context(&mut w);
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
fn github_recognizes_only_the_factorys_unquoted_take_up() {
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
    w.answer("rad", &["inspect", "--rid"], &format!("{RID}\n"), "", 0);
    w.answer(
        "rad",
        &["inspect", RID, "--payload"],
        &json!({"xyz.radicle.project":{"name":"weforge-commons"}}).to_string(),
        "",
        0,
    );
    w.answer("rad", &["self", "--did"], &format!("{DID}\n"), "", 0);
    w.answer(
        "rad",
        &["inspect", RID, "--delegates"],
        &format!("{delegate}\n"),
        "",
        0,
    );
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
        rad_context(&mut w);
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
    rad_context(&mut rad);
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
        rad_context(&mut w);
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
        rad_context(&mut w);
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
        rad_context(&mut w);
        let mut issue = rad_object();
        issue["state"] = state;
        w.answer(
            "rad",
            &[
                "cob",
                "show",
                "--repo",
                RID,
                "--type",
                "xyz.radicle.issue",
                "--object",
                ISSUE,
            ],
            &issue.to_string(),
            "",
            0,
        );
        let (status, answer) = w.exec(&["issue", ISSUE]);
        assert_eq!(status, 1, "{answer}");
    }
}

#[test]
fn another_repositorys_issue_is_read_by_in_on_radicle() {
    let mut w = World::new(false);
    rad_context(&mut w);
    let other_rid = "rad:z2LuffJQq988nTwt4xePkdaD8kpYE";
    w.answer(
        "rad",
        &["inspect", other_rid, "--payload"],
        &json!({"xyz.radicle.project":{"name":"other-project"}}).to_string(),
        "",
        0,
    );
    w.answer(
        "rad",
        &["inspect", other_rid, "--delegates"],
        &format!("{DID}\n"),
        "",
        0,
    );
    w.rad_show(other_rid, ISSUE, &rad_object().to_string(), "", 0);
    let (status, answer) = w.exec(&["issue", ISSUE, "--in", other_rid]);
    assert_eq!(status, 0, "{answer}");
    assert_eq!(answer["reference"], format!("other-project issue {ISSUE}"));
}
