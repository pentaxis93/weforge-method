//! External harness state follows a city's paths through a reversible journal.

use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};

use tempfile::tempdir;
use weforge_method::city_move::{
    apply,
    journal::{HarnessKind, Journal},
    plan::{CityFacts, RewriteKind},
};

#[test]
fn claude_project_directories_follow_both_roots_and_return_without_copying() {
    let fixture = tempdir().unwrap();
    let home = fixture.path().join("home");
    let projects = home.join(".claude/projects");
    let city = fixture.path().join("cities/alder.v1");
    let worktrees = fixture.path().join("worktrees/alder.v1");
    let next_city = city.with_file_name("cedar");
    let next_worktrees = worktrees.with_file_name("cedar");
    let key = |path: &std::path::Path| path.to_str().unwrap().replace(['/', '.'], "-");
    fs::create_dir_all(city.join(".gc")).unwrap();
    fs::create_dir_all(&worktrees).unwrap();
    symlink(&worktrees, city.join(".gc/worktrees")).unwrap();
    fs::write(city.join(".gc/site.toml"), "workspace_name = 'alder.v1'\n").unwrap();

    // Invented observations isolate this test from Git, processes and live state.
    let moves: Vec<_> = [(&city, &next_city), (&worktrees, &next_worktrees)]
        .into_iter()
        .flat_map(|(old, new)| {
            ["", "-rig-hand"].map(|suffix| {
                (
                    projects.join(format!("{}{suffix}", key(old))),
                    projects.join(format!("{}{suffix}", key(new))),
                )
            })
        })
        .collect();
    let untouched = [
        projects.join(format!("{}extra", key(&city))),
        projects.join(format!("scratchpad-{}-session", key(&city))),
        projects.join(format!("{}extra", key(&worktrees))),
        projects.join(format!("scratchpad-{}-session", key(&worktrees))),
        projects.join("unrelated-project"),
    ];
    let mut originals = Vec::new();
    for path in moves.iter().map(|(from, _)| from).chain(untouched.iter()) {
        fs::create_dir_all(path.join("memory")).unwrap();
        let contents = format!(
            "fixture memory for {}\n",
            path.file_name().unwrap().display()
        );
        fs::write(path.join("memory/kept.md"), &contents).unwrap();
        originals.push((path.clone(), fs::metadata(path).unwrap().ino(), contents));
    }
    let facts = CityFacts {
        city: city.clone(),
        worktrees: Some(worktrees),
        current_branch: "main".into(),
        default_branch: "main".into(),
        harness_moves: moves.clone(),
        ..Default::default()
    };
    let journal_path = fixture.path().join("state/city-move.json");
    let mut journal = apply::prepare(&facts, "cedar", "fixture-head").unwrap();
    for (path, _, contents) in &originals {
        assert_eq!(
            fs::read_to_string(path.join("memory/kept.md")).unwrap(),
            *contents
        );
    }
    assert!(moves.iter().all(|(_, to)| !to.exists()));

    interrupted_forward(&mut journal, &journal_path);
    for (path, inode, contents) in &originals {
        let moved = moves.iter().find(|(from, _)| from == path);
        let current = moved.map_or(path, |(_, to)| to);
        if moved.is_some() {
            assert!(
                !path.exists(),
                "owned Claude directory remains at its old key: {}",
                path.display()
            );
        }
        assert_eq!(fs::metadata(current).unwrap().ino(), *inode);
        assert_eq!(
            fs::read_to_string(current.join("memory/kept.md")).unwrap(),
            *contents
        );
    }

    let mut journal = Journal::load(&journal_path).unwrap();
    interrupted_backward(&mut journal, &journal_path);
    for (path, inode, contents) in &originals {
        assert_eq!(fs::metadata(path).unwrap().ino(), *inode);
        assert_eq!(
            fs::read_to_string(path.join("memory/kept.md")).unwrap(),
            *contents
        );
    }
    assert!(moves.iter().all(|(_, to)| !to.exists()));
}

