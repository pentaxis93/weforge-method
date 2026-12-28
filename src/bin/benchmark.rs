//! Measure what the city spends on coordinating its own work.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::benchmark::counts::{Args, run};
use weforge_method::benchmark::session;
use weforge_method::benchmark::trace::{self, median, nearest_rank};
use weforge_method::benchmark::watch;
use weforge_method::calls::find_city;
use weforge_method::clock::Utc;

#[derive(Parser)]
#[command(
    name = "weforge-benchmark",
    version = weforge_method::version::commit_and_version(),
    about = "Measure what the city spends on coordinating its own work."
)]
struct Cli {
    #[command(subcommand)]
    verb: Verb,
}

#[derive(Subcommand)]
enum Verb {
    /// Print tick and patrol figures and the other phases over an inclusive span.
    ///
    /// Count tick cycles of every trigger; cycles without a phase count as ticks
    /// for older traces. Print `tick <count> median <seconds> p95 <seconds>`,
    /// `patrol <count> median <seconds>`, then sorted
    /// `phase <name> <count> <summed seconds> <median seconds>` lines for the
    /// other phases. An empty set has unknown statistics; an unreadable trace
    /// exits 1. Both bounds include cycles ending at that time.
    Ticks {
        /// The city whose controller trace is read.
        #[arg(long, value_name = "DIR")]
        city: PathBuf,
        /// The first cycle end time to include, as RFC3339.
        #[arg(long, value_name = "TIME", value_parser = parse_bound)]
        from: Utc,
        /// The last cycle end time to include, as RFC3339.
        #[arg(long, value_name = "TIME", value_parser = parse_bound)]
        to: Utc,
    },
    /// Count the config loads of the measured gc commands, one line each:
    /// `<what> <n>`, or `<what> unknown` for a command that wrote no load line.
    Counts {
        /// The city whose commands are run.
        #[arg(long, value_name = "DIR")]
        city: PathBuf,
        /// The bead `gc bd show` reads.
        #[arg(long, value_name = "BEAD")]
        bead: String,
        /// Also run the hook pair once under the benchmark's session and count
        /// the bd processes each hook's tree starts, as `hook-mail-check-bd`
        /// and `hook-nudge-drain-bd`; needs `session create` made first.
        #[arg(long)]
        hook: bool,
        /// Also count the supervisor's bd children over this many patrol
        /// intervals of the city, as `supervisor-bd` and
        /// `supervisor-bd-per-tick`; for a scratch city whose ticks finish
        /// within their patrol.
        #[arg(long, value_name = "N")]
        ticks: Option<u32>,
    },
    /// Report performance breaches and stop rules to the Mayor, and their clears.
    ///
    /// Performance breaches are the last hour's tick p95 above 90 seconds, an
    /// unreadable or empty tick trace, hook timeouts since the last run, and
    /// an unreadable event log or a gap in its history.
    ///
    /// Stop rules, each with its own episode and mail key:
    ///
    /// - supervisor-exits: two nonclean exits in 24 hours or three in seven
    ///   days. One exit is reported.
    ///
    /// - tick-stalled: no tick of any trigger in three patrol intervals.
    ///
    /// - metrics-spooled: a file modified since the last run under
    ///   ~/.gc/product-usage/queue or inflight, or an unreadable spool.
    ///
    /// - journal-unreadable: the supervisor's user journal cannot be read
    ///   (`GC_SUPERVISOR_SYSTEMD_UNIT`, defaulting to `gascity`); this is a
    ///   breach, never evidence that journal-based rules cleared.
    ///
    /// Each stop mails on entry and clear, independently of a performance breach.
    /// Read the trace, event tail, journal and spool; gc calls only deliver
    /// notifications. The Mayor acts on stop reports.
    Watch {
        /// Mark a planned supervisor restart window before the restart.
        /// Exclude exits from now through this many minutes from the counts.
        /// Must be greater than zero; records the window without observing or
        /// sending mail. Cannot be combined with --order.
        #[arg(long, value_name = "MINUTES", conflicts_with = "order")]
        planned_restart: Option<u64>,
        /// The city whose files are read; else `GC_CITY`.
        #[arg(long, value_name = "DIR")]
        city: Option<PathBuf>,
        /// Run as the order does: only where `WEFORGE_BENCHMARK` is `on`.
        #[arg(long)]
        order: bool,
    },
    /// The benchmark's session, the identity `counts --hook` runs under.
    Session {
        #[command(subcommand)]
        action: SessionAction,
    },
}

