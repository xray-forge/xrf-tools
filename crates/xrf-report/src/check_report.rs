use std::time::Duration;

use serde::Serialize;

use crate::check_id::CheckId;
use crate::finding::Finding;
use crate::status::Status;

/// Immutable report of one check.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckReport {
  /// Milliseconds on the wire, or `null` when the check did not time itself. The key is never omitted, because the IPC
  /// bindings cannot type a conditionally skipped field.
  #[serde(with = "xrf_units::optional_duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<u64>))]
  duration: Option<Duration>,
  findings: Vec<Finding>,
  id: CheckId,
  status: Status,
}

impl CheckReport {
  /// Creates a check's report with a supplied verdict, sorting the findings by [`Finding`]'s `Ord`.
  pub fn new(id: CheckId, status: Status, duration: Option<Duration>, findings: Vec<Finding>) -> Self {
    debug_assert!(
      status != Status::Passed || !findings.iter().any(Finding::is_failure),
      "check '{id}' passed while holding a failure finding"
    );

    let mut findings: Vec<Finding> = findings;

    findings.sort();

    Self {
      duration,
      findings,
      id,
      status,
    }
  }

  /// Creates a check's report with the verdict of [`Status::from_findings`].
  pub fn judge(id: CheckId, duration: Option<Duration>, findings: Vec<Finding>) -> Self {
    let status: Status = Status::from_findings(&findings);

    Self::new(id, status, duration, findings)
  }

  /// Returns the check as a strict run judges it: a pass with warnings fails, and any other verdict stays.
  pub fn into_strict(self) -> Self {
    if self.status == Status::Passed && !self.findings.is_empty() {
      Self {
        status: Status::Failed,
        ..self
      }
    } else {
      self
    }
  }

  pub const fn duration(&self) -> Option<Duration> {
    self.duration
  }

  pub fn findings(&self) -> &[Finding] {
    &self.findings
  }

  pub fn id(&self) -> &CheckId {
    &self.id
  }

  pub const fn status(&self) -> Status {
    self.status
  }
}
