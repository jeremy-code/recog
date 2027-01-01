use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(name = "recog", version, about)]
pub struct Opts {
    /// Files/directories to process. Defaults to stdin.
    pub files: Vec<PathBuf>,
}
