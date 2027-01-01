use std::time::Duration;

use serde::Serialize;
use xrf_job::JobOutcome;
use xrf_ltx_project::{LtxFinding, LtxFindingKind, LtxProject, LtxProjectVerifyResult};
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};

/// Report of `ltx verify`: counts of the judged project beside the shared report, whose one check carries every finding
/// and the run's time.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LtxVerifyReport {
  checked_fields: usize,
  checked_sections: usize,
  invalid_sections: usize,
  skipped_sections: usize,
  /// Time before the per-file work began: mounting, indexing and assembling the project.
  #[serde(with = "xrf_units::duration_ms")]
  startup_duration: Duration,
  total_files: usize,
  total_sections: usize,
  valid_sections: usize,
  #[serde(flatten)]
  report: Report,
}

impl LtxVerifyReport {
  /// Only check of this command.
  const CHECK: &'static str = "ltx";

  /// Creates the report of `result`, naming files by the paths `project` reports.
  pub(crate) fn new(project: &LtxProject, result: &LtxProjectVerifyResult) -> Self {
    // A stopped run judged only the files it reached, so it is incomplete.
    let status: Status = match result.outcome {
      JobOutcome::Cancelled | JobOutcome::Failed => Status::Incomplete,
      JobOutcome::Completed => Status::from_is_valid(result.findings.is_empty()),
    };

    Self {
      checked_fields: result.checked_fields,
      checked_sections: result.checked_sections,
      invalid_sections: result.invalid_sections,
      skipped_sections: result.skipped_sections,
      startup_duration: result.startup_duration,
      total_files: result.total_files,
      total_sections: result.total_sections,
      valid_sections: result.valid_sections,
      report: Report::new(vec![CheckReport::new(
        CheckId::of_static(Self::CHECK),
        status,
        Some(result.duration),
        result
          .findings
          .iter()
          .map(|finding| Self::describe_finding(project, finding))
          .collect(),
      )]),
    }
  }

  pub(crate) fn get_report(&self) -> &Report {
    &self.report
  }

  /// Converts one finding: its subject is the config to open, and its message starts with the section and field.
  fn describe_finding(project: &LtxProject, finding: &LtxFinding) -> Finding {
    let reported: LtxFinding = project.with_reported_paths(finding);

    Finding::failure(
      RuleId::of_static(Self::get_rule(finding.kind)),
      Some(reported.file.unwrap_or(reported.entry)),
      finding.get_located_message(),
    )
  }

  const fn get_rule(kind: LtxFindingKind) -> &'static str {
    match kind {
      LtxFindingKind::Parse => "ltx.parse",
      LtxFindingKind::Schema => "ltx.schema",
      LtxFindingKind::Dialect => "ltx.dialect",
      LtxFindingKind::Inheritance => "ltx.inheritance",
      LtxFindingKind::Include => "ltx.include",
      LtxFindingKind::RootKeys => "ltx.root-keys",
      LtxFindingKind::Unreadable => "ltx.unreadable",
    }
  }
}
