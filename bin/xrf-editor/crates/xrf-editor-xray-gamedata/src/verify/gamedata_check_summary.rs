use std::time::Duration;

use serde::Serialize;
use xray_gamedata::{GamedataVerificationCheckReport, GamedataVerificationType};
use xrf_report::Status;

/// Verdict of one check.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct GamedataCheckSummary {
  /// Check that ran.
  pub check: GamedataVerificationType,
  pub status: Status,
  /// One-line verdict of the check.
  pub summary: String,
  pub findings: usize,
  /// Duration of the check, when it measured itself.
  #[serde(with = "xrf_units::optional_duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<u64>))]
  pub duration: Option<Duration>,
}

impl GamedataCheckSummary {
  /// Creates the summary of one check's report.
  pub fn of(check: &GamedataVerificationCheckReport) -> Self {
    Self {
      check: check.get_verification_type(),
      status: check.get_status(),
      summary: check.get_summary().to_owned(),
      findings: check.get_findings().len(),
      duration: check.get_duration(),
    }
  }
}
