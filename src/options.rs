use std::fmt;
use std::str::FromStr;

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
