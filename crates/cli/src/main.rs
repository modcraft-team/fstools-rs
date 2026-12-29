use std::process::ExitCode;

use clap::Parser;

pub fn main() -> ExitCode {
    match fstools_cli::run(fstools_cli::Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