#[test]
fn a_claude_destination_created_after_observation_refuses_before_any_move() {
    let fixture = tempdir().unwrap();
    let city = fixture.path().join("cities/alder");
    fs::create_dir_all(city.join(".gc")).unwrap();
    fs::write(city.join(".gc/site.toml"), "workspace_name = 'alder'\n").unwrap();
    let projects = fixture.path().join("home/.claude/projects");
    let key = |path: &std::path::Path| path.to_str().unwrap().replace(['/', '.'], "-");
    let from = projects.join(key(&city));
    let to = projects.join(key(&city.with_file_name("cedar")));
    fs::create_dir_all(&from).unwrap();
    let facts = CityFacts {
        city: city.clone(),
        current_branch: "main".into(),
        default_branch: "main".into(),
        harness_moves: vec![(from.clone(), to.clone())],
        ..Default::default()
    };
    // The collector saw an absent destination; another writer has since made it.
    fs::create_dir_all(&to).unwrap();
    fs::write(to.join("keep"), "another project's state").unwrap();

    let result = apply::prepare(&facts, "cedar", "fixture-head");
    assert!(
        result.is_err(),
        "preparation accepted an occupied harness key"
    );
    assert!(from.is_dir());
    assert!(city.is_dir());
    assert!(!city.with_file_name("cedar").exists());
    assert_eq!(
        fs::read_to_string(to.join("keep")).unwrap(),
        "another project's state"
    );
}

fn state_fixture() -> (tempfile::TempDir, CityFacts) {
    let root = tempdir().unwrap();
    let city = root.path().join("cities/alder");
    fs::create_dir_all(city.join(".gc")).unwrap();
    fs::write(city.join(".gc/site.toml"), "workspace_name = 'alder'\n").unwrap();
    let facts = CityFacts {
        city,
        current_branch: "main".into(),
        default_branch: "main".into(),
        ..Default::default()
    };
    (root, facts)
}

