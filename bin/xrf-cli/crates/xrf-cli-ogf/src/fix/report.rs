use serde::Serialize;

use crate::fix::ogf_fix_file_report::OgfFixFileReport;
use crate::fix::ogf_fix_finding_report::OgfFixFindingReport;
use crate::fix::ogf_fix_outcome::OgfFixOutcome;

/// Report of `xray-ogf fix`: normalized visuals in `files`, failed ones in `findings`, and the others counted in
/// `unchanged`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OgfFixReport {
  pub checked: usize,
  pub files: Vec<OgfFixFileReport>,
  pub findings: Vec<OgfFixFindingReport>,
  pub is_dry_run: bool,
  pub unchanged: usize,
}

impl OgfFixReport {
  pub(crate) fn new(outcomes: Vec<OgfFixOutcome>, is_dry_run: bool) -> Self {
    let mut report: Self = Self {
      checked: outcomes.len(),
      files: Vec::new(),
      findings: Vec::new(),
      is_dry_run,
      unchanged: 0,
    };

    for outcome in outcomes {
      match outcome {
        OgfFixOutcome::Unchanged => report.unchanged += 1,
        OgfFixOutcome::Normalized(file) => report.files.push(file),
        OgfFixOutcome::Failed(finding) => report.findings.push(finding),
      }
    }

    report
  }

  /// Returns the total bytes discarded across every normalized visual.
  pub(crate) fn discarded_size(&self) -> usize {
    self.files.iter().map(OgfFixFileReport::discarded_size).sum()
  }
}
