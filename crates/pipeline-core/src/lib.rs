//! Shared building blocks of the paper pipeline (paperlock, overfull, proofback, shipout).

pub mod tex;

use serde::Serialize;

/// Severity in the shared finding format (`paper-pipeline/finding/v1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The paper is wrong, or the bundle would not build or would leak identity.
    Error,
    /// Should be fixed, but nothing breaks.
    Warning,
}
