use serde::Serialize;
use xrf_report::{CheckId, CheckReport, Report};

use crate::verify::model_verification::ModelVerification;

/// Report of `model verify`: the counts of what it checked beside the shared report.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelVerifyReport {
  total_files: usize,
  total_clips: usize,
  total_models: usize,
  #[serde(flatten)]
  report: Report,
}

impl ModelVerifyReport {
  const CHECK: &'static str = "models";

  pub(crate) fn new(verification: ModelVerification) -> Self {
    Self {
      total_files: verification.files,
      total_clips: verification.clips,
      total_models: verification.models,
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
