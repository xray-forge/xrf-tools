use std::time::Duration;

use xrf_report::Finding;

use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;

/// Result of the collisions check.
#[derive(Default)]
pub(crate) struct GamedataCollisionsVerificationResult {
  pub(crate) duration: Duration,
  pub(crate) unreachable_files_count: usize,
  pub(crate) findings: Vec<Finding>,
}

impl GamedataCheckResult for GamedataCollisionsVerificationResult {
  fn get_duration(&self) -> Option<Duration> {
    Some(self.duration)
  }

  /// Returns `Skipped` rather than `Passed` for a project without collisions. The check always runs, and a pass would
  /// lift the verdict of a run whose selected checks judged nothing.
  fn get_status(&self) -> GamedataVerificationStatus {
    if self.unreachable_files_count == 0 {
      GamedataVerificationStatus::Skipped
    } else {
      GamedataVerificationStatus::Failed
    }
  }

  fn get_summary(&self) -> String {
    if self.unreachable_files_count == 0 {
      String::from("No unreachable files")
    } else {
      format!(
        "{} file(s) cannot be reached, another file claims their path",
        self.unreachable_files_count
      )
    }
  }

  fn get_findings(&self) -> &[Finding] {
    &self.findings
  }
}
