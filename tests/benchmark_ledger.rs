//! The process ledger: what the city's processes cost it, read from a `/proc`
//! root. The ledger polls the root, keeps each process's class, first and last
//! sighting and CPU, and attributes each process to the tmux session whose pane
//! is its nearest such ancestor. Its numbers are the coordination wait share,
//! coordination's CPU, and the latency from assignment to claim.
//!
//! A recorded tree stands in for `/proc` where one poll tells the whole story
//! (`tests/fixtures/benchmark/proc/`); a tree the test changes between polls
//! stands in where time passing is the story. The double stands in for `bd`.

mod support;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::Harness;
use tempfile::TempDir;
use weforge_method::benchmark::ledger::{
    Claim, Class, Ledger, claim_latency, history_query, parse_panes, socket_of,
};

/// The recorded tree: the worker's pane (200) and the Mayor's (300), a
/// supervisor (400) with its children, a Dolt server (500) and a script (600).
fn recorded() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/benchmark/proc")
}

const PANES: &str = "200 worker-1\n300 mayor\n";

fn polled(root: &Path) -> Ledger {
    let mut ledger = Ledger::new(root).with_panes(parse_panes(PANES));
    ledger.poll(0.0).unwrap();
    ledger
}

/// A `/proc` the test changes between polls: a directory of `<pid>/stat` and
/// `<pid>/cmdline`, written the way the kernel shows them.
struct Tree {
    dir: TempDir,
    /// The start time of each process, in the order the test made them: a
    /// parent has begun before its child.
    starts: RefCell<HashMap<u32, u64>>,
}