#[test]
fn claude_project_keys_preserve_values_and_other_writers_across_resume_and_inverse() {
    let (root, mut facts) = state_fixture();
    let file = root.path().join("home/.claude.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let old = facts.city.to_str().unwrap().to_owned();
    let new = facts
        .city
        .with_file_name("cedar")
        .to_str()
        .unwrap()
        .to_owned();
    let value = serde_json::json!({"hasTrustDialogAccepted":true,"opaque":old});
    fs::write(&file, serde_json::json!({"projects":{old.clone():value.clone(),format!("{old}extra"):false},"other":1}).to_string()).unwrap();
    facts.rewrites.push((
        file.clone(),
        RewriteKind::Harness(HarnessKind::Claude),
        "projects path keys".into(),
    ));
    let mut journal = apply::prepare(&facts, "cedar", "fixture-head").unwrap();
    // A session outside the city publishes after preparation.
    let mut concurrent: serde_json::Value =
        serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    concurrent["other"] = 2.into();
    fs::write(&file, concurrent.to_string()).unwrap();
    let path = root.path().join("journal.json");
    interrupted_forward(&mut journal, &path);
    let current: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(
        current["projects"][&new], value,
        "Claude trust did not follow its project"
    );
    assert!(current["projects"].get(&old).is_none());
    assert_eq!(current["other"], 2);
    // Lost completion: the durable intent must recognize the already moved key.
    let last = journal.steps.len() - 1;
    journal.steps[last].state = weforge_method::city_move::journal::StepState::Started;
    journal.save(&path).unwrap();
    let mut journal = Journal::load(&path).unwrap();
    interrupted_forward(&mut journal, &path);
    interrupted_backward(&mut journal, &path);
    let restored: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(restored["projects"][&old], value);
    assert_eq!(restored["other"], 2);
}

#[test]
fn codex_path_table_keys_keep_all_other_bytes_and_return() {
    let (root, mut facts) = state_fixture();
    let file = root.path().join("home/.codex/config.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let old = facts.city.to_str().unwrap();
    let new = facts.city.with_file_name("cedar");
    let text = format!(
        "# kept verbatim\nmodel = 'fixture' # comment\n[projects.'{old}/hand'] # trust\ntrust_level = 'trusted'\n[hooks.state.\"{old}\"]\nhash = 'kept'\n[other]\npath = '{old}'\n"
    );
    fs::write(&file, &text).unwrap();
    facts.rewrites.push((
        file.clone(),
        RewriteKind::Harness(HarnessKind::CodexConfig),
        "projects and hooks.state path keys".into(),
    ));
    let mut journal = apply::prepare(&facts, "cedar", "fixture-head").unwrap();
    let path = root.path().join("journal.json");
    interrupted_forward(&mut journal, &path);
    let expected = text
        .replacen(
            &format!("'{old}/hand'"),
            &format!("'{}/hand'", new.display()),
            1,
        )
        .replacen(&format!("\"{old}\""), &format!("\"{}\"", new.display()), 1);
    assert_eq!(fs::read_to_string(&file).unwrap(), expected);
    interrupted_backward(&mut journal, &path);
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
}

#[test]
fn antigravity_selectors_export_and_conversation_headers_follow_roots_and_return() {
    let (root, mut facts) = state_fixture();
    let old = facts.city.to_str().unwrap().to_owned();
    let new = facts
        .city
        .with_file_name("cedar")
        .to_str()
        .unwrap()
        .to_owned();
    let cases = [
        ("home/.gemini/antigravity-cli/settings.json", HarnessKind::AntigravityTrust, serde_json::json!({"trustedWorkspaces":{old.clone():true}, "other":old}).to_string(), serde_json::json!({"trustedWorkspaces":{new.clone():true}, "other":old}).to_string()),
        ("home/.gemini/antigravity-cli/cache/last_conversations.json", HarnessKind::AntigravityCache, serde_json::json!({old.clone():"kept-uuid", "unrelated":"other-id"}).to_string(), serde_json::json!({new.clone():"kept-uuid", "unrelated":"other-id"}).to_string()),
        ("home/.gemini/antigravity-cli/history.jsonl", HarnessKind::AntigravityHistory, format!("{}\n",serde_json::json!({"workspace":old,"id":"kept-uuid","text":old})), format!("{}\n",serde_json::json!({"workspace":new,"id":"kept-uuid","text":old}))),
        ("home/.codex/sessions/2026/12/rollout-kept-uuid.jsonl", HarnessKind::CodexRollout, format!("{}\n{{\"text\":\"{old}\"}}\n",serde_json::json!({"type":"session_meta","payload":{"cwd":old,"id":"kept-uuid"}})),format!("{}\n{{\"text\":\"{old}\"}}\n",serde_json::json!({"type":"session_meta","payload":{"cwd":new,"id":"kept-uuid"}}))),
        ("registry/events-export-cursor.json", HarnessKind::ExportCursor, "{\"alder\":42,\"other\":99}".into(), "{\"cedar\":42,\"other\":99}".into()),
        ("registry/supervisor.toml", HarnessKind::ExportConfig, "# keep\n[events.export]\nendpoint = 'https://example.invalid'\ncities = ['alder', 'other'] # keep\n".into(), "# keep\n[events.export]\nendpoint = 'https://example.invalid'\ncities = ['cedar', 'other'] # keep\n".into()),
    ];
    let brain = root.path().join("home/.gemini/antigravity/brain/kept-uuid");
    fs::create_dir_all(&brain).unwrap();
    fs::write(brain.join("conversation.pb"), b"opaque\0protobuf\xff").unwrap();
    for (relative, kind, before, _) in &cases {
        let file = root.path().join(relative);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, before).unwrap();
        facts.rewrites.push((
            file,
            RewriteKind::Harness(*kind),
            "observed selector".into(),
        ));
    }
    let path = root.path().join("journal.json");
    let mut journal = apply::prepare(&facts, "cedar", "fixture-head").unwrap();
    interrupted_forward(&mut journal, &path);
    for (relative, _, _, expected) in &cases {
        let current = fs::read_to_string(root.path().join(relative)).unwrap();
        if relative.ends_with(".toml") {
            assert_eq!(current, *expected);
        } else if relative.ends_with(".json") {
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&current).unwrap(),
                serde_json::from_str::<serde_json::Value>(expected).unwrap(),
                "{relative}"
            );
        } else {
            assert_eq!(current, *expected, "{relative}");
        }
    }
    assert_eq!(
        fs::read(brain.join("conversation.pb")).unwrap(),
        b"opaque\0protobuf\xff"
    );
    // These are the two selectors used by directory and known-ID discovery.
    let cache: serde_json::Value =
        serde_json::from_slice(&fs::read(root.path().join(cases[1].0)).unwrap()).unwrap();
    assert_eq!(cache[&new], "kept-uuid");
    assert!(brain.join("conversation.pb").is_file());
    let mut journal = Journal::load(&path).unwrap();
    interrupted_backward(&mut journal, &path);
    for (relative, _, before, _) in &cases {
        let current = fs::read_to_string(root.path().join(relative)).unwrap();
        if relative.ends_with(".json") {
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&current).unwrap(),
                serde_json::from_str::<serde_json::Value>(before).unwrap()
            );
        } else {
            assert_eq!(current, *before, "{relative}");
        }
    }
}

