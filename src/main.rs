mod cli;
mod runner;

use clap::Parser;

use crate::cli::Opts;

fn main() -> std::io::Result<()> {
    let options = Opts::parse();

    runner::run(&options)?;

    Ok(())
}
