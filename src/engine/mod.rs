use crate::error::Result;

/// Abstraction over a per-file JavaScript runtime.
///
/// Keeping the parser coupled only to this trait allows swapping or testing alternative runtimes
/// (e.g., Boa vs. a mock engine in unit tests).
pub trait JsEngine {
    /// Injects a global string variable (used for `-D key=val`).
    ///
    /// # Errors
    /// Returns an error if the identifier cannot be initialized in the runtime.
    fn set_global_string(&mut self, name: &str, value: &str) -> Result<()>;

    /// Updates `recog.previous` before evaluating a generator block.
    fn set_previous(&mut self, previous: &str);

    /// Evaluates JavaScript source belonging to `filename`, starting at 1-based `line_offset`.
    ///
    /// # Errors
    /// Returns [`crate::error::RecogError::JsEval`] or [`crate::error::recogError::UserError`] on failure.
    fn eval(&mut self, code: &str, filename: &str, line_offset: usize) -> Result<()>;

    /// Returns the output emitted by `recog.out` / `recog.outl` during the last `eval`.
    fn take_output(&mut self) -> String;
}
