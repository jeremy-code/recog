use std::{fmt::Write as _, path::PathBuf, process::ExitCode};

use thiserror::Error;

/// Exit code returned when `--check` detects out-of-date generated output (matches `cog`).
const EXIT_CODE_CHECK_FAILED: u8 = 5;

/// Result alias used across `recog`.
pub type Result<T> = std::result::Result<T, RecogError>;

/// Top-level error type for `recog`.
#[derive(Debug, Error)]
pub enum RecogError {
    #[error("invalid CLI option: {0}")]
    InvalidOption(String),

    #[error("I/O error for {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("{file}:{line}: {message}")]
    Parse { file: String, line: usize, message: String },

    #[error("{file}:{line}: checksum mismatch (expected {expected}, got {actual})")]
    ChecksumMismatch { file: String, line: usize, expected: String, actual: String },

    #[error("{file}:{line}: missing checksum on non-empty generated output")]
    ChecksumMissing { file: String, line: usize },

    #[error("{file}:{line}: JavaScript error: {message}")]
    JsEval { file: String, line: usize, message: String },

    #[error("{file}:{line}: {message}")]
    UserError { file: String, line: usize, message: String },

    #[error("path escapes sandbox root: {0}")]
    SandboxViolation(PathBuf),

    #[error("{}", format_check_failed(.0))]
    CheckFailed(Vec<PathBuf>),
}

impl RecogError {
    /// Maps an error to a process exit code.
    #[must_use]
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::CheckFailed(_) => ExitCode::from(EXIT_CODE_CHECK_FAILED),
            _ => ExitCode::FAILURE,
        }
    }

    #[must_use]
    pub const fn from_io_error(error: std::io::Error, path: PathBuf) -> Self {
        Self::Io { path, source: error }
    }
}

fn format_check_failed(files: &[PathBuf]) -> String {
    if let [single] = files {
        return format!("{} is out of date", single.display());
    }
    let mut output = format!("{} files are out of date:", files.len());
    for path in files {
        let _ = write!(output, "\n  {}", path.display());
    }
    output
}
