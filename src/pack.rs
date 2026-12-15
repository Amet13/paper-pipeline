//! Writing a clean bundle for a venue or arXiv.

use std::fs;
use std::path::{Path, PathBuf};

use crate::check::GRAPHIC_EXTS;
use crate::flatten::flatten;
use crate::manifest::{MANIFEST_NAME, write_manifest};
use crate::project::Project;
use crate::strip::strip_comments;
use crate::tex::calls;

#[derive(Debug)]
pub struct Packed {
    /// Files written, relative to the output folder.
    pub written: Vec<PathBuf>,
    /// Things the paper uses that the project does not have.
    pub missing: Vec<String>,
}

/// Writes `out/<main>.tex` (flat, no comments), the graphics it uses, the `.bbl`, and any
/// local `.sty`, `.cls` or `.bst` it names. `out` must be empty or new.
pub fn pack(project: &Project, out: &Path) -> Result<Packed, String> {
    if out.exists()
        && fs::read_dir(out)
            .map_err(|e| format!("{}: {e}", out.display()))?
            .next()
            .is_some()
    {
        return Err(format!(
            "{} is not empty. Pick a new folder so nothing is overwritten.",
            out.display()
        ));
    }
    let flat = flatten(project, true)?;
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut packed = Packed {
        written: Vec::new(),
        missing: Vec::new(),
    };
    for (file, line, name) in &flat.missing {
        packed
            .missing
            .push(format!("{}:{line}: \\input of {name:?}", file.display()));
    }

    let main_name = project
        .main
        .file_name()
        .ok_or("the main file has no name")?;
    write(out, Path::new(main_name), flat.text.as_bytes(), &mut packed)?;

    let text = &flat.text;
    let mut wanted: Vec<(String, Vec<&str>, &str)> = Vec::new();
    for c in calls(text, "\\includegraphics") {
        wanted.push((c.arg, GRAPHIC_EXTS.to_vec(), "graphic"));
    }
    for c in calls(text, "\\usepackage")
        .into_iter()
        .chain(calls(text, "\\RequirePackage"))
    {
        for name in c.arg.split(',') {
            wanted.push((name.trim().to_string(), vec!["sty"], "package"));
        }
    }
    for c in calls(text, "\\documentclass") {
        wanted.push((c.arg, vec!["cls"], "class"));
    }
    for c in calls(text, "\\bibliographystyle") {
        wanted.push((c.arg, vec!["bst"], "style"));
    }
    for (name, exts, kind) in wanted {
        match project.resolve(&name, &exts) {
            Some(p) => {
                let rel = project.rel(&p);
                if !packed.written.contains(&rel) {
                    copy(out, &p, &rel, &mut packed)?;
                }
            }
            // Only graphics must exist; a package or class not found here comes from TeX Live.
            None if kind == "graphic" => packed.missing.push(format!("graphic {name:?}")),
            None => {}
        }
    }
    let bbl = project.main.with_extension("bbl");
    if bbl.is_file() {
        let rel = project.rel(&bbl);
        copy(out, &bbl, &rel, &mut packed)?;
    } else if !calls(text, "\\bibliography").is_empty() {
        packed.missing.push(format!(
            "{} (build the paper once so BibTeX writes it)",
            bbl.file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        ));
    }
    packed.written.sort();
    let main_name = main_name.to_string_lossy();
    write_manifest(out, &main_name, &packed.written)?;
    packed.written.push(PathBuf::from(MANIFEST_NAME));
    Ok(packed)
}

fn copy(out: &Path, from: &Path, rel: &Path, packed: &mut Packed) -> Result<(), String> {
    let bytes = fs::read(from).map_err(|e| format!("{}: {e}", from.display()))?;
    write(out, rel, &bytes, packed)
}

fn write(out: &Path, rel: &Path, bytes: &[u8], packed: &mut Packed) -> Result<(), String> {
    let to = out.join(rel);
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))?;
    packed.written.push(rel.to_path_buf());
    Ok(())
}

/// Used by `flatten`'s CLI: the flat text, with or without comments.
pub fn flat_text(project: &Project, keep_comments: bool) -> Result<String, String> {
    let flat = flatten(project, !keep_comments)?;
    Ok(if keep_comments {
        flat.text
    } else {
        strip_comments(&flat.text)
    })
}
