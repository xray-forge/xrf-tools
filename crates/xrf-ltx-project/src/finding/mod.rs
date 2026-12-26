//! Findings about a config tree, shared by everything that reports them.

pub(crate) mod ltx_finding;
pub(crate) mod ltx_finding_kind;

pub use crate::finding::ltx_finding::LtxFinding;
pub use crate::finding::ltx_finding_kind::LtxFindingKind;
