//! A person's own pack: what the example, `assets/own-pack/`, must never hold,
//! and what the doctor's check says of a pack to Gas City's own renderer.

use std::fs;
use std::path::Path;
use std::process::Command;

use regex::Regex;
const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_example_names_no_tool_host_or_person() {
    let mut texts = Vec::new();
    for file in [
        "pack.toml",
        "strategy.md",
        "template-fragments/mayor-charter.template.md",
        "template-fragments/strategy-tool.template.md",
    ] {
        texts.push((file, read(&format!("assets/own-pack/{file}"))));
    }
    for pattern in [
        r"/(?:var/)?home/|/Users/|/root/|/run/secrets|/var/mnt/",
        r"(?i)\b(?:babbie|metal-1|compute-1|oreb|mani)\b|\.ts\.net\b",
        r"(?i)\b(?:claude|codex|opus|sonnet|haiku|fable|sol)\b|\bgpt-",
        r"rad:z[1-9A-HJ-NP-Za-km-z]{8,}",
        r"\bweforge-(?:commons|infra|internal|explorer|docket)\b|\bpentaxis93\b|\bgazette-works\b",
        r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
    ] {
        let pattern = Regex::new(pattern).unwrap();
        for (name, text) in &texts {
            let found = text.lines().find(|line| pattern.is_match(line));
            assert_eq!(found, None, "{name}: {pattern}");
        }
    }
}

/// Gas City exits 0 past a template that fails and says so only on stderr, which
/// is what the check reads. So the example passes, and a pack whose template
/// does not parse, or does not render, is named.
#[test]
fn the_check_names_a_faulty_pack() {
    for (pack, code, words) in [
        ("assets/own-pack", 0, ""),
        (
            "tests/fixtures/own-pack/noparse",
            2,
            "template does not parse: charter.template.md",
        ),
        (
            "tests/fixtures/own-pack/norender",
            2,
            "prompt render failed: ",
        ),
    ] {
        let home = tempfile::tempdir().unwrap();
        let city = home.path().join("city");
        let fragments = city.join("template-fragments");
        fs::create_dir_all(&fragments).unwrap();
        fs::create_dir_all(city.join("agents/mayor")).unwrap();
        for entry in fs::read_dir(Path::new(ROOT).join("template-fragments")).unwrap() {
            let path = entry.unwrap().path();
            fs::copy(&path, fragments.join(path.file_name().unwrap())).unwrap();
        }
        let source = Path::new(ROOT).join(pack);
        fs::write(
            city.join("pack.toml"),
            format!(
                "[pack]\nname = \"fixture\"\nschema = 2\n[imports.my-pack]\nsource = \"{}\"\n",
                source.display()
            ),
        )
        .unwrap();
        fs::write(city.join("city.toml"), "[workspace]\nname = \"fixture\"\n").unwrap();
        fs::write(city.join("agents/mayor/agent.toml"), "scope = \"city\"\n").unwrap();
        fs::write(
            city.join("agents/mayor/prompt.template.md"),
            "{{ template \"weforge-method-mayor\" . }}\n",
        )
        .unwrap();
        // The package's check (`nix flake check`) provides gc and builds in a
        // sandbox that names itself, so there a missing gc fails the check.
        if Command::new("gc").arg("version").output().is_err() {
            assert!(std::env::var_os("NIX_BUILD_TOP").is_none(), "no gc");
            eprintln!("skipped: no gc on PATH to render a pack");
            return;
        }
        let out = Command::new(env!("CARGO_BIN_EXE_weforge-own-pack"))
            .args(["check", "--city"])
            .arg(&city)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", home.path())
            .env("GC_HOME", home.path().join("gc"))
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(code), "{pack}: {said}");
        assert!(said.contains(words), "{pack}: {said}");
    }
}