#[derive(Subcommand)]
enum SessionAction {
    /// Make the session's bead once in the city's store and keep its ID; with
    /// the ID kept, make nothing and check the bead is still there.
    Create {
        /// The city whose store holds the bead.
        #[arg(long, value_name = "DIR")]
        city: PathBuf,
    },
}

/// Normalize a command bound's RFC3339 offset without changing the trace clock.
fn parse_bound(text: &str) -> Result<Utc, String> {
    let text = text.replace('t', "T").replace('z', "Z");
    if text.ends_with('Z') {
        return Utc::parse(&text).map_err(|error| error.to_string());
    }
    let invalid = || format!("not an RFC3339 time: {text:?}");
    let at = text
        .rfind(['+', '-'])
        .filter(|at| *at >= 19)
        .ok_or_else(invalid)?;
    let offset = &text.as_bytes()[at..];
    if offset.len() != 6
        || offset[3] != b':'
        || ![offset[1], offset[2], offset[4], offset[5]]
            .iter()
            .all(u8::is_ascii_digit)
    {
        return Err(invalid());
    }
    let hours = u64::from(offset[1] - b'0') * 10 + u64::from(offset[2] - b'0');
    let minutes = u64::from(offset[4] - b'0') * 10 + u64::from(offset[5] - b'0');
    if hours > 23 || minutes > 59 {
        return Err(invalid());
    }
    let local = Utc::parse(&format!("{}Z", &text[..at])).map_err(|error| error.to_string())?;
    let seconds = hours * 3600 + minutes * 60;
    let utc = if offset[0] == b'+' {
        local.0.checked_sub(seconds)
    } else {
        local.0.checked_add(seconds)
    };
    utc.map(Utc).ok_or_else(invalid)
}

fn number(value: Option<f64>) -> String {
    value.map_or_else(|| "unknown".into(), |value| value.to_string())
}

fn ticks(city: PathBuf, from: Utc, to: Utc) -> i32 {
    let mut cycles = match trace::cycles_between(&city.join(".gc").join(trace::ROOT), from, to) {
        Ok(cycles) => cycles,
        Err(error) => {
            eprintln!("ticks: {error}");
            return 1;
        }
    };
    cycles.tick.sort_by(f64::total_cmp);
    cycles.patrol.sort_by(f64::total_cmp);
    println!(
        "tick {} median {} p95 {}",
        cycles.tick.len(),
        number(median(&cycles.tick)),
        number(nearest_rank(&cycles.tick, 0.95))
    );
    println!(
        "patrol {} median {}",
        cycles.patrol.len(),
        number(median(&cycles.patrol))
    );
    for (name, mut phase) in cycles.mix {
        phase.durations.sort_by(f64::total_cmp);
        println!(
            "phase {name} {} {} {}",
            phase.count,
            phase.seconds,
            number(median(&phase.durations))
        );
    }
    0
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let status = match cli.verb {
        Verb::Ticks { city, from, to } => ticks(city, from, to),
        Verb::Counts {
            city,
            bead,
            hook,
            ticks,
        } => run(
            Args {
                city,
                bead,
                hook,
                ticks,
            },
            &env,
        ),
        Verb::Watch {
            city,
            order,
            planned_restart,
        } => match find_city(city, &env) {
            Ok(city) => match planned_restart {
                Some(minutes) => match watch::planned_restart(&city, &env, minutes) {
                    Ok(()) => {
                        println!("planned: restart window {minutes} minutes");
                        0
                    }
                    Err(error) => {
                        eprintln!("watch: {error}");
                        1
                    }
                },
                None => watch::run(watch::Args { city, order }, &env),
            },
            Err(error) => {
                eprintln!("watch: {error}");
                2
            }
        },
        Verb::Session {
            action: SessionAction::Create { city },
        } => session::run(&city, &env),
    };
    ExitCode::from(status as u8)
}
