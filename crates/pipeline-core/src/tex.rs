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

/// Environments LaTeX does not typeset as text (or drops altogether).
const SKIPPED_ENVS: [&str; 8] = [
    "verbatim",
    "verbatim*",
    "Verbatim",
    "Verbatim*",
    "lstlisting",
    "lstlisting*",
    "minted",
    "comment",
];

/// `text` with everything LaTeX does not typeset as text blanked out: comments, verbatim-like
/// environments, the `comment` environment, `\verb|..|`, `\iffalse..\fi` and whatever follows
/// `\end{document}`. Byte offsets and line breaks stay the same, so a range found in the result
/// is also a range of `text`. A block that is never closed is kept: better to read too much
/// than to skip text without saying so.
pub fn mask(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    let mut i = 0;
    while i < bytes.len() {
        let skip_to = match bytes[i] {
            b'%' => line_end(text, i),
            b'\\' => {
                let name = command_name(text, i + 1);
                if name.is_empty() {
                    i += 2;
                    continue;
                }
                let after = i + 1 + name.len();
                if let Some(end) = hidden_until(text, name, after) {
                    end
                } else {
                    i = url_end(text, name, after).unwrap_or(after);
                    continue;
                }
            }
            _ => {
                i += 1;
                continue;
            }
        };
        out.push_str(&text[kept..i]);
        for c in text[i..skip_to].chars() {
            if matches!(c, '\n' | '\r') {
                out.push(c);
            } else {
                out.extend(std::iter::repeat_n(' ', c.len_utf8()));
            }
        }
        kept = skip_to;
        i = skip_to;
    }
    out.push_str(&text[kept..]);
    out
}

fn line_end(text: &str, from: usize) -> usize {
    text[from..].find('\n').map_or(text.len(), |p| from + p)
}

/// The letters (and `@`) of a command name that starts at `at`.
fn command_name(text: &str, at: usize) -> &str {
    let bytes = text.as_bytes();
    let mut end = at;
    while bytes
        .get(end)
        .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'@')
    {
        end += 1;
    }
    text.get(at..end).unwrap_or("")
}

/// Where the hidden text ends when the command `name` (whose name stops at `after`) starts some.
fn hidden_until(text: &str, name: &str, after: usize) -> Option<usize> {
    match name {
        "begin" => {
            let env = &text[group(text, after)?];
            if !SKIPPED_ENVS.contains(&env) {
                return None;
            }
            let end = format!("\\end{{{env}}}");
            text[after..].find(&end).map(|p| after + p + end.len())
        }
        "end" => (&text[group(text, after)?] == "document").then_some(text.len()),
        "iffalse" => iffalse_end(text, after),
        "verb" | "lstinline" => {
            let start = after + usize::from(text[after..].starts_with('*'));
            let delim = text[start..].chars().next()?;
            if delim.is_whitespace() || (name == "lstinline" && matches!(delim, '{' | '[')) {
                return None;
            }
            let body = start + delim.len_utf8();
            let stop = line_end(text, start);
            Some(
                text.get(body..stop)
                    .and_then(|t| t.find(delim))
                    .map_or(stop, |p| body + p + delim.len_utf8()),
            )
        }
        _ => None,
    }
}

/// The end of the `\fi` or `\else` that closes an `\iffalse`, with nested conditionals counted.
fn iffalse_end(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 1;
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => i = line_end(text, i),
            b'\\' => {
                let name = command_name(text, i + 1);
                i += 1 + name.len().max(1);
                match name {
                    "fi" => depth -= 1,
                    "else" if depth == 1 => depth = 0,
                    // `\iff` is a symbol; `\ifthenelse{` and etoolbox's `\ifbool{` take no `\fi`.
                    n if n.starts_with("if") && n != "iff" && bytes.get(i) != Some(&b'{') => {
                        depth += 1;
                    }
                    _ => {}
                }
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => i += 1,
        }
    }
    None
}

/// The end of the address in `\url{..}` and friends, where `%` is not a comment.
fn url_end(text: &str, name: &str, after: usize) -> Option<usize> {
    if !matches!(name, "url" | "href" | "path" | "nolinkurl") {
        return None;
    }
    let end = group(text, after)?.end;
    (end < line_end(text, after)).then_some(end)
}

/// Calls `f(line number, byte offset of the line, line)` for every line of [`mask`]ed text.
pub fn each_code_line(text: &str, mut f: impl FnMut(usize, usize, &str)) {
    let mut offset = 0;
    for (n, line) in mask(text).split_inclusive('\n').enumerate() {
        f(n + 1, offset, line);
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
        seen.retain(|(_, code)| !code.is_empty());
        assert_eq!(seen, [(1, "a".into()), (5, "b".into()), (6, "c".into())]);
    }

    fn visible(t: &str) -> String {
        let m = mask(t);
        assert_eq!(m.len(), t.len(), "offsets must not move");
        assert_eq!(m.matches('\n').count(), t.matches('\n').count());
        m.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn mask_hides_only_what_is_not_typeset() {
        for (tex, want) in [
            ("a \\verb|x{| b", "a b"),
            ("a \\verb\u{a7}x\u{a7} b % \u{e9}", "a b"),
            ("\\verbatiminput{f} b", "\\verbatiminput{f} b"),
            ("a \\lstinline!%! b", "a b"),
            ("a\n\\begin{comment}\nx\n\\end{comment}\nb", "a b"),
            ("a \\iffalse x \\ifx y \\fi $\\iff$ z \\fi b", "a b"),
            ("a \\iffalse x \\else y \\fi b", "a y \\fi b"),
            ("a \\end{document} b", "a"),
            ("\\url{h/%20x} b % c", "\\url{h/%20x} b"),
            ("50\\% a \\\\% b", "50\\% a \\\\"),
            // Never closed: kept.
            ("a \\iffalse b", "a \\iffalse b"),
            ("a \\begin{verbatim} b", "a \\begin{verbatim} b"),
            ("a \\", "a \\"),
        ] {
            assert_eq!(visible(tex), want, "{tex:?}");
        }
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
