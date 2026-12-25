use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::packet::config::{Config, resolve_city};
use weforge_method::packet::{Env, Kind, PacketError, assemble, deps, privacy, scan, selector};

#[derive(Parser)]
#[command(
    name = "weforge-packet",
    version = weforge_method::version::commit_and_version(),
    about = "Cut the packet a design starts from.",
    disable_help_subcommand = true
)]
struct Cli {
    /// City path, otherwise GC_CITY.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
    /// The packets.toml to read, instead of the city's.
    #[arg(long, global = true, value_name = "PATH")]
    config: Option<PathBuf>,
    #[command(subcommand)]
    act: Act,
}

#[derive(Subcommand)]
enum Act {
    /// Scan the repositories and write scan.json.
    Scan {
        #[arg(long, value_name = "FILE")]
        question: PathBuf,
        #[arg(long, value_enum)]
        kind: Kind,
        #[arg(long, value_name = "REPO")]
        dest: String,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, value_name = "NAME-OR-PATH", required = true)]
        repo: Vec<String>,
        #[arg(long, value_name = "TOKEN")]
        rename: Vec<String>,
        #[arg(long, value_name = "TOKEN")]
        symbol: Vec<String>,
        #[arg(long, value_name = "REPO")]
        allow_private: Vec<String>,
        #[arg(long, value_name = "NAME")]
        active_working: Option<String>,
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Search the repositories for incoming readers of a pattern.
    Deps {
        #[arg(long, value_name = "NAME-OR-PATH", required = true)]
        repo: Vec<String>,
        #[arg(long, value_name = "REPO")]
        dest: Option<String>,
        #[arg(long, value_name = "REPO")]
        allow_private: Vec<String>,
        #[arg(required = true)]
        pattern: Vec<String>,
    },
    /// Scan, select and assemble a packet.
    Build {
        #[arg(long, value_name = "FILE")]
        question: PathBuf,
        #[arg(long, value_enum)]
        kind: Kind,
        #[arg(long, value_name = "REPO")]
        dest: String,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, value_name = "NAME-OR-PATH", required = true)]
        repo: Vec<String>,
        #[arg(long, value_name = "TOKEN")]
        rename: Vec<String>,
        #[arg(long, value_name = "TOKEN")]
        symbol: Vec<String>,
        #[arg(long, value_name = "REPO")]
        allow_private: Vec<String>,
        #[arg(long, value_name = "NAME")]
        active_working: Option<String>,
        #[arg(long, value_name = "FILE")]
        decisions: Option<PathBuf>,
        #[arg(long, value_name = "NAME")]
        provider: Option<String>,
        #[arg(long)]
        no_model: bool,
        #[arg(long)]
        strict_model: bool,
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
    },
    /// Assemble a packet from a selection plan.
    Assemble {
        #[arg(long, value_name = "SELECTION.JSON")]
        plan: PathBuf,
        #[arg(long, value_name = "SCAN.JSON")]
        scan: PathBuf,
        #[arg(long, value_name = "FILE")]
        question: PathBuf,
        #[arg(long, value_name = "REPO")]
        dest: String,
        #[arg(long, value_name = "FILE")]
        decisions: Option<PathBuf>,
        #[arg(long, value_name = "REPO")]
        allow_private: Vec<String>,
        #[arg(long, value_name = "NAME")]
        active_working: Option<String>,
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
    },
}

