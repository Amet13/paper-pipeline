//! A paper project: the main file and the folder everything must stay inside.

use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Project {
    /// The folder of the main file. LaTeX resolves `\input` and graphics from here.
    pub root: PathBuf,
    pub main: PathBuf,
}

impl Project {
    pub fn open(main: &Path) -> Result<Self, String> {
        if !main.is_file() {
            return Err(format!(
                "{} does not exist. Give the main .tex file.",
                main.display()
            ));
        }
        let main = main
            .canonicalize()
            .map_err(|e| format!("{}: {e}", main.display()))?;
        let root = main.parent().map(Path::to_path_buf).unwrap_or_default();
        Ok(Self { root, main })
    }

    /// Resolves a name written in the paper to a file inside the project, trying each
    /// extension in `exts` when the name has none that exists. `None` when it is missing,
    /// absolute, or leaves the project.
    pub fn resolve(&self, name: &str, exts: &[&str]) -> Option<PathBuf> {
        let rel = Path::new(name);
        if rel.is_absolute()
            || rel
                .components()
                .any(|c| matches!(c, Component::ParentDir | Component::Prefix(_)))
        {
            return None;
        }
        let base = self.root.join(rel);
        let mut candidates = vec![base.clone()];
        candidates.extend(
            exts.iter()
                .map(|e| PathBuf::from(format!("{}.{e}", base.display()))),
        );
        let found = candidates.into_iter().find(|p| p.is_file())?;
        // A symlink must not lead out of the project either.
        let inside = found.canonicalize().ok()?;
        inside.starts_with(&self.root).then_some(found)
    }

    /// A path relative to the project root, for messages and the bundle.
    pub fn rel(&self, p: &Path) -> PathBuf {
        let p = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        p.strip_prefix(&self.root)
            .map(Path::to_path_buf)
            .unwrap_or(p)
    }

    pub fn read(&self, p: &Path) -> Result<String, String> {
        std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
    }
}
