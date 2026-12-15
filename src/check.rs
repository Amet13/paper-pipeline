//! What should not ship, and what a venue or arXiv will not build.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::flatten::flatten;
use crate::project::Project;
use crate::strip::strip_comments;
use crate::tex::calls;
use crate::venue::{Mode, Venue};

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
    LeftoverComment,
    UnusedFile,
    VenueMode,
    VenueStyle,
}

/// Severity in the shared finding format (`paper-pipeline/finding/v1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The bundle would not build, or would leak identity.
    Error,
    /// Should not ship, but nothing breaks.
    Warning,
}

impl Rule {
    pub fn severity(self) -> Severity {
        match self {
            Self::TodoMarker | Self::LeftoverComment | Self::UnusedFile | Self::VenueStyle => {
                Severity::Warning
            }
            _ => Severity::Error,
        }
    }

    pub fn fix_hint(self) -> &'static str {
        match self {
            Self::MissingInput => "Fix the name in \\input or \\include, or remove it.",
            Self::MissingGraphic => "Add the graphic file or fix the \\includegraphics name.",
            Self::AbsolutePath => "Use a path relative to the project folder.",
            Self::MissingBbl => "Build the paper and copy the .bbl next to the main file.",
            Self::TodoMarker => "Resolve or remove the marker before shipping.",
            Self::IdentityLink => "Remove or anonymize the link for double-blind review.",
            Self::IdentityEmail => "Remove the email address for double-blind review.",
            Self::Acknowledgments => "Remove the acknowledgments for double-blind review.",
            Self::AuthorBlock => "Replace the author block with the venue's anonymous one.",
            Self::LeftoverComment => "Run `shipout flatten` or `pack` to drop comments.",
            Self::UnusedFile => "Delete the file or \\input it.",
            Self::VenueMode => "Switch the venue style option as the message says.",
            Self::VenueStyle => "Load the venue style file, or drop --venue.",
        }
    }

    pub fn docs_url(self) -> String {
        "https://github.com/Amet13/shipout#rules".to_string()
    }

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
            Self::LeftoverComment => "leftover-comment",
            Self::UnusedFile => "unused-file",
            Self::VenueMode => "venue-mode",
            Self::VenueStyle => "venue-style",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    /// Always `shipout` (the shared finding format names the tool).
    pub tool: &'static str,
    pub file: PathBuf,
    pub line: usize,
    pub rule: Rule,
    pub severity: Severity,
    pub fix_hint: &'static str,
    pub docs_url: String,
    pub message: String,
}

fn add(out: &mut Vec<Finding>, file: &Path, line: usize, rule: Rule, message: impl Into<String>) {
    out.push(Finding {
        tool: "shipout",
        file: file.to_path_buf(),
        line,
        severity: rule.severity(),
        fix_hint: rule.fix_hint(),
        docs_url: rule.docs_url(),
        rule,
        message: message.into(),
    });
}

/// Runs every rule. `anonymous` adds the double-blind rules (names, links, emails,
/// acknowledgments); leave it off for a camera-ready.
pub fn check(project: &Project, anonymous: bool) -> Result<Vec<Finding>, String> {
    check_with(project, anonymous, None)
}

/// Like [`check`], plus the style switch of `venue` when given: a review-mode style in a
/// camera-ready, or a camera-ready style in an anonymous submission.
pub fn check_with(
    project: &Project,
    anonymous: bool,
    venue: Option<Venue>,
) -> Result<Vec<Finding>, String> {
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
    unused_files(project, &flat.files, &mut out);
    if let Some(v) = venue {
        venue_findings(project, &flat.files, anonymous, v, &mut out)?;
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

fn venue_findings(
    project: &Project,
    files: &[PathBuf],
    anonymous: bool,
    venue: Venue,
    out: &mut Vec<Finding>,
) -> Result<(), String> {
    let want = if anonymous { Mode::Review } else { Mode::Final };
    for file in files {
        let text = project.read(file)?;
        if let Some(d) = venue.detect(&text) {
            if d.mode != want {
                let src = venue.source();
                add(
                    out,
                    &project.rel(file),
                    d.line,
                    Rule::VenueMode,
                    format!(
                        "The {} style is in {} mode. For {} use {} (rule from {}, checked {}).",
                        venue.id(),
                        if want == Mode::Final {
                            "review"
                        } else {
                            "camera-ready"
                        },
                        if anonymous {
                            "an anonymous submission"
                        } else {
                            "the camera-ready"
                        },
                        venue.switch(want),
                        src.url,
                        src.checked
                    ),
                );
            }
            return Ok(());
        }
    }
    add(
        out,
        &project.rel(&project.main),
        1,
        Rule::VenueStyle,
        format!(
            "No {} style file is loaded; expected {}.",
            venue.id(),
            venue.switch(want)
        ),
    );
    Ok(())
}

/// `.tex` files under the project that no `\input` or `\include` reaches. They would ship
/// (or confuse a reader) without being part of the paper. Bounded: depth 8, 5000 entries,
/// hidden folders and symlinks are skipped.
fn unused_files(project: &Project, used: &[PathBuf], out: &mut Vec<Finding>) {
    let used: Vec<PathBuf> = used.iter().filter_map(|p| p.canonicalize().ok()).collect();
    let mut stack = vec![(project.root.clone(), 0usize)];
    let mut seen = 0usize;
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            seen += 1;
            if seen > 5000 {
                return;
            }
            let path = e.path();
            let hidden = e.file_name().to_string_lossy().starts_with('.');
            let Ok(kind) = e.file_type() else { continue };
            if hidden || kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                if depth < 8 {
                    stack.push((path, depth + 1));
                }
            } else if path.extension().is_some_and(|x| x == "tex")
                && path.canonicalize().is_ok_and(|c| !used.contains(&c))
            {
                add(
                    out,
                    &project.rel(&path),
                    1,
                    Rule::UnusedFile,
                    "No \\input or \\include reaches this file. Delete it, or include it.",
                );
            }
        }
    }
}

fn is_absolute(name: &str) -> bool {
    name.starts_with('/') || name.starts_with('~') || name.as_bytes().get(1) == Some(&b':')
}

const MARKERS: [&str; 4] = ["\\todo", "TODO", "FIXME", "XXX"];

/// A comment that `todo-marker` already reports.
fn is_marker(comment: &str) -> bool {
    MARKERS.iter().any(|m| comment.contains(m))
}

fn scan_lines(raw: &str, rel: &Path, anonymous: bool, out: &mut Vec<Finding>) {
    // Comments stay readable in a source bundle (arXiv publishes it). One finding per file.
    let mut comments = (0usize, 0usize);
    for (i, line) in raw.lines().enumerate() {
        let code = crate::tex::code_part(line);
        if code.len() < line.len() && !is_marker(&line[code.len()..]) {
            if comments.0 == 0 {
                comments.1 = i + 1;
            }
            comments.0 += 1;
        }
    }
    if comments.0 > 0 {
        add(
            out,
            rel,
            comments.1,
            Rule::LeftoverComment,
            format!(
                "{} comment(s) would ship with the source. Run shipout pack, which drops them.",
                comments.0
            ),
        );
    }
    for (i, line) in raw.lines().enumerate() {
        let n = i + 1;
        if let Some(m) = MARKERS.iter().find(|m| line.contains(**m)) {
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
