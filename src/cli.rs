use std::path::PathBuf;

use clap::Parser;

use crate::{
    error::{RecogError, Result},
    options::Markers,
};

#[derive(Parser)]
#[command(name = "recog", version, about)]
#[expect(clippy::struct_excessive_bools, reason = "CLI flag struct mirrors cog flags")]
pub struct RecogOptions {
    /// Files/directories to process. Defaults to stdin.
    pub files: Vec<PathBuf>,

    /// Replace input files in-place.
    #[arg(short = 'r', long = "replace", conflicts_with = "output")]
    pub replace: bool,

    /// Check that files would not change; exits with status 5 on drift.
    #[arg(long = "check", conflicts_with_all = ["replace", "output"])]
    pub check: bool,

    /// Checksum generated output to guard against manual edits.
    #[arg(short = 'c', long = "checksum")]
    pub checksum: bool,

    /// Delete generator code from the output, keeping only generated text.
    #[arg(short = 'd', long = "delete-code")]
    pub delete_code: bool,

    /// Define a global string variable (`NAME=VAL`) available to generator code.
    #[arg(short = 'D', value_name = "NAME=VAL", value_parser = parse_global)]
    pub globals: Vec<(String, String)>,

    /// JavaScript prologue evaluated once before the first block in each file.
    #[arg(short = 'p', long = "prologue", value_name = "JS")]
    pub prologue: Option<String>,

    /// Three space-separated custom markers: `"START END_CODE END_OUT"`.
    #[arg(long = "markers", value_name = "MARKERS", default_value_t = Markers::default())]
    pub markers: Markers,

    /// Allow `recog.readFile` / `recog.readJson` to read outside the current working directory.
    #[arg(long = "allow-outside-cwd")]
    pub allow_outside_cwd: bool,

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

fn parse_global(s: &str) -> std::result::Result<(String, String), String> {
    let Some((key, value)) = s.split_once('=') else {
        return Err(format!("-D expects NAME=VAL, got `{s}`"));
    };
    if key.is_empty() {
        return Err(format!("-D variable name cannot be empty in `{s}`"));
    }
    Ok((key.to_string(), value.to_string()))
}

impl RecogOptions {
    /// # Errors
    /// Returns invalid option errors.
    pub fn validate(self) -> Result<Self> {
        if self.output.is_some() && self.files.len() > 1 {
            return Err(RecogError::InvalidOption(
                "-o/--output can only be used with a single input file or stdin".to_owned(),
            ));
        }

        Ok(self)
    }
}
