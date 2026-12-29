//! Start one fresh print session and return its answer only after its model is proved.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use super::start::{self, Change};
use crate::harness;
use crate::process::Env;

#[derive(Debug, clap::Args)]
pub struct Request {
    kind: String,
    #[command(flatten)]
    change: Change,
    /// The maker of the work being reviewed: claude, codex or antigravity.
    #[arg(long)]
    not_by: Option<String>,
    /// Print options for the selected harness, followed by one quoted prompt.
    #[arg(last = true, required = true, num_args = 1..)]
    arguments: Vec<String>,
}

impl Request {
    pub fn validate(&self) -> Result<(), String> {
        self.change.reason()?;
        if matches!(self.kind.as_str(), "review" | "critique") && self.not_by.is_none() {
            return Err(format!("{} needs --not-by <maker>", self.kind));
        }
        if let Some(maker) = &self.not_by
            && harness::named(maker).is_none()
            && maker != "gemini"
        {
            return Err(format!(
                "{maker} is no maker; name claude, codex or antigravity"
            ));
        }
        Ok(())
    }
}

pub fn run(city: &Path, env: &Env, request: &Request) -> Result<(), String> {
    let rig = env
        .get(OsStr::new("GC_RIG"))
        .and_then(|rig| rig.to_str())
        .unwrap_or_default();
    let maker = match request.not_by.as_deref() {
        Some("gemini") => Some("antigravity"),
        other => other,
    };
    let (choice, table) =
        start::choose(city, rig, env, &request.kind, &request.change, maker, false)?;
    let run = choice.run;
    let harness = harness::named(&run.harness).expect("a run uses a known harness");
    let (prompt, flags) = request
        .arguments
        .split_last()
        .expect("clap requires arguments");
    let mut command = Command::new(harness.command);
    command.env_clear().envs(env);
    let settings = (harness.session)(&table)?;
    command
        .args(settings.args)
        .envs(settings.env)
        .env("GC_PROVIDER", harness.name)
        .env(
            "GC_CITY",
            std::path::absolute(city).map_err(|error| error.to_string())?,
        );
    (harness.print_args)(&mut command, &run, flags, prompt)?;
    let output = command
        .output()
        .map_err(|error| format!("cannot start {}: {error}", harness.command))?;
    if !output.status.success() {
        return Err(format!(
            "{} failed ({}); check its account and print options",
            harness.command, output.status
        ));
    }
    let proof =
        (harness.print_record)(env, &String::from_utf8_lossy(&output.stdout)).ok_or_else(|| {
            format!(
                "{} returned no provable answer in its session record",
                harness.command
            )
        })?;
    let expected = run.model.as_deref().expect("a print run has a model");
    if proof.models.is_empty() || proof.models.iter().any(|actual| actual != expected) {
        return Err(format!(
            "{} did not prove model {expected} for session {} (recorded: {})",
            harness.command,
            proof.session,
            proof.models.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    eprintln!(
        "{}: {} answered on {} (session {}){}",
        request.kind,
        harness.name,
        expected,
        proof.session,
        choice
            .reason
            .map(|reason| format!("; move: {reason}"))
            .unwrap_or_default()
    );
    println!("{}", proof.answer);
    Ok(())
}
