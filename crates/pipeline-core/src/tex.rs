//! A small reader for the parts of LaTeX the pipeline tools need: comments, `{...}` groups and commands
//! with one argument. It does not expand macros.

use std::ops::Range;

/// The part of `line` before an unescaped `%`.
pub fn code_part(line: &str) -> &str {
    let mut backslashes = 0;
    for (i, c) in line.char_indices() {
        match c {
            '\\' => backslashes += 1,
            '%' if backslashes % 2 == 0 => return &line[..i],
            _ => backslashes = 0,
        }
    }
    line
}

/// `text` with every `%` comment removed (`\%` kept) and the line structure kept.
pub fn strip_comments(text: &str) -> String {
    text.split('\n')
        .map(code_part)
        .collect::<Vec<_>>()
        .join("\n")
}

const VERBATIM: [&str; 4] = ["verbatim", "lstlisting", "minted", "Verbatim"];

/// Calls `f(line number, byte offset of the line, code part)` for every line. Comments, text
/// inside verbatim-like environments and everything from `\verb` on are left out.
pub fn each_code_line(text: &str, mut f: impl FnMut(usize, usize, &str)) {
    let mut offset = 0;
    let mut inside: Option<&str> = None;
    for (n, line) in text.split_inclusive('\n').enumerate() {
        let mut code = code_part(line);
        if let Some(env) = inside {
            if code.contains(&format!("\\end{{{env}}}")) {
                inside = None;
            }
        } else if let Some(env) = VERBATIM
            .iter()
            .find(|e| code.contains(&format!("\\begin{{{e}}}")))
        {
            if !code.contains(&format!("\\end{{{env}}}")) {
                inside = Some(env);
            }
        } else {
            if let Some(i) = code.find("\\verb") {
                code = &code[..i];
            }
            f(n + 1, offset, code);
        }
        offset += line.len();
    }
}

/// The inner byte range of the `{...}` group that starts at `start`.
pub fn group(text: &str, start: usize) -> Option<Range<usize>> {
    delimited(text, start, b'{', b'}')
}

fn delimited(text: &str, start: usize, open: u8, close: u8) -> Option<Range<usize>> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&open) {
        return None;
    }
    let mut depth = 0usize;
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            c if c == open => depth += 1,
            c if c == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(start + 1..i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// One use of a command with a `{...}` argument, for example `\input{sections/intro}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub line: usize,
    /// The whole call from the backslash to the closing brace.
    pub span: Range<usize>,
    /// The text inside the braces, trimmed.
    pub arg: String,
}

/// Every call of `name` (for example `\\input`) outside comments. An optional `[...]` before the
/// braces is allowed. `\\inputx` is not a call of `\\input`.
pub fn calls(text: &str, name: &str) -> Vec<Call> {
    let mut out = Vec::new();
    each_code_line(text, |line, offset, code| {
        let mut from = 0;
        while let Some(p) = code[from..].find(name) {
            let at = from + p;
            from = at + name.len();
            let mut i = offset + at + name.len();
            if text[i..].chars().next().is_some_and(char::is_alphabetic) {
                continue;
            }
            while text[i..].starts_with(' ') {
                i += 1;
            }
            if text[i..].starts_with('[') {
                match delimited(text, i, b'[', b']') {
                    Some(r) => i = r.end + 1,
                    None => continue,
                }
            }
            while text[i..].starts_with(' ') {
                i += 1;
            }
            if let Some(g) = group(text, i) {
                out.push(Call {
                    line,
                    span: offset + at..g.end + 1,
                    arg: text[g].trim().to_string(),
                });
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn code_lines_skip_verbatim_and_verb() {
        let t = "a\n\\begin{verbatim}\n\\input{x}\n\\end{verbatim}\nb \\verb|\\input{y}|\nc\n";
        let mut seen = Vec::new();
        super::each_code_line(t, |n, _, code| seen.push((n, code.trim().to_string())));
        assert_eq!(seen, [(1, "a".into()), (5, "b".into()), (6, "c".into())]);
    }

    use super::*;

    #[test]
    fn calls_skip_comments_and_longer_names() {
        let t =
            "\\input{a}\n% \\input{b}\n\\inputx{c} \\input {d}\n\\includegraphics[width=3cm]{f/x}";
        let c = calls(t, "\\input");
        assert_eq!(
            c.iter().map(|c| c.arg.as_str()).collect::<Vec<_>>(),
            ["a", "d"]
        );
        let g = calls(t, "\\includegraphics");
        assert_eq!(g[0].arg, "f/x");
        assert_eq!(g[0].line, 4);
        assert_eq!(&t[g[0].span.clone()], "\\includegraphics[width=3cm]{f/x}");
    }

    #[test]
    fn strip_comments_keeps_lines() {
        assert_eq!(
            strip_comments("a % b\n50\\% c\n\\\\% d"),
            "a \n50\\% c\n\\\\"
        );
    }

    #[test]
    fn escaped_percent() {
        assert_eq!(code_part("50\\% x % c"), "50\\% x ");
        assert_eq!(code_part("a \\\\% c"), "a \\\\");
    }
}
