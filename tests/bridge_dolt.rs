//! The bridge's two queries, run by Dolt itself against a store pushed to a git hub.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use weforge_method::bridge::{PUSHED_QUERY, history_query};

struct Store {
    _tmp: tempfile::TempDir,
    base: PathBuf,
    db: PathBuf,
}

impl Store {
    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> String {
        let output = Command::new(program)
            .args(args)
            .current_dir(dir)
            .env("HOME", &self.base)
            .env("DOLT_ROOT_PATH", self.base.join(".dolt-root"))
            .output()
            .unwrap_or_else(|error| panic!("{program}: {error}"));
        assert!(
            output.status.success(),
            "{program} {args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn sql(&self, query: &str) -> Vec<Value> {
        let out = self.run(&self.db, "dolt", &["sql", "-r", "json", "-q", query]);
        let rows: Value = serde_json::from_str(&out).unwrap_or_else(|_| panic!("{out}"));
        rows["rows"].as_array().cloned().unwrap_or_default()
    }

    fn pushed(&self) -> String {
        self.sql(PUSHED_QUERY)[0]["hash"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn commit_and_push(&self, id: u32) {
        let statements = format!(
            "INSERT INTO t VALUES ({id}); CALL DOLT_COMMIT('-Am', 'c{id}'); CALL DOLT_PUSH('origin', 'main')"
        );
        self.run(&self.db, "dolt", &["sql", "-q", &statements]);
    }

    /// A Dolt store whose `origin` is a seeded bare git hub, as the bridge's are.
    fn new() -> Store {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let db = base.join("db");
        std::fs::create_dir(&db).unwrap();
        let store = Store {
            _tmp: tmp,
            base,
            db,
        };
        let base = store.base.clone();
        let hub = base.join("hub.git");
        let hub_text = hub.display().to_string();
        store.run(
            &base,
            "git",
            &["init", "-q", "--bare", "-b", "main", &hub_text],
        );
        store.run(&base, "git", &["init", "-q", "-b", "main", "seed"]);
        let seed = base.join("seed");
        store.run(
            &seed,
            "git",
            &[
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "seed",
            ],
        );
        store.run(&seed, "git", &["push", "-q", &hub_text, "main"]);
        for setting in [
            ["user.name", "test"],
            ["user.email", "test@example.invalid"],
            ["metrics.disabled", "true"],
        ] {
            store.run(
                &base,
                "dolt",
                &["config", "--global", "--add", setting[0], setting[1]],
            );
        }
        store.run(&store.db, "dolt", &["init", "-b", "main"]);
        store.run(
            &store.db,
            "dolt",
            &["sql", "-q", "CREATE TABLE t (id int primary key)"],
        );
        let remote = format!("CALL DOLT_REMOTE('add', 'origin', 'git+file://{hub_text}')");
        store.run(&store.db, "dolt", &["sql", "-q", &remote]);
        store
    }
}

#[test]
#[ignore = "needs dolt 2.6.2 and git on PATH"]
fn the_bridges_queries_read_dolt_as_the_bridge_expects() {
    // Catches a query Dolt rejects, a remote branch Dolt names otherwise, or a
    // history test that does not follow ancestry.
    let store = Store::new();
    store.commit_and_push(1);
    let old = store.pushed();
    let main = store.sql("SELECT HASHOF('main') AS h")[0]["h"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(old, main);
    store.commit_and_push(2);
    let new = store.pushed();
    assert_ne!(new, old);
    assert_eq!(store.sql(&history_query(&new, &old))[0]["n"], 1);
    assert_eq!(store.sql(&history_query(&old, &new))[0]["n"], 0);
}
