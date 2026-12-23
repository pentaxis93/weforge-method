//! Read-only publish gate: the recorded proposal is merged, as the forge says,
//! or waits for its owner where the city's factory does not merge.

use std::process::ExitCode;

use weforge_method::merged::{self, Passed};
use weforge_method::{bridge, version};

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    if let (Some(only), None) = (arguments.next(), arguments.next())
        && only == "--version"
    {
        println!("{}", version::line("weforge-merged-check"));
        return ExitCode::SUCCESS;
    }
    match merged::check(&bridge::current_env()) {
        Ok(passed) => {
            println!(
                "{}; publish gate passed",
                match passed {
                    Passed::Merged => "proposal merged",
                    Passed::Proposed => "proposal waits for its owner",
                }
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("merged-check: {message}");
            ExitCode::FAILURE
        }
    }
}
