use xrf_report::Finding;

use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;

#[derive(Default)]
/// Result of resolving the sounds named by configs, XML and material pairs.
pub(crate) struct GamedataSoundReferencesVerificationResult {
  pub(crate) checked_references_count: u32,
  pub(crate) findings: Vec<Finding>,
  pub(crate) invalid_references_count: u32,
}

impl GamedataSoundReferencesVerificationResult {
  /// Adds the counts and findings of another file after the current ones.
  pub(crate) fn merge(&mut self, other: Self) {
    self.checked_references_count += other.checked_references_count;
    self.invalid_references_count += other.invalid_references_count;
    self.findings.extend(other.findings);
  }
}

impl GamedataCheckResult for GamedataSoundReferencesVerificationResult {
  fn get_status(&self) -> GamedataVerificationStatus {
    GamedataVerificationStatus::from_is_valid(self.invalid_references_count == 0)
  }

  fn get_summary(&self) -> String {
    format!(
      "{}/{} sound references valid",
      self.checked_references_count - self.invalid_references_count,
      self.checked_references_count
    )
  }

  fn get_findings(&self) -> &[Finding] {
    &self.findings
  }
}