#[test]
fn sqlite_selectors_preserve_ids_opaque_payloads_and_search_after_inverse() {
    let (root, mut facts) = state_fixture();
    let codex = root.path().join("home/.codex/state_5.sqlite");
    let antigravity = root
        .path()
        .join("home/.gemini/antigravity-cli/conversation_summaries.db");
    for path in [&codex, &antigravity] {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
    }
    let script = r#"
import sqlite3,sys,json
codex,ag,old=sys.argv[1:]
c=sqlite3.connect(codex); c.execute('CREATE TABLE threads(id TEXT PRIMARY KEY, cwd TEXT, body BLOB)'); c.execute('INSERT INTO threads VALUES(?,?,?)',('uuid',old,b'opaque\x00\xff')); c.commit();c.close()
c=sqlite3.connect(ag); c.execute('CREATE TABLE summaries(id TEXT PRIMARY KEY, workspace_uris TEXT, raw_summary BLOB)'); c.execute('CREATE VIRTUAL TABLE search USING fts5(workspace_uris)');c.execute('INSERT INTO summaries VALUES(?,?,?)',('uuid',json.dumps(['file://'+old]),b'opaque\x00\xff'));c.execute('INSERT INTO search VALUES(?)',(json.dumps(['file://'+old]),));c.commit();c.close()
"#;
    python(script, &[&codex, &antigravity, &facts.city]);
    facts.rewrites.extend(
        [
            (codex.clone(), HarnessKind::CodexDb),
            (antigravity.clone(), HarnessKind::AntigravityDb),
        ]
        .map(|(p, k)| {
            (
                p,
                RewriteKind::Harness(k),
                "directory index selectors".into(),
            )
        }),
    );
    let path = root.path().join("journal.json");
    let mut journal = apply::prepare(&facts, "cedar", "fixture-head").unwrap();
    interrupted_forward(&mut journal, &path);
    let verify = r#"
import sqlite3,sys,json
codex,ag,expected=sys.argv[1:]
c=sqlite3.connect(codex);assert c.execute('SELECT cwd,body FROM threads WHERE id=?',('uuid',)).fetchone()==(expected,b'opaque\x00\xff');assert c.execute('SELECT id FROM threads WHERE cwd=?',(expected,)).fetchone()==('uuid',);c.close()
c=sqlite3.connect(ag);row=c.execute('SELECT workspace_uris,raw_summary FROM summaries WHERE id=?',('uuid',)).fetchone(); assert json.loads(row[0])==['file://'+expected];assert row[1]==b'opaque\x00\xff';assert c.execute('SELECT workspace_uris FROM search').fetchone()[0]==row[0];assert c.execute("SELECT count(*) FROM search WHERE search MATCH ?",('"'+expected+'"',)).fetchone()[0]==1;c.close()
"#;
    python(
        verify,
        &[&codex, &antigravity, &facts.city.with_file_name("cedar")],
    );
    let mut journal = Journal::load(&path).unwrap();
    interrupted_backward(&mut journal, &path);
    python(verify, &[&codex, &antigravity, &facts.city]);
}

