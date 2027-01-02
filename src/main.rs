pub mod checksum;
pub mod engine;
pub mod error;
pub mod options;
pub mod parser;
pub mod runner;
pub mod whitespace;

use std::process::ExitCode;

use clap::Parser;

use crate::options::RecogOptions;

fn main() -> ExitCode {
    match runner::run(&RecogOptions::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("jog: {err}");
            err.exit_code()
        }
    }
}
