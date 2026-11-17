//! Move open repository parts between Beads stores using bd 1.3.2.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::move_parts::{MoveError, Store, move_parts};

#[derive(Parser)]
#[command(
    name = "weforge-move-parts",
    version = weforge_method::version::commit_and_version(),
    about = "Move open repository parts between Beads stores using bd 1.3.2."
)]
struct Cli {
    #[arg(long = "from", value_name = "BEADS_DIR", overrides_with = "source")]
    source: PathBuf,
    #[arg(long = "to", value_name = "BEADS_DIR", overrides_with = "target")]
    target: PathBuf,
    #[arg(long, value_name = "REPOSITORY", overrides_with = "member")]
    member: String,
    #[arg(long)]
    dry_run: bool,
}

fn run(cli: &Cli) -> Result<i32, MoveError> {
    let stop_after = match std::env::var("MOVE_PARTS_STOP_AFTER_CREATES") {
        Ok(value) => value
            .trim()
            .parse::<usize>()
            .map_err(|_| MoveError(format!("invalid literal for int(): '{value}'")))?,
        Err(_) => 0,
    };
    move_parts(
        &Store::new(&cli.source)?,
        &Store::new(&cli.target)?,
        &cli.member,
        cli.dry_run,
        stop_after,
    )
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(status) => ExitCode::from(status as u8),
        Err(error) => {
            eprintln!("move-parts: {error}");
            ExitCode::from(1)
        }
    }
}