fn python(script: &str, paths: &[&std::path::Path]) {
    let out = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .args(paths)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn notebook_header_pointer_and_literal_start_block_work_after_forward_and_inverse() {
    let (root, mut facts) = state_fixture();
    let state = root.path().join("state/weforge-method/alder");
    let notebook = state.join("liaison-notebook");
    fs::create_dir_all(&notebook).unwrap();
    let agent = facts.city.join(".gc/agents/liaison");
    fs::create_dir_all(&agent).unwrap();
    fs::write(
        agent.join(".liaison-notebook"),
        format!("{}\n", notebook.display()),
    )
    .unwrap();
    let text = format!(
        "---\ncity: {}\n---\n\nPRIVATE BODY must never enter the journal\ncity: {}\n",
        facts.city.display(),
        facts.city.display()
    );
    fs::write(notebook.join("index.md"), &text).unwrap();
    for args in [
        vec!["init", "-q", "-b", "main"],
        vec!["config", "user.name", "Fixture notebook"],
        vec!["config", "user.email", "notebook@example.invalid"],
        vec!["add", "index.md"],
        vec!["commit", "-q", "-m", "fixture"],
    ] {
        let output = std::process::Command::new("git")
            .current_dir(&notebook)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    fs::write(
        notebook.join(".city-move-999999-0"),
        "stale fixture notebook copy",
    )
    .unwrap();
    facts.state = Some(state.clone());
    facts.rewrites.push((
        agent.join(".liaison-notebook"),
        RewriteKind::Notebook,
        "notebook pointer".into(),
    ));
    let path = root.path().join("journal.json");
    let mut journal = apply::prepare(&facts, "cedar", "fixture-head").unwrap();
    journal.save(&path).unwrap();
    assert!(!fs::read_to_string(&path).unwrap().contains("PRIVATE BODY"));
    interrupted_forward(&mut journal, &path);
    let moved = state.with_file_name("cedar").join("liaison-notebook");
    let new_city = facts.city.with_file_name("cedar");
    assert!(!moved.join(".city-move-999999-0").exists());
    assert_eq!(
        fs::read_to_string(moved.join("index.md")).unwrap(),
        text.replacen(
            &format!("city: {}", facts.city.display()),
            &format!("city: {}", new_city.display()),
            1
        )
    );
    assert_eq!(
        fs::read_to_string(new_city.join(".gc/agents/liaison/.liaison-notebook")).unwrap(),
        format!("{}\n", moved.display())
    );
    assert_start_block(&root, &new_city);
    let output = std::process::Command::new("git")
        .current_dir(&moved)
        .args(["log", "-1", "--format=%s%n%an%n%ae"])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "move: the city is at {}\nFixture notebook\nnotebook@example.invalid\n",
            new_city.display()
        )
    );
    let mut journal = Journal::load(&path).unwrap();
    interrupted_backward(&mut journal, &path);
    assert_eq!(fs::read_to_string(notebook.join("index.md")).unwrap(), text);
    assert_start_block(&root, &facts.city);
    assert!(!fs::read_to_string(&path).unwrap().contains("PRIVATE BODY"));
}

fn assert_start_block(root: &tempfile::TempDir, city: &std::path::Path) {
    let skill = include_str!("../skills/notebook/SKILL.md");
    let block = skill
        .split("## At a start")
        .nth(1)
        .unwrap()
        .split("```sh\n")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let output = std::process::Command::new("sh")
        .args(["-c", block])
        .env_remove("WEFORGE_LIAISON_NOTEBOOK")
        .env("XDG_STATE_HOME", root.path().join("state"))
        .env("GC_CITY_PATH", city)
        .env("GC_DIR", city.join(".gc/agents/liaison"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"read\n");
}

#[test]
fn selector_collisions_refuse_before_mutation_in_each_json_and_toml_store() {
    for kind in ["claude", "codex", "cache", "trust", "cursor"] {
        let (root, mut facts) = state_fixture();
        let old = facts.city.to_str().unwrap();
        let next = facts.city.with_file_name("cedar");
        let new = next.to_str().unwrap();
        let (relative, text) = match kind {
            "claude" => (
                "home/.claude.json",
                serde_json::json!({"projects":{old:true,new:false}}).to_string(),
            ),
            "codex" => (
                "home/.codex/config.toml",
                format!(
                    "[projects.'{old}']\ntrust_level='trusted'\n[projects.'{new}']\ntrust_level='untrusted'\n"
                ),
            ),
            "cache" => (
                "home/.gemini/antigravity-cli/cache/last_conversations.json",
                serde_json::json!({old:"one",new:"two"}).to_string(),
            ),
            "trust" => (
                "home/.gemini/antigravity-cli/settings.json",
                serde_json::json!({"trustedWorkspaces":{old:true,new:false}}).to_string(),
            ),
            _ => (
                "registry/events-export-cursor.json",
                "{\"alder\":42,\"cedar\":100}".into(),
            ),
        };
        let file = root.path().join(relative);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, &text).unwrap();
        let store = match kind {
            "claude" => HarnessKind::Claude,
            "codex" => HarnessKind::CodexConfig,
            "cache" => HarnessKind::AntigravityCache,
            "trust" => HarnessKind::AntigravityTrust,
            _ => HarnessKind::ExportCursor,
        };
        facts.rewrites.push((
            file.clone(),
            RewriteKind::Harness(store),
            "observed selector".into(),
        ));
        assert!(
            apply::prepare(&facts, "cedar", "fixture").is_err(),
            "{kind} accepted collision"
        );
        assert!(facts.city.exists());
        assert_eq!(fs::read_to_string(file).unwrap(), text);
    }
}

