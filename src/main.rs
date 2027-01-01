pub mod cli;
pub mod error;
pub mod options;
pub mod runner;
pub mod whitespace;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::Opts;
use crate::options::RecogOptions;

fn main() -> ExitCode {
    let options = match RecogOptions::try_from(Opts::parse()) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("recog: {err}");
            return err.exit_code();
        }
    };

    match runner::run(&options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("recog: {err}");
            err.exit_code()
        }
    }
}
