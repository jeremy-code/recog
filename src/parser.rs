use std::borrow::Cow;

use memchr::memmem::Finder;

use crate::{
    engine::JsEngine,
    error::{RecogError, Result},
    options::RecogOptions,
    whitespace::dedent_lines,
};

/// A block of JavaScript code that starts with `[[[recog`.
#[derive(Debug)]
struct CodeBlock<'a> {
    start_line: usize,
    code_start_line: usize,
    /// The non-whitespace text that preceded `[[[recog` (e.g. `//`, `/*`, `#`).
    comment_delimiter: &'a str,
    code_lines: Vec<&'a str>,
}

#[derive(Debug)]
enum ParserState<'a> {
    /// Default state. Transitions to [`Self::InCode`] if `[[[recog` is seen.
    Outside,
    /// JavaScript code with leading comment prefix and/or indent. Transitions to [`Self::InOutput`] when `]]]` is seen.
    InCode(CodeBlock<'a>),
    /// Output of previous JavaScript code. Transitions to back to [`Self::Outside`] when finding `[[[end]]]]`.
    InOutput { code: CodeBlock<'a>, previous_output: String },
}

/// A delimiter for the end of a line. Exclusive Carriage Return is not present since it's very
/// uncommon and makes it easier to iterate through lines.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum LineEnding {
    /// Line Feed only (`\n`), common on Unix
    #[default]
    Lf,
    /// Carriage Return + Line Feed characters (`\r\n`), common on Windows
    Crlf,
}

impl LineEnding {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::Crlf => "\r\n",
        }
    }
}

/// Processes `input` through the `recog` marker state machine.
///
/// `engine_factory` is invoked lazily only when the first generator marker is found, allowing
/// untouched files to skip JS runtime initialization completely.
///
/// # Errors
/// Returns parse, checksum, or JavaScript evaluation errors.
#[expect(clippy::too_many_lines, reason = "3-state marker parser reads best inline")]
pub fn process_string<'a, E, F>(
    input: &'a str,
    filename: &str,
    options: &RecogOptions,
    mut engine_factory: F,
) -> Result<Cow<'a, str>>
where
    E: JsEngine,
    F: FnMut() -> Result<E>,
{
    // Fast-path byte scan: skip files containing no start marker without initializing Boa.
    let markers = &options.markers;
    if Finder::new(markers.start.as_bytes()).find(input.as_bytes()).is_none() {
        return Ok(Cow::Borrowed(input));
    }

    let line_ending = detect_line_ending(input);
    let mut output = String::with_capacity(input.len());
    let mut state = ParserState::Outside;
    let mut engine = None;

    for (idx, line) in input.split_inclusive('\n').enumerate() {
        let line_no = idx + 1;
        let (line_body, _) = strip_eol(line);

        state = match state {
            ParserState::Outside => {
                output.push_str(line);
                // `[[[recog` found; check if it is inline or the start of a code block.
                if let Some(start_pos) = line_body.find(&markers.start) {
                    // Any non-whitespace characters preceding the starting marker is the comment delimiter.
                    let comment_delimiter = line_body[..start_pos].trim();
                    let after_start = start_pos + markers.start.len();

                    if let Some(rel_end) = line_body[after_start..].find(&markers.end_code) {
                        // `[[[recog` precedes ``]]]`` in this line; switch to
                        // [`ParserState::InOutput`].
                        let inline_code = &line_body[after_start..after_start + rel_end];
                        ParserState::InOutput {
                            code: CodeBlock {
                                start_line: line_no,
                                code_start_line: line_no,
                                comment_delimiter,
                                code_lines: vec![inline_code],
                            },
                            previous_output: String::new(),
                        }
                    } else {
                        // Start of code block.
                        ParserState::InCode(CodeBlock {
                            start_line: line_no,
                            code_start_line: line_no + 1,
                            comment_delimiter,
                            code_lines: Vec::new(),
                        })
                    }
                } else {
                    ParserState::Outside
                }
            }
            ParserState::InCode(mut block) => {
                // Either someone is attempting to nest code blocks (for one layer deep, they should
                // use custom markers) or [`Markers::end_code`] is missing (i.e. `[[[recog [[[end]]]`).
                if line_body.contains(&markers.start) || line_body.contains(&markers.end_out) {
                    return Err(RecogError::Parse {
                        file: filename.to_owned(),
                        line: line_no,
                        message: "unexpected marker inside generator code block".to_owned(),
                    });
                }

                output.push_str(line);

                //  Line contains `]]]`, switch to [`ParserState::InOutput`].
                if line_body.contains(&markers.end_code) {
                    ParserState::InOutput { code: block, previous_output: String::new() }
                } else {
                    block.code_lines.push(line_body);
                    ParserState::InCode(block)
                }
            }
            ParserState::InOutput { code, mut previous_output } => {
                // `[[[end]]]` has been found; evaluate normalized code block as JavaScript.
                if line_body.contains(&markers.end_out) {
                    let engine = if let Some(previous_engine) = engine.as_mut() {
                        previous_engine
                    } else {
                        let new_engine = engine_factory()?;
                        engine.insert(new_engine)
                    };

                    let normalized_code =
                        normalize_code_lines(&code.code_lines, code.comment_delimiter);
                    engine.set_previous(&previous_output);
                    engine.eval(&normalized_code, filename, code.code_start_line)?;

                    let mut generated = set_line_ending(&engine.take_output(), line_ending);
                    if !generated.is_empty() && !generated.ends_with('\n') {
                        generated.push_str(line_ending.as_str());
                    }
                    output.push_str(&generated);
                    output.push_str(line);

                    ParserState::Outside
                } else if line_body.contains(&markers.start)
                    || line_body.contains(&markers.end_code)
                {
                    return Err(RecogError::Parse {
                        file: filename.to_owned(),
                        line: line_no,
                        message: format!(
                            "unexpected marker inside output block (missing `{}`)",
                            markers.end_out
                        ),
                    });
                } else {
                    previous_output.push_str(line);
                    ParserState::InOutput { code, previous_output }
                }
            }
        };
    }

    match state {
        ParserState::Outside => Ok(Cow::Owned(output)),
        ParserState::InCode(block) => Err(RecogError::Parse {
            file: filename.to_owned(),
            line: block.start_line,
            message: format!("unterminated generator block (missing `{}`)", markers.end_code),
        }),
        ParserState::InOutput { code, .. } => Err(RecogError::Parse {
            file: filename.to_owned(),
            line: code.start_line,
            message: format!("unterminated output block (missing `{}`)", markers.end_out),
        }),
    }
}

