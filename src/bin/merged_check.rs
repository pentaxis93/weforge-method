//! Read-only publish gate: the recorded proposal is merged, as the forge says.

use std::process::ExitCode;

use weforge_method::{bridge, merged, version};

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    if let (Some(only), None) = (arguments.next(), arguments.next())
        && only == "--version"
    {
        println!("{}", version::line("weforge-merged-check"));
        return ExitCode::SUCCESS;
    }
    match merged::check(&bridge::current_env()) {
        Ok(()) => {
            println!("proposal merged; publish gate passed");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("merged-check: {message}");
            ExitCode::FAILURE
        }
    }
}
