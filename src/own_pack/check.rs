//! Render the Mayor's prompt as a start would and name what failed, printing
//! neither the prompt nor a diagnostic's text, which hold a person's own words.

use super::Env;
use crate::{capacity, process};
use regex::Regex;
use std::path::Path;
use std::time::Duration;

pub(super) fn run(city: Option<&Path>, env: &Env) -> i32 {
    let (code, said) = match check(city, env) {
        Ok(()) => (0, "the Mayor's prompt renders whole".into()),
        Err(said) => (2, said),
    };
    println!("{said}");
    code
}

fn check(city: Option<&Path>, env: &Env) -> Result<(), String> {
    let city = std::path::absolute(capacity::city(city, env)?)
        .map_err(|_| "cannot read current directory")?;
    let any_status: Vec<i32> = (1..=255).collect();
    let output = process::run_bounded(
        "gc".as_ref(),
        &[
            "--city".into(),
            city.as_os_str().to_owned(),
            "prime".into(),
            "--strict".into(),
            "mayor".into(),
        ],
        &city,
        env,
        &any_status,
        None,
        Duration::from_secs(20),
    )
    .map_err(|_| "gc prime could not run or finish")?;

    // Gas City can exit 0 past a template that fails. A diagnostic can carry
    // template source after the names it quotes, so only the names are printed.
    let diagnostic = Regex::new(
        r#"^gc: (shared template|prompt template|inject_fragment) "((?:[^"\\]|\\.)*)"(: template not found$)?"#,
    )
    .unwrap();
    // Only after Go's own frame: the source it quotes can say "executing" too.
    let executing = Regex::new(r#"template: [^:]+:\d+:\d+: executing "([^"]+)""#).unwrap();
    let mut failed = Vec::new();
    for line in output.stderr.lines() {
        let Some(found) = diagnostic.captures(line) else {
            continue;
        };
        let name = &found[2];
        match &found[1] {
            "shared template" => failed.push(format!("template does not parse: {name}")),
            "prompt template" => {
                failed.push(format!("prompt render failed: {name}"));
                failed.extend(
                    executing
                        .captures_iter(line)
                        .map(|template| format!("executing {}", &template[1])),
                );
            }
            // Gas City leaves such a fragment out and renders the rest.
            _ if found.get(3).is_some() => {
                failed.push(format!("appended fragment not found: {name}"));
            }
            _ => failed.push(format!("appended fragment failed: {name}")),
        }
    }
    if !failed.is_empty() {
        return Err(failed.join("\n"));
    }
    if output.status != 0 {
        return Err(format!(
            "gc prime failed with status {}; `gc prime --strict mayor >/dev/null` in the city shows why",
            output.status
        ));
    }
    // A suspended city or Mayor renders nothing and exits 0.
    if output.stdout.trim().is_empty() {
        return Err(
            "gc prime rendered no prompt, as for a suspended city or Mayor: the check is incomplete"
                .into(),
        );
    }
    Ok(())
}
