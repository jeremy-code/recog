use std::{path::PathBuf, process::ExitCode};

use thiserror::Error;

/// Result alias used across `jog`.
pub type Result<T> = std::result::Result<T, RecogError>;

/// Top-level error type for `jog`.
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
}

impl RecogError {
    /// Maps an error to a process exit code.
    #[must_use]
    pub const fn exit_code(&self) -> ExitCode {
        ExitCode::FAILURE
    }

    #[must_use]
    pub const fn from_io_error(error: std::io::Error, path: PathBuf) -> Self {
        Self::Io { path, source: error }
    }
}