fn run(cli: Cli, env: &Env) -> Result<(), PacketError> {
    let city = resolve_city(cli.city, env)?;
    // The configuration is read before any subcommand runs, so a bad one exits
    // 2 whichever was asked.
    let config = Config::load(&city, cli.config.as_deref())?;
    match cli.act {
        Act::Scan {
            question,
            kind,
            dest,
            slug,
            repo,
            rename,
            symbol,
            allow_private,
            active_working,
            out,
        } => {
            let args = scan::Args {
                kind,
                dest,
                slug,
                repos: repo,
                allow_private,
                active_working,
                patterns: rename.into_iter().chain(symbol).collect(),
                question,
                out,
            };
            let written = scan::run(env, &city, &config, &args)?;
            println!("{}", written.display());
            Ok(())
        }
        Act::Deps {
            repo,
            dest,
            allow_private,
            pattern,
        } => {
            let dest = dest.map(|name| config.dest(&name));
            let named = repo
                .iter()
                .map(|arg| config.target(arg))
                .collect::<Result<Vec<_>, _>>()?;
            deps::check(&pattern)?;
            let admitted =
                privacy::admit(env, &city, &config, dest.as_ref(), &named, &allow_private)?;
            let readers = deps::search(env, &config, &admitted, None, &pattern)?;
            for line in readers.lines() {
                println!("{line}");
            }
            Ok(())
        }
        Act::Build {
            question,
            kind,
            dest,
            slug,
            repo,
            rename,
            symbol,
            allow_private,
            active_working,
            decisions,
            provider,
            no_model,
            strict_model,
            out,
        } => {
            // The scan's files live in a directory of the cut's own, which is
            // removed when the cut ends, failed or not.
            let work = assemble::Workdir::new(&city, "build")?;
            let scan_path = work.path().join("scan.json");
            // Standard input is read once, for every stage of the cut.
            let question = work.question(&question)?;
            let args = scan::Args {
                kind,
                dest: dest.clone(),
                slug,
                repos: repo,
                allow_private: allow_private.clone(),
                active_working: active_working.clone(),
                patterns: rename.into_iter().chain(symbol).collect(),
                question: question.clone(),
                out: Some(scan_path.clone()),
            };
            scan::run(env, &city, &config, &args)?;
            // The selector reads the scan and answers with a plan, which it
            // may widen with readers of its own; the plan joins the cut's other
            // intermediate files.
            let (plan, readback, reply) = if no_model {
                (None, None, None)
            } else {
                let chosen = selector::run(
                    env,
                    &city,
                    &config,
                    &selector::Args {
                        scan: &scan_path,
                        question: &question,
                        decisions: decisions.as_deref(),
                        dest: &dest,
                        allow_private: &allow_private,
                        active_working: active_working.as_deref(),
                        provider: provider.as_deref(),
                    },
                )?;
                if strict_model && !chosen.readback.verified {
                    let unverified = PacketError::Failed(format!(
                        "the selector's model was not verified: {}; --strict-model is set",
                        chosen.readback.line()
                    ));
                    return Err(selector::keep_reply(&config, &chosen.reply, unverified));
                }
                let plan = work.path().join("selection.json");
                let text =
                    serde_json::to_vec_pretty(&chosen.selection).expect("a selection serializes");
                fs::write(&plan, text).map_err(|error| {
                    PacketError::Failed(format!(
                        "selection.json cannot be written ({})",
                        error.kind().to_string().to_lowercase()
                    ))
                })?;
                (Some(plan), Some(chosen.readback), Some(chosen.reply))
            };
            let summary = assemble::run(
                env,
                &city,
                &config,
                &assemble::Args {
                    scan: scan_path,
                    plan,
                    readback,
                    question,
                    dest,
                    decisions,
                    allow_private,
                    active_working,
                    out,
                },
            )
            .map_err(|error| match &reply {
                Some(reply) => selector::keep_reply(&config, reply, error),
                None => error,
            })?;
            for line in summary {
                println!("{line}");
            }
            Ok(())
        }
        Act::Assemble {
            plan,
            scan,
            question,
            dest,
            decisions,
            allow_private,
            active_working,
            out,
        } => {
            let summary = assemble::run(
                env,
                &city,
                &config,
                &assemble::Args {
                    scan,
                    plan: Some(plan),
                    readback: None,
                    question,
                    dest,
                    decisions,
                    allow_private,
                    active_working,
                    out,
                },
            )?;
            for line in summary {
                println!("{line}");
            }
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli, &std::env::vars_os().collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(error.exit_code())
        }
    }
}
