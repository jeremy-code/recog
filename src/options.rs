use std::path::PathBuf;

use crate::cli::Opts;
use crate::error::{RecogError, Result};

/// Resolved runtime configuration for `jog`.
#[derive(Clone, Debug, Default)]
pub struct RecogOptions {
    pub files: Vec<PathBuf>,
    pub output: Option<PathBuf>,
    pub hidden: bool,
    pub no_ignore: bool,
}

impl TryFrom<Opts> for RecogOptions {
    type Error = RecogError;

    fn try_from(cli: Opts) -> Result<Self> {
        if cli.output.is_some() && cli.files.len() > 1 {
            return Err(RecogError::InvalidOption(
                "-o/--output can only be used with a single input file or stdin".to_owned(),
            ));
        }

        Ok(Self {
            files: cli.files,
            output: cli.output,
            hidden: cli.hidden,
            no_ignore: cli.no_ignore,
        })
    }
}
