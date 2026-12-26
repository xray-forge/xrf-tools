use std::time::Duration;

use xrf_report::Finding;

use crate::project::gamedata_verification_status::GamedataVerificationStatus;

/// Result of one check, which its report is built from.
pub trait GamedataCheckResult {
  /// Returns the check's duration, if it timed itself.
  fn get_duration(&self) -> Option<Duration> {
    None
  }

  /// Returns the check's verdict.
  fn get_status(&self) -> GamedataVerificationStatus;

  /// Returns one line of the check's counts, such as `1/2 scripts valid`, whether or not it passed.
  fn get_summary(&self) -> String;

  /// Returns the defects found, each with its rule and asset.
  fn get_findings(&self) -> &[Finding] {
    &[]
  }
}