#[test]
fn disabled_and_absent_export_and_absent_notebook_are_not_created() {
    let (root, facts) = state_fixture();
    let registry = root.path().join("registry");
    fs::create_dir_all(&registry).unwrap();
    fs::write(
        registry.join("supervisor.toml"),
        "[events.export]\nendpoint=''\ncities=['alder']\n",
    )
    .unwrap();
    fs::write(registry.join("events-export-cursor.json"), "{\"alder\":42}").unwrap();
    let mut journal = apply::prepare(&facts, "cedar", "fixture").unwrap();
    assert!(
        !journal
            .steps
            .iter()
            .any(|s| s.name.contains("notebook") || s.name.contains("export"))
    );
    apply::forward(&mut journal, &root.path().join("journal.json")).unwrap();
    assert_eq!(
        fs::read_to_string(registry.join("events-export-cursor.json")).unwrap(),
        "{\"alder\":42}"
    );
    fs::remove_dir_all(&registry).unwrap();
    apply::backward(&mut journal, &root.path().join("journal.json")).unwrap();
    assert!(!registry.exists());
}

#[test]
fn claude_retries_a_writer_between_read_and_publication() {
    let (root, facts) = state_fixture();
    let file = root.path().join(".claude.json");
    let original =
        serde_json::json!({"projects":{facts.city.to_str().unwrap():{"trust":true}},"other":1})
            .to_string();
    fs::write(&file, original).unwrap();
    let code = format!(
        "{}\n{}",
        concat!(
            include_str!("../src/city_move/selector_addresses.py"),
            "
",
            include_str!("../src/city_move/harness_state.py")
        ),
        r#"
path,old,new=sys.argv[1:]
original_fsync=os.fsync
injected=[False]
def fsync(fd):
    original_fsync(fd)
    if not injected[0]:
        injected[0]=True
        with open(path) as f: value=json.load(f)
        value['other']=2
        with open(path,'w') as f: json.dump(value,f)
os.fsync=fsync
assert publish(path,lambda data: transform(data,'claude',[(old,new)]))
with open(path) as f: value=json.load(f)
assert value['other']==2
assert value['projects'][new]['trust'] is True
assert old not in value['projects']
"#
    );
    // Set a non-main module name so only the fixture calls the helper functions.
    let wrapped = format!("__name__='fixture'\n{code}");
    python(
        &wrapped,
        &[&file, &facts.city, &facts.city.with_file_name("cedar")],
    );
}

fn interrupted_forward(journal: &mut Journal, path: &std::path::Path) {
    use weforge_method::city_move::journal::StepState;
    for index in 0..journal.steps.len() {
        journal.steps[index].state = StepState::Started;
        journal.save(path).unwrap();
        *journal = Journal::load(path).unwrap();
        apply::forward_step(journal, path, index).unwrap();
        // A crash after publication but before saving completion.
        journal.steps[index].state = StepState::Started;
        journal.save(path).unwrap();
        *journal = Journal::load(path).unwrap();
        assert_eq!(
            apply::forward_step(journal, path, index).unwrap(),
            apply::StepOutcome::AlreadyDone
        );
    }
}

fn interrupted_backward(journal: &mut Journal, path: &std::path::Path) {
    use weforge_method::city_move::journal::StepState;
    for index in (0..journal.steps.len()).rev() {
        apply::backward_step(journal, path, index).unwrap();
        journal.steps[index].state = StepState::UndoStarted;
        journal.save(path).unwrap();
        *journal = Journal::load(path).unwrap();
        assert_eq!(
            apply::backward_step(journal, path, index).unwrap(),
            apply::StepOutcome::AlreadyDone
        );
    }
}

#[test]
fn sqlite_collision_created_after_observation_refuses_before_city_moves() {
    for (relative, kind) in [
        ("home/.codex/state_5.sqlite", HarnessKind::CodexDb),
        (
            "home/.gemini/antigravity-cli/conversation_summaries.db",
            HarnessKind::AntigravityDb,
        ),
    ] {
        let (root, mut facts) = state_fixture();
        let file = root.path().join(relative);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let code = format!(
            r#"
import sqlite3,sys,json
p,old,new=sys.argv[1:]
c=sqlite3.connect(p)
if '{kind:?}'=='CodexDb':
 c.execute('CREATE TABLE threads(cwd TEXT)');c.executemany('INSERT INTO threads VALUES(?)',[(old,),(new,)])
else:
 c.execute('CREATE TABLE summaries(workspace_uris TEXT)');c.executemany('INSERT INTO summaries VALUES(?)',[(json.dumps([old]),),(json.dumps([new]),)])
c.commit();c.close()
"#
        );
        python(
            &code,
            &[&file, &facts.city, &facts.city.with_file_name("cedar")],
        );
        let before = fs::read(&file).unwrap();
        facts.rewrites.push((
            file.clone(),
            RewriteKind::Harness(kind),
            "observed index".into(),
        ));
        assert!(
            apply::prepare(&facts, "cedar", "fixture").is_err(),
            "accepted stale {kind:?} collision"
        );
        assert!(facts.city.exists());
        assert_eq!(fs::read(&file).unwrap(), before);
    }
}

