mod cli;

use clap::Parser;

use crate::cli::Opts;

#[expect(clippy::unnecessary_wraps, reason = "Implement error handling later")]
fn main() -> std::io::Result<()> {
    Opts::parse();
    Ok(())
}
