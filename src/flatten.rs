//! Inlining `\input` and `\include` into one file.

use std::path::{Path, PathBuf};

use crate::project::Project;
use crate::strip::strip_comments;
use crate::tex::calls;

const MAX_DEPTH: usize = 20;
const MAX_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug)]
pub struct Flat {
    pub text: String,
    /// Every file that went into `text`, main first.
    pub files: Vec<PathBuf>,
    /// `\input` and `\include` names that were not found; the command is left in place.
    pub missing: Vec<(PathBuf, usize, String)>,
}

pub fn flatten(project: &Project, strip: bool) -> Result<Flat, String> {
    let mut flat = Flat {
        text: String::new(),
        files: Vec::new(),
        missing: Vec::new(),
    };
    let mut stack = Vec::new();
    flat.text = expand(
        project,
        &project.main,
        strip,
        &mut stack,
        &mut flat.files,
        &mut flat.missing,
    )?;
    Ok(flat)
}

type Missing = Vec<(PathBuf, usize, String)>;

fn expand(
    project: &Project,
    file: &Path,
    strip: bool,
    stack: &mut Vec<PathBuf>,
    files: &mut Vec<PathBuf>,
    missing: &mut Missing,
) -> Result<String, String> {
    let real = file
        .canonicalize()
        .map_err(|e| format!("{}: {e}", file.display()))?;
    if stack.contains(&real) {
        return Err(format!(
            "{} includes itself (through {}). Break the cycle.",
            project.rel(&real).display(),
            project.rel(stack.last().unwrap_or(&real)).display()
        ));
    }
    if stack.len() >= MAX_DEPTH {
        return Err(format!(
            "More than {MAX_DEPTH} levels of \\input. Is there a cycle?"
        ));
    }
    if !files.contains(&real) {
        files.push(real.clone());
    }
    let mut text = project.read(&real)?;
    if strip {
        text = strip_comments(&text);
    }
    stack.push(real.clone());
    let mut all: Vec<_> = calls(&text, "\\input")
        .into_iter()
        .map(|c| (c, false))
        .collect();
    all.extend(calls(&text, "\\include").into_iter().map(|c| (c, true)));
    all.sort_by_key(|(c, _)| c.span.start);
    let mut edits = Vec::new();
    for (call, is_include) in all {
        match project.resolve(&call.arg, &["tex"]) {
            Some(p) => {
                let body = expand(project, &p, strip, stack, files, missing)?;
                let body = if is_include {
                    format!("\\clearpage\n{body}\\clearpage\n")
                } else {
                    body
                };
                edits.push((call.span, body));
            }
            None => missing.push((project.rel(&real), call.line, call.arg)),
        }
    }
    stack.pop();
    for (span, body) in edits.into_iter().rev() {
        text.replace_range(span, &body);
    }
    if text.len() > MAX_BYTES {
        return Err("The flattened paper is larger than 64 MB.".into());
    }
    Ok(text)
}
