use std::path::Path;
use std::time::Duration;

use xrf_report::Finding;

use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;

/// Result of the dialogs check.
#[derive(Default)]
pub(crate) struct GamedataDialogsVerificationResult {
  pub(crate) duration: Duration,
  /// Whether the tree has dialog files; one without them, such as a mesh mod, is not judged.
  pub(crate) has_dialogs: bool,
  /// Dialog ids, each judged by its first declaration, the one the engine reads.
  pub(crate) checked_dialogs_count: u32,
  /// Dialogs the engine cannot open or stops in.
  pub(crate) invalid_dialogs_count: u32,
  pub(crate) checked_profiles_count: u32,
  /// Profiles no NPC can be spawned with.
  pub(crate) unresolved_profiles_count: u32,
  /// Dialog ids named by characters, info portions and logic sections, profiles named by sections, and characters or
  /// profiles of spawned NPCs.
  pub(crate) checked_references_count: u32,
  /// Named dialogs and profiles that nothing declares.
  pub(crate) missing_references_count: u32,
  /// Failures for what the engine asserts on, and warnings for what it tolerates or asserts on only when a script
  /// spawns it.
  pub(crate) findings: Vec<Finding>,
}

impl GamedataDialogsVerificationResult {
  /// Records a defect the engine asserts on.
  pub(crate) fn fail(&mut self, rule: GamedataVerificationRule, path: &Path, message: String) {
    self
      .findings
      .push(GamedataFindingFactory::for_asset(rule, path, message));
  }

  /// Records a defect the engine tolerates.
  pub(crate) fn tolerate(&mut self, rule: GamedataVerificationRule, path: &Path, message: String) {
    self
      .findings
      .push(GamedataFindingFactory::warning_for_asset(rule, path, message));
  }

  /// Returns the number of failures so far.
  pub(crate) fn count_failures(&self) -> usize {
    self.findings.iter().filter(|finding| finding.is_failure()).count()
  }
}

impl GamedataCheckResult for GamedataDialogsVerificationResult {
  fn get_duration(&self) -> Option<Duration> {
    Some(self.duration)
  }

  fn get_status(&self) -> GamedataVerificationStatus {
    if !self.has_dialogs {
      return GamedataVerificationStatus::Skipped;
    }

    GamedataVerificationStatus::from_findings(&self.findings)
  }

  fn get_summary(&self) -> String {
    if !self.has_dialogs {
      return String::from("No dialog files found");
    }

    let mut message: String = format!(
      "{}/{} dialogs valid; {}/{} profiles resolve; {}/{} references declared",
      self.checked_dialogs_count - self.invalid_dialogs_count,
      self.checked_dialogs_count,
      self.checked_profiles_count - self.unresolved_profiles_count,
      self.checked_profiles_count,
      self.checked_references_count - self.missing_references_count,
      self.checked_references_count,
    );

    let warnings: usize = self.findings.len() - self.count_failures();

    if warnings > 0 {
      message.push_str(&format!(", {warnings} warnings"));
    }

    message
  }

  fn get_findings(&self) -> &[Finding] {
    &self.findings
  }
}