#[test]
fn export_multiline_cities_changes_only_the_enabled_city_selector() {
    let (root, mut facts) = state_fixture();
    let file = root.path().join("registry/supervisor.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let text = "# header\n[events.export]\nendpoint='https://example.invalid'\ncities = [\n  'alder', # city\n  'other',\n]\n[other]\nname='alder'\n";
    fs::write(&file, text).unwrap();
    facts.rewrites.push((
        file.clone(),
        RewriteKind::Harness(HarnessKind::ExportConfig),
        "explicit export city selection".into(),
    ));
    let mut journal = apply::prepare(&facts, "cedar", "fixture").unwrap();
    let path = root.path().join("journal.json");
    interrupted_forward(&mut journal, &path);
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        text.replacen("'alder'", "'cedar'", 1)
    );
    interrupted_backward(&mut journal, &path);
    assert_eq!(fs::read_to_string(file).unwrap(), text);
}

#[test]
fn inventoried_store_kind_does_not_depend_on_its_filename() {
    let (root, mut facts) = state_fixture();
    let file = root.path().join("relocated-config.json");
    let worktrees = root.path().join("worktrees/alder");
    fs::create_dir_all(&worktrees).unwrap();
    symlink(&worktrees, facts.city.join(".gc/worktrees")).unwrap();
    let resolved = root.path().join("physical/alder");
    facts.worktrees = Some(worktrees.clone());
    facts.resolved_city = Some(resolved.clone());
    let roots = [&facts.city, &worktrees, &resolved];
    let projects: serde_json::Map<String, serde_json::Value> = roots
        .iter()
        .map(|path| (format!("{}/hand", path.display()), true.into()))
        .collect();
    fs::write(&file, serde_json::json!({"projects":projects}).to_string()).unwrap();
    facts.rewrites.push((
        file.clone(),
        RewriteKind::Harness(HarnessKind::Claude),
        "projects path keys".into(),
    ));
    let mut journal = apply::prepare(&facts, "cedar", "fixture").unwrap();
    let path = root.path().join("journal.json");
    interrupted_forward(&mut journal, &path);
    let current: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    for old in roots {
        assert_eq!(
            current["projects"][format!("{}/hand", old.with_file_name("cedar").display())],
            true
        );
        assert!(
            current["projects"]
                .get(format!("{}/hand", old.display()))
                .is_none()
        );
    }
    interrupted_backward(&mut journal, &path);
    let current: serde_json::Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    assert_eq!(current["projects"], serde_json::Value::Object(projects));
}

#[test]
fn sqlite_uri_suffix_bytes_survive_forward_and_inverse() {
    let (root, mut facts) = state_fixture();
    let city = root.path().join("parent@+ uri/alder");
    fs::create_dir_all(city.parent().unwrap()).unwrap();
    fs::rename(&facts.city, &city).unwrap();
    facts.city = city;
    let file = root
        .path()
        .join("home/.gemini/antigravity-cli/conversation_summaries.db");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let create = r#"
import sqlite3,sys,json
p,old=sys.argv[1:]
values=['file://'+old+suffix for suffix in ['/x@y','/a+b','/a:b','/a%2fb','/a%20b']]
c=sqlite3.connect(p); c.execute('CREATE TABLE summaries(id TEXT, workspace_uris TEXT)');c.execute('INSERT INTO summaries VALUES(?,?)',('uuid',json.dumps(values)));c.commit();c.close()
"#;
    python(create, &[&file, &facts.city]);
    facts.rewrites.push((
        file.clone(),
        RewriteKind::Harness(HarnessKind::AntigravityDb),
        "directory index".into(),
    ));
    let mut journal = apply::prepare(&facts, "cedar", "fixture").unwrap();
    let path = root.path().join("journal.json");
    interrupted_forward(&mut journal, &path);
    let verify = r#"
import sqlite3,sys,json
p,root=sys.argv[1:]
c=sqlite3.connect(p);values=json.loads(c.execute('SELECT workspace_uris FROM summaries WHERE id=?',('uuid',)).fetchone()[0]);c.close()
assert values==['file://'+root+suffix for suffix in ['/x@y','/a+b','/a:b','/a%2fb','/a%20b']],values
"#;
    python(verify, &[&file, &facts.city.with_file_name("cedar")]);
    interrupted_backward(&mut journal, &path);
    python(verify, &[&file, &facts.city]);
}

