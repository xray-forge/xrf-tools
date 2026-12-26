use serde::Serialize;
use xrf_ltx_project::LtxFinding;

/// Verification finding with the source line it belongs to.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxAnchoredFinding {
  #[serde(flatten)]
  pub finding: LtxFinding,
  /// One-based line in the finding's `file`, absent when none was found.
  pub line: Option<u32>,
}
