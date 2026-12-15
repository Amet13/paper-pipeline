//! Venue profiles: how each venue's style file switches between review and camera-ready.
//!
//! Each profile cites where the rule comes from and when it was last checked. Fixed rules
//! only; a style file the profile does not know is reported as "not found", never guessed.

use crate::tex::code_part;

/// A venue shipout knows the style switch of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Venue {
    Neurips,
    Iclr,
    Icml,
    Cvpr,
    Acl,
}

/// Which mode the loaded style file is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Anonymous, line-numbered review layout.
    Review,
    /// Camera-ready layout with author names.
    Final,
}

/// Where a profile's rule comes from.
#[derive(Debug, Clone, Copy)]
pub struct Source {
    pub url: &'static str,
    pub checked: &'static str,
}

/// What the style file of `venue` says in `text` (the paper's source, comments ignored).
#[derive(Debug, Clone, Copy)]
pub struct Detected {
    pub line: usize,
    pub mode: Mode,
}

impl Venue {
    pub const ALL: [Venue; 5] = [
        Venue::Neurips,
        Venue::Iclr,
        Venue::Icml,
        Venue::Cvpr,
        Venue::Acl,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Neurips => "neurips",
            Self::Iclr => "iclr",
            Self::Icml => "icml",
            Self::Cvpr => "cvpr",
            Self::Acl => "acl",
        }
    }

    pub fn source(self) -> Source {
        let (url, checked) = match self {
            Self::Neurips => (
                "https://neurips.cc/Conferences/2025/CallForPapers",
                "2026-12-15",
            ),
            Self::Iclr => ("https://iclr.cc/Conferences/2025/AuthorGuide", "2026-12-15"),
            Self::Icml => (
                "https://icml.cc/Conferences/2025/AuthorInstructions",
                "2026-12-15",
            ),
            Self::Cvpr => (
                "https://cvpr.thecvf.com/Conferences/2025/AuthorGuidelines",
                "2026-12-15",
            ),
            Self::Acl => ("https://github.com/acl-org/acl-style-files", "2026-12-15"),
        };
        Source { url, checked }
    }

    /// Human text of the switch, for messages.
    pub fn switch(self, mode: Mode) -> &'static str {
        match (self, mode) {
            (Self::Neurips, Mode::Final) => "\\usepackage[final]{neurips_YYYY}",
            (Self::Neurips, Mode::Review) => "\\usepackage{neurips_YYYY}",
            (Self::Iclr, Mode::Final) => "\\iclrfinalcopy",
            (Self::Iclr, Mode::Review) => "no \\iclrfinalcopy",
            (Self::Icml, Mode::Final) => "\\usepackage[accepted]{icmlYYYY}",
            (Self::Icml, Mode::Review) => "\\usepackage{icmlYYYY}",
            (Self::Cvpr, Mode::Final) => "\\usepackage{cvpr}",
            (Self::Cvpr, Mode::Review) => "\\usepackage[review]{cvpr}",
            (Self::Acl, Mode::Final) => "\\usepackage{acl}",
            (Self::Acl, Mode::Review) => "\\usepackage[review]{acl}",
        }
    }

    fn matches_pkg(self, pkg: &str) -> bool {
        match self {
            Self::Neurips => pkg.starts_with("neurips_") || pkg.starts_with("nips_"),
            Self::Iclr => pkg.starts_with("iclr"),
            Self::Icml => pkg.starts_with("icml") && !pkg.starts_with("icmltitle"),
            Self::Cvpr => pkg == "cvpr",
            Self::Acl => {
                pkg == "acl"
                    || pkg
                        .strip_prefix("acl")
                        .is_some_and(|r| r.chars().next().is_some_and(|c| c.is_ascii_digit()))
            }
        }
    }

    fn mode_of(self, opts: &[&str], final_copy: bool) -> Mode {
        let has = |o: &str| opts.contains(&o);
        let is_final = match self {
            Self::Neurips => has("final") || has("preprint"),
            Self::Iclr => final_copy || has("final"),
            Self::Icml => has("accepted") || has("preprint"),
            Self::Cvpr | Self::Acl => !has("review"),
        };
        if is_final { Mode::Final } else { Mode::Review }
    }

    /// Finds the venue's style file in `text`. `None` when the paper does not load it.
    pub fn detect(self, text: &str) -> Option<Detected> {
        let final_copy = text
            .lines()
            .any(|l| code_part(l).contains("\\iclrfinalcopy"));
        for (i, line) in text.lines().enumerate() {
            let code = code_part(line);
            let mut rest = code;
            while let Some(p) = rest.find("\\usepackage") {
                rest = &rest[p + "\\usepackage".len()..];
                let t = rest.trim_start();
                let (opts, t) = match t.strip_prefix('[') {
                    Some(r) => match r.split_once(']') {
                        Some((o, after)) => (o, after.trim_start()),
                        None => continue,
                    },
                    None => ("", t),
                };
                let Some(pkgs) = t.strip_prefix('{').and_then(|r| r.split_once('}')) else {
                    continue;
                };
                for pkg in pkgs.0.split(',').map(str::trim) {
                    if self.matches_pkg(pkg) {
                        let opts: Vec<&str> = opts.split(',').map(str::trim).collect();
                        return Some(Detected {
                            line: i + 1,
                            mode: self.mode_of(&opts, final_copy),
                        });
                    }
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode(v: Venue, t: &str) -> Option<Mode> {
        v.detect(t).map(|d| d.mode)
    }

    #[test]
    fn neurips() {
        assert_eq!(
            mode(Venue::Neurips, "\\usepackage{neurips_2025}"),
            Some(Mode::Review)
        );
        assert_eq!(
            mode(Venue::Neurips, "\\usepackage[final]{neurips_2025}"),
            Some(Mode::Final)
        );
        assert_eq!(mode(Venue::Neurips, "% \\usepackage{neurips_2025}"), None);
    }

    #[test]
    fn iclr_final_copy() {
        let t = "\\usepackage{iclr2025_conference}\n\\iclrfinalcopy\n";
        assert_eq!(mode(Venue::Iclr, t), Some(Mode::Final));
        assert_eq!(
            mode(
                Venue::Iclr,
                "\\usepackage{iclr2025_conference}\n%\\iclrfinalcopy"
            ),
            Some(Mode::Review)
        );
    }

    #[test]
    fn icml_cvpr_acl() {
        assert_eq!(
            mode(Venue::Icml, "\\usepackage[accepted]{icml2025}"),
            Some(Mode::Final)
        );
        assert_eq!(
            mode(Venue::Icml, "\\usepackage{icml2025}"),
            Some(Mode::Review)
        );
        assert_eq!(
            mode(Venue::Cvpr, "\\usepackage[review]{cvpr}"),
            Some(Mode::Review)
        );
        assert_eq!(mode(Venue::Cvpr, "\\usepackage{cvpr}"), Some(Mode::Final));
        assert_eq!(
            mode(Venue::Acl, "\\usepackage[review]{acl}"),
            Some(Mode::Review)
        );
        assert_eq!(
            mode(Venue::Acl, "\\usepackage[hyperref]{acl}"),
            Some(Mode::Final)
        );
        assert_eq!(mode(Venue::Acl, "\\usepackage{acl_natbib}"), None);
    }
}
