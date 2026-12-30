use serde::Serialize;
use xrf_ltx_project::LtxFinding;
use xrf_ltx_schema::LtxSchemaIssue;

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

impl From<&LtxSchemaIssue> for LtxAnchoredFinding {
  fn from(issue: &LtxSchemaIssue) -> Self {
    Self {
      finding: LtxFinding {
        file: Some(issue.path.clone()),
        // The line stands beside the message here, not in it.
        message: issue.message.clone(),
        ..LtxFinding::from_schema_issue(issue)
      },
      line: Some(issue.line),
    }
  }
}