impl Tree {
    fn new() -> Tree {
        Tree {
            dir: tempfile::tempdir().unwrap(),
            starts: RefCell::new(HashMap::new()),
        }
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    /// A process that runs `args`, with its CPU in clock ticks (100 to the second).
    fn add(&self, pid: u32, ppid: u32, args: &[&str], cpu: u64) {
        let dir = self.root().join(pid.to_string());
        fs::create_dir_all(&dir).unwrap();
        let comm = Path::new(args[0]).file_name().unwrap().to_string_lossy();
        let start = {
            let mut starts = self.starts.borrow_mut();
            let next = starts.len() as u64 + 1;
            *starts.entry(pid).or_insert(next)
        };
        fs::write(
            dir.join("stat"),
            format!(
                "{pid} ({comm}) S {ppid} {pid} {pid} 0 -1 0 0 0 0 0 {cpu} 0 0 0 20 0 1 0 {start} 1 1 0\n"
            ),
        )
        .unwrap();
        let mut cmdline = Vec::new();
        for arg in args {
            cmdline.extend_from_slice(arg.as_bytes());
            cmdline.push(0);
        }
        fs::write(dir.join("cmdline"), cmdline).unwrap();
    }

    /// The environment of a process, as `/proc/<pid>/environ` shows it.
    fn environ(&self, pid: u32, vars: &[&str]) {
        let mut raw = Vec::new();
        for var in vars {
            raw.extend_from_slice(var.as_bytes());
            raw.push(0);
        }
        fs::write(self.root().join(pid.to_string()).join("environ"), raw).unwrap();
    }

    fn remove(&self, pid: u32) {
        fs::remove_dir_all(self.root().join(pid.to_string())).unwrap();
    }

    /// The pane of a session, with the agent in it: shell `pane`, agent `pane + 1`.
    fn session(&self, pane: u32) {
        self.add(pane, 1, &["bash"], 0);
        self.add(pane + 1, pane, &["claude"], 0);
    }
}

#[test]
fn a_bd_verb_is_its_first_word() {
    let tree = Tree::new();
    tree.add(
        10,
        1,
        &[
            "/bin/bd",
            "--json",
            "--db=/scratch/beads.db",
            "show",
            "bead-1",
        ],
        0,
    );
    tree.add(20, 1, &["gc", "bd", "show", "bead-1"], 0);
    let ledger = polled(tree.root());

    assert_eq!(ledger.process(10).unwrap().verb.as_deref(), Some("show"));
    assert_eq!(ledger.process(20).unwrap().verb, None);
}

#[test]
fn a_process_is_attributed_to_its_session_by_ancestry() {
    let ledger = polled(&recorded());

    // The pane's shell, and the agent in it, are the session's own.
    assert_eq!(ledger.session_of(200), Some("worker-1"));
    assert_eq!(ledger.session_of(210), Some("worker-1"));
    // A hook's whole tree, through a shell and a gc started by a gc.
    assert_eq!(ledger.session_of(221), Some("worker-1"));
    assert_eq!(ledger.session_of(222), Some("worker-1"));
    assert_eq!(ledger.session_of(223), Some("worker-1"));
    // The other pane's tree is the other session's.
    assert_eq!(ledger.session_of(320), Some("mayor"));
    assert_eq!(ledger.session_of(330), Some("mayor"));
    // What no pane holds belongs to no session.
    for pid in [400, 410, 420, 421, 500, 600] {
        assert_eq!(ledger.session_of(pid), None, "pid {pid}");
    }

    let class = |pid| ledger.process(pid).unwrap().class;
    assert_eq!(class(210), Class::Other);
    assert_eq!(class(221), Class::Gc);
    assert_eq!(class(223), Class::Bd);
    assert_eq!(class(330), Class::Pack);
    assert_eq!(class(400), Class::Supervisor);
    assert_eq!(class(420), Class::Gc);
    assert_eq!(class(500), Class::Dolt);
    assert_eq!(class(600), Class::Other);
}

#[test]
fn a_gc_started_by_a_gc_is_not_counted_twice_in_the_wait() {
    let tree = Tree::new();
    tree.session(10);
    let mut ledger = Ledger::new(tree.root()).with_panes(parse_panes("10 s1\n"));
    // The agent (11) runs a gc (12) from t=0 to t=2; that gc runs another (13)
    // from t=1 to t=2. Both are the agent's wait, and the second lies inside
    // the first.
    tree.add(12, 11, &["gc", "mail", "check"], 0);
    ledger.poll(0.0).unwrap();
    tree.add(13, 12, &["gc", "bd", "show", "x"], 0);
    ledger.poll(1.0).unwrap();
    ledger.poll(2.0).unwrap();
    tree.remove(12);
    tree.remove(13);
    ledger.poll(3.0).unwrap();
    ledger.poll(4.0).unwrap();

    let wait = ledger.wait_share(&["s1"]);

    // 2 s of wait in a session of 4 s, not 3 s.
    assert_eq!(wait.wait, 2.0);
    assert_eq!(wait.wall, 4.0);
    assert_eq!(wait.share, Some(0.5));
}

#[test]
fn the_wait_share_is_the_union_over_wall_time() {
    let tree = Tree::new();
    tree.session(10);
    tree.session(20);
    tree.session(30);
    let mut ledger = Ledger::new(tree.root()).with_panes(parse_panes("10 s1\n20 s2\n30 idle\n"));

    // s1's agent (11) waits on a gc (101) from t=0 to t=1, and on a bd under a
    // shell (102, 103) from t=1 to t=2: two intervals that touch, 2 s together.
    // The shell is a wrapper, not the wait.
    tree.add(101, 11, &["gc", "nudge", "drain"], 0);
    ledger.poll(0.0).unwrap();
    tree.add(102, 11, &["sh", "-c", "bd list"], 0);
    tree.add(103, 102, &["bd", "list"], 0);
    ledger.poll(1.0).unwrap();
    tree.remove(101);
    // s2's agent (21) waits on a bd (201) from t=2 to t=3. A hook's gc (203)
    // and the pack program it runs (202) wait from t=2 to t=5; the bd lies
    // inside them, so s2's wait is 3 s.
    tree.add(201, 21, &["bd", "show", "a"], 0);
    tree.add(203, 21, &["gc", "hook", "run", "--", "weforge-capacity"], 0);
    tree.add(202, 203, &["weforge-capacity", "card"], 0);
    ledger.poll(2.0).unwrap();
    tree.remove(102);
    tree.remove(103);
    ledger.poll(3.0).unwrap();
    tree.remove(201);
    // Not the active agents' wait: a gc under a pack program that is no hook
    // (301), a gc and a bd of the supervisor (302, 304), and the wait of a
    // session that held no claimed bead (303, 1 s).
    tree.add(300, 21, &["weforge-benchmark", "reading"], 0);
    tree.add(301, 300, &["gc", "version"], 0);
    tree.add(302, 1, &["gc", "supervisor", "run"], 0);
    tree.add(304, 302, &["bd", "list"], 0);
    tree.add(303, 31, &["gc", "mail", "check"], 0);
    ledger.poll(4.0).unwrap();
    ledger.poll(5.0).unwrap();

    let wait = ledger.wait_share(&["s1", "s2"]);

    // s1 waited 2 s: 101 over [0,1] and 103 over [1,2], which touch. s2
    // waited 3 s. Each session lived 5 s.
    assert_eq!(wait.wait, 5.0);
    assert_eq!(wait.wall, 10.0);
    assert_eq!(wait.share, Some(0.5));
    // The session that held no claimed bead is in the share only when named.
    let idle = ledger.wait_share(&["idle"]);
    assert_eq!((idle.wait, idle.wall, idle.share), (1.0, 5.0, Some(0.2)));
}

#[test]
fn a_bd_under_a_tool_the_agent_runs_is_not_the_agents_wait() {
    let tree = Tree::new();
    tree.session(10);
    let mut ledger = Ledger::new(tree.root()).with_panes(parse_panes("10 s1\n21 s2\n"));
    // s1's agent (11) runs cargo (12), whose test binary (13) starts a double
    // named bd (14): the test's, not the agent's wait. A make (15) under a
    // shell (16) starts a gc (17): the same. The agent's own bd (18) is its
    // wait, from t=0 to t=2.
    // s2's pane (21) runs the agent directly, with no shell: its gc (22) is its
    // wait, and so is a bd (24) under a wrapper (23) the agent starts.
    tree.add(12, 11, &["cargo", "test"], 0);
    tree.add(13, 12, &["/target/debug/deps/suite"], 0);
    tree.add(14, 13, &["bd", "list"], 0);
    tree.add(16, 11, &["sh", "-c", "make"], 0);
    tree.add(15, 16, &["make", "check"], 0);
    tree.add(17, 15, &["gc", "version"], 0);
    tree.add(18, 11, &["bd", "show", "x"], 0);
    tree.add(21, 1, &["claude"], 0);
    tree.add(22, 21, &["gc", "mail", "check"], 0);
    tree.add(23, 21, &["timeout", "5", "bd", "list"], 0);
    tree.add(24, 23, &["bd", "list"], 0);
    ledger.poll(0.0).unwrap();
    ledger.poll(2.0).unwrap();

    let s1 = ledger.wait_share(&["s1"]);
    assert_eq!((s1.wait, s1.wall), (2.0, 2.0));
    // Only the agent's own bd is s1's wait; the tools' bd and gc are not.
    let s2 = ledger.wait_share(&["s2"]);
    assert_eq!((s2.wait, s2.wall), (2.0, 2.0));

    // The tool under a pane that runs a tool directly is that tool's too: a bd
    // under cargo (31) under the agent (30) that is the pane's own process.
    tree.add(30, 1, &["claude"], 0);
    tree.add(31, 30, &["cargo", "test"], 0);
    tree.add(32, 31, &["bd", "list"], 0);
    let mut direct = Ledger::new(tree.root()).with_panes(parse_panes("30 s3\n"));
    direct.poll(0.0).unwrap();
    direct.poll(1.0).unwrap();
    assert_eq!(direct.wait_share(&["s3"]).wait, 0.0);
}

#[test]
fn the_socket_is_the_site_bindings_workspace_name_before_the_cities_own() {
    let dir = tempfile::tempdir().unwrap();
    let city = dir.path().join("directory-name");
    fs::create_dir_all(city.join(".gc")).unwrap();

    // Without a config, the directory's name.
    assert_eq!(socket_of(&city), "directory-name");
    // The workspace's name in city.toml beats the directory's.
    fs::write(city.join("city.toml"), "[workspace]\nname = \"in-city\"\n").unwrap();
    assert_eq!(socket_of(&city), "in-city");
    // The site binding beats city.toml's workspace name.
    fs::write(
        city.join(".gc/site.toml"),
        "workspace_name = \"site-bound\"\n",
    )
    .unwrap();
    assert_eq!(socket_of(&city), "site-bound");
    // An explicit [session] socket beats them all.
    fs::write(
        city.join("city.toml"),
        "[session]\nsocket = \"explicit\"\n[workspace]\nname = \"in-city\"\n",
    )
    .unwrap();
    assert_eq!(socket_of(&city), "explicit");
}

#[test]
fn coordination_cpu_counts_the_five_classes() {
    let tree = Tree::new();
    // Alive at the first poll, with the CPU they have already used: only what
    // they use after it is the run's. 100 ticks are a second.
    tree.add(2, 1, &["gc", "supervisor", "run"], 1_000);
    tree.add(3, 1, &["dolt", "sql-server"], 5_000);
    tree.add(4, 1, &["python3", "script.py"], 9_000);
    let mut ledger = Ledger::new(tree.root());
    ledger.poll(0.0).unwrap();
    // The three of the other classes begin after the first poll and are the
    // run's from their start; the script's CPU is no one's.
    tree.add(5, 1, &["gc", "mail", "check"], 0);
    tree.add(6, 1, &["bd", "list"], 0);
    tree.add(7, 1, &["weforge-capacity", "card"], 0);
    ledger.poll(2.0).unwrap();
    tree.add(2, 1, &["gc", "supervisor", "run"], 1_200); // +2 s
    tree.add(3, 1, &["dolt", "sql-server"], 5_400); // +4 s
    tree.add(4, 1, &["python3", "script.py"], 19_000); // +100 s, not counted
    tree.add(5, 1, &["gc", "mail", "check"], 100); // 1 s
    tree.add(6, 1, &["bd", "list"], 50); // 0.5 s
    tree.add(7, 1, &["weforge-capacity", "card"], 150); // 1.5 s
    ledger.poll(10.0).unwrap();

    // 2 + 4 + 1 + 0.5 + 1.5 = 9 s of CPU in a run of 10 s.
    assert_eq!(ledger.coordination_cpu(), 0.9);
}

/// The double answering `bd`, and what the program under test is given to run it.
struct Bd {
    h: Harness,
    answers: serde_json::Map<String, Value>,
}

impl Bd {
    fn new() -> Bd {
        let h = Harness::new();
        h.link("bd");
        Bd {
            h,
            answers: serde_json::Map::new(),
        }
    }

