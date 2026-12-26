use serde::Serialize;
use xrf_ltx_inspect::{LtxAnchoredFinding, LtxFileStructure, LtxFileText};

/// Config as the authored view shows it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigsDocument {
  pub text: LtxFileText,
  pub structure: LtxFileStructure,
  /// Problems of the file itself: a parse error, an `#include` that reaches nothing, or keys before the first header.
  pub findings: Vec<LtxAnchoredFinding>,
}
