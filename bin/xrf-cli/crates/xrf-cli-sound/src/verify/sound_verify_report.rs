use serde::Serialize;
use xrf_report::{CheckId, CheckReport, Report};

use crate::verify::sound_verification::SoundVerification;

/// Report of `sound verify`: the counts of what it checked beside the shared report.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SoundVerifyReport {
  total_files: usize,
  total_sounds: usize,
  total_rules: usize,
  #[serde(flatten)]
  report: Report,
}

impl SoundVerifyReport {
  const CHECK: &'static str = "sounds";

  pub(crate) fn new(verification: SoundVerification) -> Self {
    Self {
      total_files: verification.files,
      total_sounds: verification.sounds,
      total_rules: verification.rules,
      report: Report::new(vec![CheckReport::judge(
        CheckId::of_static(Self::CHECK),
        Some(verification.duration),
        verification.findings,
      )]),
    }
  }

  pub(crate) fn get_report(&self) -> &Report {
    &self.report
  }
}