#[test]
fn fixed_refusal_reasons_cross_the_process_boundary_without_private_values() {
    let (root, mut facts) = state_fixture();
    let file = root.path().join("home/.claude.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let new = facts.city.with_file_name("cedar");
    fs::write(&file, serde_json::json!({"projects":{facts.city.to_str().unwrap():true,new.to_str().unwrap():false}}).to_string()).unwrap();
    facts.rewrites.push((
        file.clone(),
        RewriteKind::Harness(HarnessKind::Claude),
        "projects path keys".into(),
    ));
    let error = apply::prepare(&facts, "cedar", "fixture")
        .unwrap_err()
        .to_string();
    assert!(error.contains("replacement-selector-occupied"), "{error}");
    fs::write(&file, "{PRIVATE-PARSER-PAYLOAD").unwrap();
    let error = apply::prepare(&facts, "cedar", "fixture")
        .unwrap_err()
        .to_string();
    assert!(!error.contains("PRIVATE-PARSER-PAYLOAD"), "{error}");
    assert!(facts.city.exists());
}

#[test]
fn notebook_first_line_is_excluded_like_the_startup_reader() {
    let (root, mut facts) = state_fixture();
    let state = root.path().join("state/weforge-method/alder");
    let notebook = state.join("liaison-notebook");
    fs::create_dir_all(&notebook).unwrap();
    fs::write(
        notebook.join("index.md"),
        format!(
            "city: {}\n---\nprivate fixture body\n",
            facts.city.display()
        ),
    )
    .unwrap();
    for args in [
        vec!["init", "-q", "-b", "main"],
        vec!["config", "user.name", "Fixture"],
        vec!["config", "user.email", "fixture@example.invalid"],
        vec!["add", "index.md"],
        vec!["commit", "-q", "-m", "fixture"],
    ] {
        assert!(
            std::process::Command::new("git")
                .current_dir(&notebook)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    facts.state = Some(state);
    assert!(apply::prepare(&facts, "cedar", "fixture").is_err());
    assert!(facts.city.exists());
}

#[test]
fn sqlite_preview_and_apply_refuse_equivalent_uri_collisions() {
    let (root, mut facts) = state_fixture();
    let file = root.path().join("selectors.db");
    python(
        r#"
import sqlite3,sys
p,old=sys.argv[1:]
c=sqlite3.connect(p); c.execute('CREATE TABLE summaries(workspace_uris TEXT)');c.execute('INSERT INTO summaries VALUES(?)',('file://'+old+'/x%40y',));c.commit();c.close()
"#,
        &[&file, &facts.city],
    );
    facts.rewrites.push((
        file.clone(),
        RewriteKind::Harness(HarnessKind::AntigravityDb),
        "directory index".into(),
    ));
    let mut journal = apply::prepare(&facts, "cedar", "fixture").unwrap();
    python(
        r#"
import sqlite3,sys
p,new=sys.argv[1:]
c=sqlite3.connect(p);c.execute('INSERT INTO summaries VALUES(?)',('file://'+new+'/x@y',));c.commit();c.close()
"#,
        &[&file, &facts.city.with_file_name("cedar")],
    );
    let before = fs::read(&file).unwrap();
    let last = journal.steps.len() - 1;
    let error = apply::forward_step(&mut journal, &root.path().join("journal.json"), last)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("replacement-directory-selector-occupied"),
        "{error}"
    );
    let error = apply::prepare(&facts, "cedar", "fixture")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("replacement-directory-selector-occupied"),
        "{error}"
    );
    assert!(facts.city.exists());
    assert_eq!(fs::read(&file).unwrap(), before);
}

#[test]
fn missing_sqlite_selector_column_has_a_safe_reason() {
    let (root, mut facts) = state_fixture();
    let file = root.path().join("selectors.db");
    python(
        "import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute('CREATE TABLE threads(private_column TEXT)'); c.commit(); c.close()",
        &[&file],
    );
    facts.rewrites.push((
        file,
        RewriteKind::Harness(HarnessKind::CodexDb),
        "directory index".into(),
    ));
    let error = apply::prepare(&facts, "cedar", "fixture")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("missing-directory-selector-column"),
        "{error}"
    );
    assert!(!error.contains("private_column"), "{error}");
}