/// Dedent the lines. If all lines share the provided `comment_delimiter` (or `*` for `/*`), then
/// strip those as well. Return the normalized lines as a string.
fn normalize_code_lines(lines: &[&str], comment_delimiter: &str) -> String {
    let mut stripped = dedent_lines(lines);

    // If the opening marker was preceded by a comment delimiter (e.g. `//`, `#`, `--`, or `/*` ->
    // `*`) and every non-blank code line starts with that prefix, strip it and re-dedent.
    let prefix = if comment_delimiter == "/*" { "*" } else { comment_delimiter };
    let mut non_empty = stripped.iter().filter(|l| !l.is_empty());
    let has_prefix = !prefix.is_empty()
        && non_empty.clone().next().is_some()
        && non_empty.all(|l| l.starts_with(prefix));

    if has_prefix {
        for line in &mut stripped {
            if let Some(rest) = line.strip_prefix(prefix) {
                *line = rest;
            }
        }
        stripped = dedent_lines(&stripped);
    }

    let mut output = String::new();
    for (idx, &line) in stripped.iter().enumerate() {
        if idx > 0 {
            output.push('\n');
        }
        if !line.trim().is_empty() {
            output.push_str(line);
        }
    }
    output
}

/// Detects whether the string uses [`LineEnding::Lf`] or [`LineEnding::Crlf`] based on its first
/// line break.
fn detect_line_ending(input: &str) -> LineEnding {
    let bytes = input.as_bytes();
    match memchr::memchr(b'\n', bytes) {
        Some(pos) if pos > 0 && bytes[pos - 1] == b'\r' => LineEnding::Crlf,
        _ => LineEnding::Lf,
    }
}

