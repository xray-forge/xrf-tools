use std::time::Duration;

use serde::Serialize;
use xrf_job::JobOutcome;

use crate::finding::LtxFinding;
use crate::project::LtxEntryVerification;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxProjectVerifyResult {
  /// Whether the run finished or was stopped between files; a stopped run has only the findings reached so far.
  pub outcome: JobOutcome,
  pub checked_fields: usize,
  pub checked_sections: usize,
  /// Duration of the run, measured from the creation of the job handle.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Part of `duration` that had passed when the per-file work began.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub startup_duration: Duration,
  /// Problems of the project, any of which fails the verification.
  pub findings: Vec<LtxFinding>,
  pub invalid_sections: usize,
  pub skipped_sections: usize,
  pub total_files: usize,
  pub total_sections: usize,
  pub valid_sections: usize,
}

impl LtxProjectVerifyResult {
  pub fn new() -> Self {
    Self {
      outcome: JobOutcome::Completed,
      checked_fields: 0,
      checked_sections: 0,
      duration: Duration::ZERO,
      startup_duration: Duration::ZERO,
      findings: Vec::new(),
      invalid_sections: 0,
      skipped_sections: 0,
      total_files: 0,
      total_sections: 0,
      valid_sections: 0,
    }
  }

  /// Adds one entry point's findings and counts to this run.
  pub(crate) fn absorb(&mut self, found: LtxEntryVerification) {
    self.checked_fields += found.checked_fields;
    self.checked_sections += found.checked_sections;
    self.invalid_sections += found.invalid_sections;
    self.skipped_sections += found.skipped_sections;
    self.total_sections += found.total_sections;
    self.valid_sections += found.valid_sections;

    self.findings.extend(found.findings);
  }
}
