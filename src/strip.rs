//! Removing comments without changing what LaTeX typesets.

use crate::tex::code_part;

/// Environments whose content is printed as written, so a `%` inside is not a comment.
const VERBATIM: [&str; 6] = [
    "verbatim",
    "Verbatim",
    "lstlisting",
    "minted",
    "verbatim*",
    "alltt",
];

/// Drops comments. A line that had code and a comment keeps a bare `%` (it already swallowed
/// the line break, so the typeset text is the same); a line with only a comment is removed;
/// the `comment` environment is removed. Verbatim environments and `\verb` are left alone.
pub fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut verbatim: Option<&str> = None;
    let mut in_comment_env = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if in_comment_env {
            if trimmed.starts_with("\\end{comment}") {
                in_comment_env = false;
            }
            continue;
        }
        if let Some(env) = verbatim {
            out.push_str(line);
            if trimmed.contains(&format!("\\end{{{env}}}")) {
                verbatim = None;
            }
            continue;
        }
        if trimmed.starts_with("\\begin{comment}") {
            in_comment_env = true;
            continue;
        }
        if let Some(env) = VERBATIM
            .iter()
            .find(|e| line.contains(&format!("\\begin{{{e}}}")))
        {
            // `\begin{verbatim}x\end{verbatim}` on one line is already closed.
            let begin = line.find(&format!("\\begin{{{env}}}")).unwrap_or(0);
            if !line[begin..].contains(&format!("\\end{{{env}}}")) {
                verbatim = Some(env);
            }
            out.push_str(line);
            continue;
        }
        if line.contains("\\verb") {
            // An inline \verb may hold a percent sign: keep such lines untouched.
            out.push_str(line);
            continue;
        }
        let code = code_part(line);
        if code.len() == line.len() {
            out.push_str(line);
        } else if code.trim().is_empty() {
            // The whole line was a comment.
        } else {
            out.push_str(code.trim_end());
            out.push('%');
            if line.ends_with('\n') {
                out.push('\n');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_line_and_trailing_comments() {
        let t = "% top\nHello % secret\n50\\% stays\n  % indented\nend\n";
        assert_eq!(strip_comments(t), "Hello%\n50\\% stays\nend\n");
    }

    #[test]
    fn keeps_verbatim_and_verb() {
        let t = "\\begin{verbatim}\n% not a comment\n\\end{verbatim}\n\\verb|%| x\ny % c\n";
        assert_eq!(
            strip_comments(t),
            "\\begin{verbatim}\n% not a comment\n\\end{verbatim}\n\\verb|%| x\ny%\n"
        );
    }

    #[test]
    fn drops_comment_environment() {
        let t = "a\n\\begin{comment}\nsecret\n\\end{comment}\nb\n";
        assert_eq!(strip_comments(t), "a\nb\n");
    }

    #[test]
    fn last_line_without_newline() {
        assert_eq!(strip_comments("a % c"), "a%");
    }
}