    fn answer(&mut self, args: &[&str], stdout: Value) {
        let key = serde_json::to_string(&json!(["bd", args])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": stdout.to_string(), "stderr": "", "code": 0}));
    }

    fn env(&self) -> HashMap<OsString, OsString> {
        let fixture = self.h.root.path().join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        env.into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect()
    }
}

/// One commit of `dolt_history_issues`, as `bd sql --json` prints a row.
fn commit(id: &str, at: &str, status: &str, assignee: Option<&str>, routed: bool) -> Value {
    let metadata = if routed {
        json!({"gc.routed_to": "rig/worker"}).to_string()
    } else {
        "{}".to_string()
    };
    json!({"id": id, "commit_date": at, "status": status, "assignee": assignee, "metadata": metadata})
}

fn shown(id: &str, started_at: Option<&str>) -> Value {
    json!([{"id": id, "status": "in_progress", "started_at": started_at}])
}

#[test]
fn the_claim_latency_runs_from_routing_to_the_claim() {
    let mut bd = Bd::new();
    let store = bd.h.root.path().join("store");
    fs::create_dir(&store).unwrap();
    let ids = ["b1", "b2", "b3", "b4"];
    // b1 is opened and routed at 10:00:00, and claimed at 10:00:30: the commit
    // that routes it comes before the one that claims it, and the claim's own
    // commit (assigned, in progress) is not the start of the wait.
    // b2 is opened without a route, routed at 10:01:00 and claimed at 10:01:10.
    // b3 has no commit: it is ephemeral, and a claim of it cannot be read.
    // b4 is assigned in its first commit, which is also when it is claimed.
    bd.answer(
        &["sql", "--json", &history_query(&ids)],
        json!([
            commit("b1", "2026-11-21T10:00:00.000Z", "open", None, true),
            commit(
                "b1",
                "2026-11-21T10:00:30.000Z",
                "in_progress",
                Some("w"),
                true
            ),
            commit("b2", "2026-11-21T10:00:50.000Z", "open", None, false),
            commit("b2", "2026-11-21T10:01:00.000Z", "open", None, true),
            commit(
                "b2",
                "2026-11-21T10:01:10.000Z",
                "in_progress",
                Some("w"),
                true
            ),
            commit(
                "b4",
                "2026-11-21T10:02:00.000Z",
                "in_progress",
                Some("w"),
                false
            ),
        ]),
    );
    bd.answer(
        &["show", "b1", "--json"],
        shown("b1", Some("2026-11-21T10:00:30Z")),
    );
    bd.answer(
        &["show", "b2", "--json"],
        shown("b2", Some("2026-11-21T10:01:10Z")),
    );
    bd.answer(
        &["show", "b3", "--json"],
        shown("b3", Some("2026-11-21T10:05:00Z")),
    );
    bd.answer(
        &["show", "b4", "--json"],
        shown("b4", Some("2026-11-21T10:02:00Z")),
    );
    let claims: Vec<Claim> = ids
        .iter()
        .map(|id| Claim {
            store: store.clone(),
            bead: id.to_string(),
        })
        .collect();

    let latency = claim_latency(&bd.env(), &claims).unwrap();

    // 30 s, 10 s and 0 s: the median is 10 s and the p95 30 s, over 3 claims,
    // with the one claim that could not be read counted beside them.
    assert_eq!(latency.count, 3);
    assert_eq!(latency.median, Some(10.0));
    assert_eq!(latency.p95, Some(30.0));
    assert_eq!(latency.unreadable, 1);
    // The history is asked once for the store, by SQL, and each bead is shown.
    let calls = bd.h.calls();
    let sql = calls.iter().filter(|call| call["argv"][0] == "sql").count();
    assert_eq!(sql, 1, "{calls:?}");
}

#[test]
fn a_claim_with_no_start_time_is_unreadable_not_zero() {
    let mut bd = Bd::new();
    let store = bd.h.root.path().to_path_buf();
    bd.answer(
        &["sql", "--json", &history_query(&["b1"])],
        json!([commit("b1", "2026-11-21T10:00:00.000Z", "open", None, true)]),
    );
    bd.answer(&["show", "b1", "--json"], shown("b1", None));

    let latency = claim_latency(
        &bd.env(),
        &[Claim {
            store,
            bead: "b1".into(),
        }],
    )
    .unwrap();

    assert_eq!(latency.count, 0);
    assert_eq!(latency.median, None);
    assert_eq!(latency.p95, None);
    assert_eq!(latency.unreadable, 1);
}

#[test]
fn only_the_named_citys_supervisor_children_are_counted() {
    let tree = Tree::new();
    // The live city's supervisor (no GC_HOME) with two `bd` of its own, and a
    // scratch city's (GC_HOME names it) with three.
    tree.add(10, 1, &["gc", "supervisor", "run"], 0);
    tree.environ(10, &["PATH=/usr/bin"]);
    tree.add(20, 1, &["gc", "supervisor", "run"], 0);
    tree.environ(20, &["PATH=/usr/bin", "GC_HOME=/scratch/gchome"]);
    for pid in [11, 12] {
        tree.add(pid, 10, &["bd", "list", "--json"], 0);
    }
    for pid in [21, 22, 23] {
        tree.add(pid, 20, &["bd", "list", "--json"], 0);
    }
    let mut ledger = Ledger::new(tree.root());
    ledger.poll(0.0).unwrap();

    assert_eq!(ledger.supervisor_bd_children(Some("/scratch/gchome")), 3);
    assert_eq!(ledger.supervisor_bd_children(None), 2);
    assert_eq!(ledger.supervisor_bd_children(Some("/elsewhere")), 0);
    assert!(ledger.saw_supervisor(Some("/scratch/gchome")));
    assert!(ledger.saw_supervisor(None));
    assert!(!ledger.saw_supervisor(Some("/elsewhere")));
    assert!(!ledger.saw_supervisor_of_unknown_home());
}

#[test]
fn a_supervisor_whose_environment_cannot_be_read_is_no_ones() {
    let tree = Tree::new();
    // No `environ` file, as for a process of another user.
    tree.add(10, 1, &["gc", "supervisor", "run"], 0);
    tree.add(11, 10, &["bd", "list", "--json"], 0);
    let mut ledger = Ledger::new(tree.root());
    ledger.poll(0.0).unwrap();

    assert!(ledger.saw_supervisor_of_unknown_home());
    assert!(!ledger.saw_supervisor(None), "it is counted for no home");
    assert_eq!(ledger.supervisor_bd_children(None), 0);
}

#[test]
fn the_readings_own_processes_are_not_coordinations_cpu() {
    let tree = Tree::new();
    // The reading (a pack program) and the `gc` and `bd` it runs for its probes,
    // beside the city's own supervisor and a `gc` of the city's.
    tree.add(10, 1, &["weforge-benchmark", "reading"], 0);
    tree.add(2, 1, &["gc", "supervisor", "run"], 0);
    tree.add(3, 1, &["gc", "mail", "check"], 0);
    // One ledger leaves the reading out, the other counts everything.
    let mut ledger = Ledger::new(tree.root()).excluding(10);
    let mut counted = Ledger::new(tree.root());
    ledger.poll(0.0).unwrap();
    counted.poll(0.0).unwrap();
    tree.add(11, 10, &["gc", "version"], 0);
    tree.add(12, 11, &["bd", "show", "x"], 0);
    ledger.poll(1.0).unwrap();
    counted.poll(1.0).unwrap();
    // Over the run: the reading 5 s (its poller), its probes 3 s and 2 s, the
    // supervisor 2 s and the city's `gc` 1 s, in a run of 10 s.
    tree.add(10, 1, &["weforge-benchmark", "reading"], 500);
    tree.add(11, 10, &["gc", "version"], 300);
    tree.add(12, 11, &["bd", "show", "x"], 200);
    tree.add(2, 1, &["gc", "supervisor", "run"], 200);
    tree.add(3, 1, &["gc", "mail", "check"], 100);
    ledger.poll(10.0).unwrap();
    counted.poll(10.0).unwrap();

    assert_eq!(
        ledger.coordination_cpu(),
        0.3,
        "only the city's 3 s of 10 s"
    );
    // Without the exclusion the reading is counted as the city's: 5 + 3 + 2 more.
    assert_eq!(counted.coordination_cpu(), 1.3);
}

#[test]
fn the_claim_latency_reads_each_store_by_its_own_beads_dir() {
    let mut bd = Bd::new();
    let store = bd.h.root.path().join("store");
    fs::create_dir(&store).unwrap();
    let ids = ["b1"];
    bd.answer(
        &["sql", "--json", &history_query(&ids)],
        json!([commit(
            "b1",
            "2026-11-21T10:00:00.000Z",
            "in_progress",
            Some("w"),
            true
        )]),
    );
    bd.answer(
        &["show", "b1", "--json"],
        shown("b1", Some("2026-11-21T10:00:30Z")),
    );
    let claims = [Claim {
        store: store.clone(),
        bead: "b1".into(),
    }];
    // The caller's environment names another store, as every session's does.
    let mut env = bd.env();
    env.insert("BEADS_DIR".into(), "/somewhere/else/.beads".into());

    claim_latency(&env, &claims).unwrap();

    let calls = bd.h.calls();
    assert_eq!(calls.len(), 2, "{calls:?}");
    for call in calls {
        assert_eq!(
            call["gc_env"]["BEADS_DIR"],
            store.join(".beads").display().to_string(),
            "{call}"
        );
    }
}

#[test]
fn dep_list_is_a_read_and_dep_add_a_write() {
    let tree = Tree::new();
    tree.add(10, 1, &["gc", "supervisor", "run"], 0);
    tree.environ(10, &[]);
    for (pid, args, verb) in [
        (
            11,
            vec!["bd", "--actor", "sam", "dep", "list", "bead-1"],
            "dep list",
        ),
        (12, vec!["bd", "dep", "add", "bead-1", "bead-2"], "dep add"),
        (13, vec!["bd", "config", "get", "key"], "config get"),
        (14, vec!["bd", "config", "list"], "config list"),
        (
            15,
            vec!["bd", "config", "set", "key", "value"],
            "config set",
        ),
    ] {
        tree.add(pid, 10, &args, 0);
        assert_eq!(
            polled(tree.root()).process(pid).unwrap().verb.as_deref(),
            Some(verb)
        );
    }
    let counts = polled(tree.root()).supervisor_bd_by_kind(None);
    assert_eq!(
        (counts.reads, counts.writes, counts.sql, counts.show_query),
        (3, 2, 0, 0)
    );
}

#[test]
fn sql_is_its_own_kind() {
    let tree = Tree::new();
    tree.add(10, 1, &["gc", "supervisor", "run"], 0);
    tree.environ(10, &[]);
    tree.add(11, 10, &["bd", "sql", "SELECT 1"], 0);
    tree.add(
        12,
        10,
        &["bd", "sql", "UPDATE issues SET status = 'closed'"],
        0,
    );
    let counts = polled(tree.root()).supervisor_bd_by_kind(None);
    assert_eq!(
        (counts.reads, counts.writes, counts.sql, counts.show_query),
        (0, 0, 2, 0)
    );
}

#[test]
fn the_supervisors_bd_children_are_counted_by_kind() {
    let tree = Tree::new();
    tree.add(10, 1, &["gc", "supervisor", "run"], 0);
    tree.environ(10, &["GC_HOME=/scratch/gchome"]);
    for (pid, verb) in [
        (11, "list"),
        (12, "show"),
        (13, "update"),
        (14, "close"),
        (15, "sql"),
    ] {
        tree.add(pid, 10, &["bd", verb], 0);
    }
    tree.session(20);
    tree.add(22, 21, &["bd", "list"], 0);
    tree.add(30, 1, &["gc", "supervisor", "run"], 0);
    tree.environ(30, &[]);
    tree.add(31, 30, &["bd", "query"], 0);
    let mut ledger = polled(tree.root());
    ledger.poll(120.0).unwrap();
    let counts = ledger.supervisor_bd_by_kind(Some("/scratch/gchome"));
    assert_eq!(
        (counts.reads, counts.writes, counts.sql, counts.show_query),
        (2, 2, 1, 1)
    );
    let rates = ledger
        .supervisor_bd_per_minute(Some("/scratch/gchome"))
        .unwrap();
    assert_eq!(
        (rates.reads, rates.writes, rates.sql, rates.show_query),
        (1.0, 1.0, 0.5, 0.5)
    );
    let other = ledger.supervisor_bd_by_kind(None);
    assert_eq!((other.reads, other.show_query), (1, 1));
    assert!(ledger.supervisor_bd_per_minute(Some("/missing")).is_none());
}

#[test]
fn bd_rates_need_a_span_and_a_readable_supervisor() {
    let tree = Tree::new();
    tree.add(10, 1, &["gc", "supervisor", "run"], 0);
    tree.environ(10, &[]);
    let mut ledger = polled(tree.root());
    assert!(ledger.supervisor_bd_per_minute(None).is_none());
    tree.add(20, 1, &["gc", "supervisor", "run"], 0);
    ledger.poll(60.0).unwrap();
    assert!(ledger.supervisor_bd_per_minute(None).is_none());
}
