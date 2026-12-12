//! What should not ship, and what a venue or arXiv will not build.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::flatten::flatten;
use crate::project::Project;
use crate::strip::strip_comments;
use crate::tex::calls;

/// Extensions LaTeX tries for `\includegraphics` without one.
pub const GRAPHIC_EXTS: [&str; 5] = ["pdf", "png", "jpg", "jpeg", "eps"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    MissingInput,
    MissingGraphic,
    AbsolutePath,
    MissingBbl,
    TodoMarker,
    IdentityLink,
    IdentityEmail,
    Acknowledgments,
    AuthorBlock,
}

impl Rule {
    pub fn id(self) -> &'static str {
        match self {
            Self::MissingInput => "missing-input",
            Self::MissingGraphic => "missing-graphic",
            Self::AbsolutePath => "absolute-path",
            Self::MissingBbl => "missing-bbl",
            Self::TodoMarker => "todo-marker",
            Self::IdentityLink => "identity-link",
            Self::IdentityEmail => "identity-email",
            Self::Acknowledgments => "acknowledgments",
            Self::AuthorBlock => "author-block",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub file: PathBuf,
    pub line: usize,
    pub rule: Rule,
    pub message: String,
}

fn add(out: &mut Vec<Finding>, file: &Path, line: usize, rule: Rule, message: impl Into<String>) {
    out.push(Finding {
        file: file.to_path_buf(),
        line,
        rule,
        message: message.into(),
    });
}

/// Runs every rule. `anonymous` adds the double-blind rules (names, links, emails,
/// acknowledgments); leave it off for a camera-ready.
pub fn check(project: &Project, anonymous: bool) -> Result<Vec<Finding>, String> {
    let flat = flatten(project, false)?;
    let mut out = Vec::new();
    for (file, line, name) in &flat.missing {
        add(
            &mut out,
            file,
            *line,
            Rule::MissingInput,
            format!("\\input or \\include of {name:?} found no file. Fix the name or remove it."),
        );
    }
    let mut uses_bib = None;
    for file in &flat.files {
        let rel = project.rel(file);
        let raw = project.read(file)?;
        scan_lines(&raw, &rel, anonymous, &mut out);
        // Commands are read from the text without comments: a commented-out figure is not needed.
        let text = strip_comments(&raw);
        for c in calls(&text, "\\includegraphics") {
            if is_absolute(&c.arg) {
                add(
                    &mut out,
                    &rel,
                    c.line,
                    Rule::AbsolutePath,
                    format!(
                        "{:?} is an absolute path. Use a path inside the project.",
                        c.arg
                    ),
                );
            } else if project.resolve(&c.arg, &GRAPHIC_EXTS).is_none() {
                add(
                    &mut out,
                    &rel,
                    c.line,
                    Rule::MissingGraphic,
                    format!(
                        "No file for {:?} in the project (tried {}).",
                        c.arg,
                        GRAPHIC_EXTS.join(", ")
                    ),
                );
            }
        }
        for c in calls(&text, "\\input")
            .into_iter()
            .chain(calls(&text, "\\include"))
        {
            if is_absolute(&c.arg) {
                add(
                    &mut out,
                    &rel,
                    c.line,
                    Rule::AbsolutePath,
                    format!(
                        "{:?} is an absolute path. Use a path inside the project.",
                        c.arg
                    ),
                );
            }
        }
        if uses_bib.is_none() {
            uses_bib = calls(&text, "\\bibliography")
                .first()
                .map(|c| (rel.clone(), c.line));
        }
    }
    if let Some((file, line)) = uses_bib {
        let bbl = project.main.with_extension("bbl");
        if !bbl.is_file() {
            let name = bbl
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            add(
                &mut out,
                &file,
                line,
                Rule::MissingBbl,
                format!(
                    "arXiv does not run BibTeX; ship {name}. Build the paper once so it exists next to the main file."
                ),
            );
        }
    }
    out.sort_by(|a, b| (&a.file, a.line, a.rule.id()).cmp(&(&b.file, b.line, b.rule.id())));
    Ok(out)
}

fn is_absolute(name: &str) -> bool {
    name.starts_with('/') || name.starts_with('~') || name.as_bytes().get(1) == Some(&b':')
}

fn scan_lines(raw: &str, rel: &Path, anonymous: bool, out: &mut Vec<Finding>) {
    for (i, line) in raw.lines().enumerate() {
        let n = i + 1;
        if let Some(m) = ["\\todo", "TODO", "FIXME", "XXX"]
            .iter()
            .find(|m| line.contains(**m))
        {
            add(
                out,
                rel,
                n,
                Rule::TodoMarker,
                format!("Found {m}. Resolve it, or remove it before you ship."),
            );
        }
        if !anonymous {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        for host in [
            "github.com/",
            "gitlab.com/",
            "bitbucket.org/",
            "huggingface.co/",
            "linkedin.com/",
            "orcid.org/",
        ] {
            if lower.contains(host) {
                add(
                    out,
                    rel,
                    n,
                    Rule::IdentityLink,
                    format!(
                        "A link to {host} can name you. Use an anonymous mirror (for example anonymous.4open.science) for review."
                    ),
                );
            }
        }
        if has_email(line) {
            add(
                out,
                rel,
                n,
                Rule::IdentityEmail,
                "An email address can name you. Remove it for review.",
            );
        }
        if lower.contains("\\begin{ack}")
            || lower.contains("\\begin{acknowledgments}")
            || lower.contains("\\begin{acknowledgements}")
            || (lower.contains("\\section") && lower.contains("acknowledg"))
        {
            add(
                out,
                rel,
                n,
                Rule::Acknowledgments,
                "Acknowledgments name people and funders. Remove them for review.",
            );
        }
        if lower.contains("\\thanks{")
            || (lower.contains("\\author{") && !lower.contains("anonymous"))
        {
            add(
                out,
                rel,
                n,
                Rule::AuthorBlock,
                "This author block may list names. Check that the venue style hides it, or write Anonymous.",
            );
        }
    }
}

/// `name@host.tld` outside comments.
fn has_email(line: &str) -> bool {
    let code = crate::tex::code_part(line);
    code.split(|c: char| c.is_whitespace() || "{}()<>,;[]\"'".contains(c))
        .any(|w| {
            let Some((user, host)) = w.split_once('@') else {
                return false;
            };
            !user.is_empty()
                && user
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c))
                && host.contains('.')
                && !host.starts_with('.')
                && !host.ends_with('.')
                && host
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-".contains(c))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails() {
        assert!(has_email("Contact: {ada@lab.example.org}"));
        assert!(!has_email("\\@ and @handle and a@b"));
        assert!(!has_email("% ada@lab.org"));
    }
}
