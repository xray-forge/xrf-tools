use serde::Serialize;
use xrf_ltx_inspect::{LtxResolvedDiagnostic, LtxResolvedSection};

/// Report of `ltx inspect`: the resolved section, its dialect, and the diagnostics about this section only.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LtxInspectReport {
  /// Name of the dialect that resolved the section.
  dialect: String,
  section: LtxResolvedSection,
  diagnostics: Vec<LtxResolvedDiagnostic>,
}

impl LtxInspectReport {
  pub(crate) fn new(dialect: &str, section: LtxResolvedSection, diagnostics: Vec<LtxResolvedDiagnostic>) -> Self {
    Self {
      dialect: String::from(dialect),
      section,
      diagnostics,
    }
  }
}