/// Return the stripped leading newline from the line if it exists and the kind of [`LineEnding`] it
/// was (or `None` if there wasn't one).
fn strip_eol(line: &str) -> (&str, Option<LineEnding>) {
    line.strip_suffix("\r\n").map_or_else(
        || line.strip_suffix('\n').map_or((line, None), |body| (body, Some(LineEnding::Lf))),
        |body| (body, Some(LineEnding::Crlf)),
    )
}

/// If `line_ending` is [`LineEnding::Lf`], return the string as-is. Otherwise, convert any newlines
/// into carriage returns/line feed.
fn set_line_ending(text: &str, line_ending: LineEnding) -> String {
    match line_ending {
        LineEnding::Lf => text.to_owned(),
        // Preserve the original CRLF while updating the generated code's line breaks.
        LineEnding::Crlf => text.replace("\r\n", "\n").replace('\n', "\r\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::process_string;
    use crate::{engine::JsEngine, error::Result, options::RecogOptions};

    struct MockEngine {
        next_output: String,
        eval_count: usize,
    }

    impl JsEngine for MockEngine {
        fn set_global_string(&mut self, _name: &str, _value: &str) -> Result<()> {
            Ok(())
        }

        fn set_previous(&mut self, _previous: &str) {}

        fn eval(&mut self, _code: &str, _filename: &str, _line_offset: usize) -> Result<()> {
            self.eval_count += 1;
            Ok(())
        }

        fn take_output(&mut self) -> String {
            self.next_output.clone()
        }
    }

    #[test]
    fn test_skips_files_without_markers() -> Result<()> {
        let mut called = false;
        let options = RecogOptions::default();
        let engine_factory = || -> Result<MockEngine> {
            called = true;
            Ok(MockEngine { next_output: String::new(), eval_count: 0 })
        };

        let input = "Hello world!";
        let output = process_string(input, "plain.txt", &options, engine_factory)?;

        assert!(!called);
        assert!(matches!(output, std::borrow::Cow::Borrowed(_)));
        assert_eq!(output, input);
        Ok(())
    }

    #[test]
    fn test_replaces_output_between_markers() -> Result<()> {
        let mut called = false;
        let options = RecogOptions::default();
        let engine_factory = || -> Result<MockEngine> {
            called = true;
            Ok(MockEngine { next_output: "Hello from recog!".to_owned(), eval_count: 0 })
        };
        let input = r#"
            <-- [[[recog
            console.log("hello world");
            ]]] -->
            <!-- [[[end]]] -->
        "#;
        let expected = r#"
            <-- [[[recog
            console.log("hello world");
            ]]] -->
Hello from recog!
            <!-- [[[end]]] -->
        "#;
        let output = process_string(input, "plain.txt", &options, engine_factory)?;

        assert!(called);
        assert_eq!(output, expected);
        Ok(())
    }

    #[test]
    fn test_strips_comment_prefixes() -> Result<()> {
        let options = RecogOptions::default();
        let engine_factory = || -> Result<MockEngine> {
            Ok(MockEngine { next_output: "Hello from recog!".to_owned(), eval_count: 0 })
        };
        let cases = [
            (
                r#"
                    /* [[[recog
                     * console.log("hello world");
                     * ]]] --> */
                    /* [[[end]]] */
                "#,
                r#"
                    /* [[[recog
                     * console.log("hello world");
                     * ]]] --> */
Hello from recog!
                    /* [[[end]]] */
                "#,
            ),
            (
                r#"
                    # [[[recog
                    # console.log("hello world");
                    # ]]]
                    # [[[end]]]
                "#,
                r#"
                    # [[[recog
                    # console.log("hello world");
                    # ]]]
Hello from recog!
                    # [[[end]]]
                "#,
            ),
            (
                r#"
                    // [[[recog
                    // console.log("hello world");
                    // ]]]
                    // [[[end]]]
                "#,
                r#"
                    // [[[recog
                    // console.log("hello world");
                    // ]]]
Hello from recog!
                    // [[[end]]]
                "#,
            ),
        ];

        for (input, expected) in cases {
            let output = process_string(input, "plain.txt", &options, engine_factory)?;
            assert_eq!(output, expected);
        }
        Ok(())
    }
}
