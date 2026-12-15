//! shipout: get a LaTeX paper ready to ship.
//!
//! `flatten` inlines `\input` and `\include` and drops comments, `check` looks for what
//! should not leave your machine (names, links, comments, TODOs) and for what a venue or
//! arXiv will not build, and `pack` writes a clean bundle. Fixed rules only: no network,
//! no model.

pub mod check;
pub mod flatten;
pub mod manifest;
pub mod pack;
pub mod project;
pub mod strip;
pub mod venue;

pub use pipeline_core::tex;

pub use check::{Finding, Rule, Severity, check, check_with};
pub use project::Project;
pub use venue::Venue;
