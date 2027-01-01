//! Port of `[cogapp/whiteutils.py](https://github.com/nedbat/cog/blob/v3.6.1/cogapp/whiteutils.py)`
//! for whitespace and comment-prefix normalization.

/// Returns the longest common leading whitespace prefix across all non-blank lines.
#[must_use]
pub fn common_whitespace_prefix<'a>(lines: &[&'a str]) -> &'a str {
    let mut prefix = None;

    for &line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let ws_len = line.bytes().take_while(|b| matches!(b, b' ' | b'\t')).count();
        let ws = &line[..ws_len];
        prefix = Some(prefix.map_or(ws, |current| shared_prefix(current, ws)));
    }
    prefix.unwrap_or("")
}

/// Strips the common leading whitespace prefix from `text`, outputting line endings as `\n`.
#[must_use]
pub fn dedent(text: &str) -> String {
    let lines = text.lines().collect::<Vec<_>>();
    let mut output = reindent_lines(&lines, common_whitespace_prefix(&lines), "");
    if text.ends_with('\n') && !lines.is_empty() {
        output.push('\n');
    }
    output
}

/// Strips the common leading whitespace prefix for each line in `lines`.
#[must_use]
pub fn dedent_lines<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let prefix = common_whitespace_prefix(lines);
    lines
        .iter()
        .map(
            |&line| {
                if line.trim().is_empty() { "" } else { line.strip_prefix(prefix).unwrap_or(line) }
            },
        )
        .collect()
}

/// Removes leading and trailing blank lines from `text`.
#[must_use]
pub fn trim_blank_lines(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|line| !line.trim().is_empty()).unwrap_or(lines.len());
    let end = lines.iter().rposition(|line| !line.trim().is_empty()).map_or(start, |idx| idx + 1);

    if start >= end {
        return String::new();
    }

    let mut out = lines[start..end].join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn reindent_lines(lines: &[&str], strip_prefix: &str, new_indent: &str) -> String {
    let mut output = String::new();
    for (idx, &line) in lines.iter().enumerate() {
        if idx > 0 {
            output.push('\n');
        }
        if line.trim().is_empty() {
            continue;
        }
        let stripped = line.strip_prefix(strip_prefix).unwrap_or(line);
        output.push_str(new_indent);
        output.push_str(stripped);
    }
    output
}

fn shared_prefix<'a>(a: &'a str, b: &str) -> &'a str {
    let end = a
        .char_indices()
        .zip(b.chars())
        .take_while(|((_, a), b)| a == b)
        .fold(0, |_, ((i, c), _)| i + c.len_utf8());
    &a[..end]
}

#[cfg(test)]
mod tests {
    use super::{common_whitespace_prefix, dedent, dedent_lines, trim_blank_lines};

    #[test]
    fn test_common_whitespace_prefix() {
        for (input, expected) in [
            (&["    a", "    b"][..], "    "),
            (&["  a", "    b"][..], "  "),
            (&["  a", "\tb"][..], ""),
            (&["    a", "", "   ", "\t", "    b"][..], "    "),
        ] {
            assert_eq!(common_whitespace_prefix(input), expected);
        }
    }

    #[test]
    fn test_dedent() {
        for (input, expected) in [
            ("    const x = 1;\n\n    recog.outl(x);", "const x = 1;\n\nrecog.outl(x);"),
            ("\t\ta\r\n\t\tb\r\n", "a\nb\n"),
            ("    a\n    b\n\n\n\n    c\n\n\n\n", "a\nb\n\n\n\nc\n\n\n\n"),
            ("    const x = 1;\n        recog.outl(x);", "const x = 1;\n    recog.outl(x);"),
            ("\ta\n\t\tb", "a\n\tb"),
        ] {
            assert_eq!(dedent(input), expected);
        }
    }

    #[test]
    fn test_dedent_lines() {
        for (input, expected) in [
            (&["    a", "    b"][..], &["a", "b"][..]),
            (&["  a", "    b"][..], &["a", "  b"][..]),
            (&["\t\ta", "\t\tb"][..], &["a", "b"][..]),
            (&["    a", "", "   ", "    b"][..], &["a", "", "", "b"][..]),
            (&["    a", "        b"][..], &["a", "    b"][..]),
            (&["a", "    b"][..], &["a", "    b"][..]),
            (&["", "   ", "\t"][..], &["", "", ""][..]),
            (&[][..], &[][..]),
        ] {
            assert_eq!(dedent_lines(input), expected);
        }
    }

    #[test]
    fn test_trim_blank_lines() {
        for (input, expected) in [
            ("\n   \nhello\nworld\n\n", "hello\nworld\n"),
            ("\nhello\n\n  \nworld\n", "hello\n\n  \nworld\n"),
            ("\nhello\nworld\n\n", "hello\nworld\n"),
            ("", ""),
            ("\n  \n\t\n", ""),
        ] {
            assert_eq!(trim_blank_lines(input), expected);
        }
    }
}
