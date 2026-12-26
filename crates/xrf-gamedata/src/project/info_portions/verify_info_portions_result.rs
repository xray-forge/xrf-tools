use std::time::Duration;

use xrf_report::Finding;

use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;

/// Result of the info portions check.
#[derive(Default)]
pub(crate) struct GamedataInfoPortionsVerificationResult {
  pub(crate) duration: Duration,
  /// Info portions the tree declares, gives, takes or reads.
  pub(crate) checked_info_portions_count: u32,
  /// Info portions read but never given.
  pub(crate) read_only_count: u32,
  /// Info portions given but never read.
  pub(crate) unread_count: u32,
  /// Info portions never given, whose declaration has an effect.
  pub(crate) unreachable_count: u32,
  /// Configs that did not resolve, so their condlists were not read; the LTX check reports them.
  pub(crate) unread_configs_count: u32,
  /// Scripts that did not read or parse, so their names are unknown; the scripts check reports them.
  pub(crate) unread_scripts_count: u32,
  /// Whether the tree has scripts. Without them, what scripts give is unknown and nothing is judged.
  pub(crate) has_scripts: bool,
  /// Warnings only: a defect here stalls a quest without stopping the game.
  pub(crate) findings: Vec<Finding>,
}

impl GamedataCheckResult for GamedataInfoPortionsVerificationResult {
  fn get_duration(&self) -> Option<Duration> {
    Some(self.duration)
  }

  fn get_status(&self) -> GamedataVerificationStatus {
    if self.checked_info_portions_count == 0 || !self.has_scripts {
      return GamedataVerificationStatus::Skipped;
    }

    GamedataVerificationStatus::from_findings(&self.findings)
  }

  fn get_summary(&self) -> String {
    if self.checked_info_portions_count == 0 {
      return String::from("No info portions found");
    }

    if !self.has_scripts {
      return format!(
        "{} info portions named, but no scripts, so which are never given is unknown",
        self.checked_info_portions_count
      );
    }

    let mut message: String = format!(
      "{} info portions named; {} read but never given, {} given but never read",
      self.checked_info_portions_count, self.read_only_count, self.unread_count
    );

    if self.unreachable_count > 0 {
      message.push_str(&format!(", {} declared to act but never given", self.unreachable_count));
    }

    // Reported because an unread file may hide a giver.
    if self.unread_configs_count > 0 || self.unread_scripts_count > 0 {
      message.push_str(&format!(
        "; {} configs and {} scripts unread",
        self.unread_configs_count, self.unread_scripts_count
      ));
    }

    message
  }

  fn get_findings(&self) -> &[Finding] {
    &self.findings
  }
}
