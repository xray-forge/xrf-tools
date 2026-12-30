use std::path::Path;

use serde::Serialize;
use xray_gamedata::GamedataVerificationCheckReport;
use xrf_fs::format_portable_path;
use xrf_report::{CheckReport, Finding};

/// One check of a `xray-gamedata verify` run, with a one-line summary.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GamedataVerifyCheckReport {
  #[serde(flatten)]
  check: CheckReport,
  summary: String,
}

impl GamedataVerifyCheckReport {
  /// Creates the report of `check`, with asset paths relative to `root` where they lie beneath it.
  pub(crate) fn new(root: &Path, check: &GamedataVerificationCheckReport) -> Self {
    let report: &CheckReport = check.get_report();
    let findings: Vec<Finding> = report
      .findings()
      .iter()
      .map(|finding| {
        let subject: Option<String> = finding.subject().map(|subject| {
          let path: &Path = Path::new(subject);

          format_portable_path(path.strip_prefix(root).unwrap_or(path))
        });

        finding.clone().with_subject(subject)
      })
      .collect();

    Self {
      check: CheckReport::new(report.id().clone(), report.status(), report.duration(), findings),
      summary: check.get_summary().to_string(),
    }
  }
}
