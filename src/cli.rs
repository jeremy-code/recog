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

    /// Include hidden files and directories when scanning recursively (still skips `.git`).
    #[arg(long = "hidden")]
    pub hidden: bool,

    /// Do not respect `.gitignore`, `.ignore`, or global ignore files when scanning recursively.
    #[arg(long = "no-ignore")]
    pub no_ignore: bool,
}
