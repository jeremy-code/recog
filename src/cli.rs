use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(name = "recog", version, about)]
pub struct Opts {
    /// Files/directories to process. Defaults to stdin.
    pub files: Vec<PathBuf>,

    /// Write output to a file instead of stdout (single input only).
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    pub output: Option<PathBuf>,
}
