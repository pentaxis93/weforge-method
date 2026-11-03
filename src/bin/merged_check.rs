//! Read-only publish gate: the recorded proposal is merged at the tested head.

use std::process::ExitCode;

use weforge_method::{bridge, merged};

fn main() -> ExitCode {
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
