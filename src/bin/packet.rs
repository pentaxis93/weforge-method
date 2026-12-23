use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::builder::PossibleValuesParser;
use clap::{Parser, Subcommand, ValueEnum};
use weforge_method::packet::config::{Config, resolve_city};
use weforge_method::packet::{
    Env, PacketError, assemble, audit, deps, matrix, miss, privacy, scan, selector, stats,
};

/// The question kinds a cut is made for.
#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "kebab-case")]
enum Kind {
    DesignChange,
    SchemaAndRules,
    RenameOrCutover,
    Formulation,
}

impl Kind {
    fn matrix(self) -> matrix::Kind {
        match self {
            Kind::DesignChange => matrix::Kind::DesignChange,
            Kind::SchemaAndRules => matrix::Kind::SchemaAndRules,
            Kind::RenameOrCutover => matrix::Kind::RenameOrCutover,
            Kind::Formulation => matrix::Kind::Formulation,
        }
    }
}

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
        strict_clean: bool,
        #[arg(long)]
        strict_model: bool,
        #[arg(long, value_name = "N")]
        max_file_bytes: Option<u64>,
        #[arg(long, value_name = "N")]
        max_tokens: Option<u64>,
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
        #[arg(long)]
        strict_clean: bool,
        #[arg(long, value_name = "N")]
        max_file_bytes: Option<u64>,
        #[arg(long, value_name = "N")]
        max_tokens: Option<u64>,
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
    },
    /// Check a finished spec against the packet it came from.
    Audit {
        packet_id: String,
        #[arg(long, value_name = "FILE")]
        spec: PathBuf,
    },
    /// Record, close and list the packets' misses.
    Miss {
        #[command(subcommand)]
        act: MissAct,
    },
    /// Count the packets and their misses.
    Stats {
        #[arg(long, value_name = "DURATION")]
        since: Option<String>,
        #[arg(long, value_enum)]
        kind: Option<Kind>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum MissAct {
    /// Record a miss against a packet.
    Add {
        packet_id: String,
        #[arg(long, value_parser = PossibleValuesParser::new(["recall", "precision"]))]
        kind: String,
        #[arg(long, value_parser = PossibleValuesParser::new([
            "designer-unverified", "review-missing", "recipe-diff", "unused",
        ]))]
        source: String,
        #[arg(long, value_parser = PossibleValuesParser::new([
            "rules", "enforcing-code", "outside-readers", "decision-history",
            "domain-concept", "reading-list", "live-state",
        ]))]
        material: String,
        #[arg(long, value_name = "PATH-OR-NAME")]
        item: String,
        #[arg(long, value_name = "STEP", required = true)]
        cause: Vec<String>,
        #[arg(long)]
        note: Option<String>,
    },
    /// Close a miss once its fix is verified.
    Close {
        miss_id: String,
        #[arg(long, value_parser = PossibleValuesParser::new(["fixed", "wontfix"]))]
        disposition: String,
        #[arg(long, value_name = "SHA")]
        fix_commit: Option<String>,
        #[arg(long, value_name = "NAME")]
        fix_repo: Option<String>,
        #[arg(long, value_name = "PACKET-ID", conflicts_with = "verified_test")]
        verified_rerun: Option<String>,
        #[arg(long, value_name = "TEST-NAME")]
        verified_test: Option<String>,
        #[arg(long)]
        reason: Option<String>,
    },
    /// List the misses.
    List {
        #[arg(long)]
        open: bool,
        #[arg(long, value_name = "PACKET-ID")]
        packet: Option<String>,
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
                kind: kind.matrix(),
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
            if readers.out_of_reach {
                println!("out-of-reach: readers detected");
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
            strict_clean,
            strict_model,
            max_file_bytes,
            max_tokens,
            out,
        } => {
            assemble::size(max_tokens)?;
            // The scan's files live in a directory of the cut's own, which is
            // removed when the cut ends, failed or not.
            let work = assemble::Workdir::new(&city, "build")?;
            let scan_path = work.path().join("scan.json");
            // Standard input is read once, for every stage of the cut.
            let question = work.question(&question)?;
            let args = scan::Args {
                kind: kind.matrix(),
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
                    strict_clean,
                    max_file_bytes,
                    max_tokens,
                    out,
                },
            )
            .map_err(|error| match &reply {
                Some(reply) => selector::keep_reply(&config, reply, error),
                None => error,
            })?;
            for line in summary.lines() {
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
            strict_clean,
            max_file_bytes,
            max_tokens,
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
                    strict_clean,
                    max_file_bytes,
                    max_tokens,
                    out,
                },
            )?;
            for line in summary.lines() {
                println!("{line}");
            }
            Ok(())
        }
        Act::Audit { packet_id, spec } => {
            for line in audit::run(&config, &packet_id, &spec)? {
                println!("{line}");
            }
            Ok(())
        }
        Act::Miss {
            act:
                MissAct::Add {
                    packet_id,
                    kind,
                    source,
                    material,
                    item,
                    cause,
                    note,
                },
        } => {
            let id = miss::add(
                env,
                &config,
                &miss::Add {
                    packet: &packet_id,
                    kind: &kind,
                    source: &source,
                    material: &material,
                    item: &item,
                    causes: &cause,
                    note: note.as_deref(),
                },
            )?;
            println!("miss: {id}");
            Ok(())
        }
        Act::Miss {
            act:
                MissAct::Close {
                    miss_id,
                    disposition,
                    fix_commit,
                    fix_repo,
                    verified_rerun,
                    verified_test,
                    reason,
                },
        } => {
            let closed = miss::close(
                env,
                &city,
                &config,
                &miss::Close {
                    miss: &miss_id,
                    disposition: &disposition,
                    fix_commit: fix_commit.as_deref(),
                    fix_repo: fix_repo.as_deref(),
                    verified_rerun: verified_rerun.as_deref(),
                    verified_test: verified_test.as_deref(),
                    reason: reason.as_deref(),
                },
            )?;
            println!("{closed}");
            Ok(())
        }
        Act::Miss {
            act: MissAct::List { open, packet },
        } => {
            for line in miss::list(&config, open, packet.as_deref())? {
                println!("{line}");
            }
            Ok(())
        }
        Act::Stats { since, kind, json } => {
            let since_days = since.as_deref().map(stats::parse_since).transpose()?;
            let report = stats::run(
                env,
                &config,
                &stats::Args {
                    since_days,
                    kind: kind.map(|kind| kind.matrix().name()),
                },
            )?;
            if json {
                println!("{}", report.to_json());
            } else {
                for line in report.lines() {
                    println!("{line}");
                }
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
