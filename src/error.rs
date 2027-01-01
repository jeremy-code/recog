use std::{path::PathBuf, process::ExitCode};

use thiserror::Error;

use crate::error::RecogError::CheckError;

/// Exit code returned when `--check` detects out-of-date generated output (matches `cog`).
pub const EXIT_CODE_CHECK_FAILED: u8 = 5;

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

    #[error("check failed: {} file(s) out of date", .0.len())]
    CheckError(Vec<PathBuf>),
}

impl RecogError {
    /// Maps an error to a process exit code.
    #[must_use]
    pub fn exit_code(&self) -> ExitCode {
        match self {
            CheckError(_) => ExitCode::from(EXIT_CODE_CHECK_FAILED),
            _ => ExitCode::FAILURE,
        }
    }

    #[must_use]
    pub const fn from_io_error(error: std::io::Error, path: PathBuf) -> Self {
        Self::Io { path, source: error }
    }
}
