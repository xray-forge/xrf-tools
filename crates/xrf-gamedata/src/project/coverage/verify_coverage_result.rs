use std::time::Duration;

use xrf_report::Finding;

use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;

/// How much of what the project declared the run could actually read.
#[derive(Default)]
pub(crate) struct GamedataCoverageVerificationResult {
  pub(crate) duration: Duration,
  pub(crate) skipped_mounts_count: usize,
  /// Archived files registered outside the gamedata directory, summed over every volume holding one.
  pub(crate) outside_entries_count: usize,
  pub(crate) findings: Vec<Finding>,
}

impl GamedataCheckResult for GamedataCoverageVerificationResult {
  fn get_duration(&self) -> Option<Duration> {
    Some(self.duration)
  }

  /// `Incomplete` rather than `Failed`: nothing here judged content wrong, the run simply did not see all of it.
  ///
  /// A skipped source makes its assets look missing to some checks and uncounted by the rest, so no other verdict in the
  /// report means what it says; a file registered outside gamedata is one no check reads, though an alias rooted
  /// outside gamedata may still reach it in the game. Full coverage answers `Skipped` for the reason the collisions
  /// check does — this reports an omission list rather than a certification, and `Passed` would lift the aggregate of a
  /// run that judged nothing.
  fn get_status(&self) -> GamedataVerificationStatus {
    if self.skipped_mounts_count == 0 && self.outside_entries_count == 0 {
      GamedataVerificationStatus::Skipped
    } else {
      GamedataVerificationStatus::Incomplete
    }
  }

  fn get_summary(&self) -> String {
    let mut omissions: Vec<String> = Vec::new();

    if self.skipped_mounts_count > 0 {
      omissions.push(format!(
        "{} declared source(s) could not be opened",
        self.skipped_mounts_count
      ));
    }

    if self.outside_entries_count > 0 {
      omissions.push(format!(
        "{} archived file(s) register outside gamedata",
        self.outside_entries_count
      ));
    }

    if omissions.is_empty() {
      String::from("Every declared source opened")
    } else {
      format!("{}, so no result covers them", omissions.join(" and "))
    }
  }

  fn get_findings(&self) -> &[Finding] {
    &self.findings
  }
}
