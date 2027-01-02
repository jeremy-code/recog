use std::{fmt, path::PathBuf, str::FromStr};

use clap::Parser;

use crate::error::{RecogError, Result};

/// Default marker strings matching the `cog` specification.
pub const DEFAULT_START_MARKER: &str = "[[[recog";
pub const DEFAULT_END_CODE_MARKER: &str = "]]]";
pub const DEFAULT_END_OUT_MARKER: &str = "[[[end]]]";

/// Delimiter tokens recognized by the marker parser.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Markers {
    pub start: String,
    pub end_code: String,
    pub end_out: String,
}

impl Default for Markers {
    fn default() -> Self {
        Self {
            start: DEFAULT_START_MARKER.to_owned(),
            end_code: DEFAULT_END_CODE_MARKER.to_owned(),
            end_out: DEFAULT_END_OUT_MARKER.to_owned(),
        }
    }
}

impl FromStr for Markers {
    type Err = RecogError;

    fn from_str(s: &str) -> Result<Self> {
        let parts = s.split_whitespace().collect::<Vec<_>>();
        let [start, end_code, end_out] = parts.as_slice() else {
            return Err(RecogError::InvalidOption(format!(
                "--markers requires exactly 3 space-separated tokens, got {}",
                parts.len()
            )));
        };

        Ok(Self {
            start: (*start).to_owned(),
            end_code: (*end_code).to_owned(),
            end_out: (*end_out).to_owned(),
        })
    }
}

impl fmt::Display for Markers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.start, self.end_code, self.end_out)
    }
}

/// Single-binary static file code generator powered by Boa JavaScript.
#[derive(Clone, Debug, Default, Parser)]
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

    /// Write output to a file instead of stdout (single input only).
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    pub output: Option<PathBuf>,

    /// Allow `recog.readFile` / `recog.readJson` to read outside the current working directory.
    #[arg(long = "allow-outside-cwd")]
    pub allow_outside_cwd: bool,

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
