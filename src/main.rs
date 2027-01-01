pub mod cli;
pub mod error;
pub mod runner;

use clap::Parser;

use crate::cli::Opts;
use crate::error::Result;

fn main() -> Result<()> {
    let options = Opts::parse();

    runner::run(&options)?;

    Ok(())
}
