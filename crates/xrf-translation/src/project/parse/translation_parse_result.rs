use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use xrf_fs::format_portable_path;
use xrf_job::JobOutcome;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};

use crate::project::parse::translation_parse_stats::TranslationParseStats;

/// Outcome of one import run: counts of what changed, and findings on single files.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationParseResult {
  /// Whether the run read every table or was cancelled between them.
  pub outcome: JobOutcome,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Language of every entry read.
  pub language: String,
  /// Whether the run wrote nothing.
  pub is_dry_run: bool,
  pub stats: TranslationParseStats,
  /// Findings of the run as a report.
  pub report: Report,
  #[serde(skip_serializing)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  findings: Vec<Finding>,
}

impl TranslationParseResult {
  pub fn new(language: &str, is_dry_run: bool) -> Self {
    Self {
      outcome: JobOutcome::Completed,
      duration: Duration::ZERO,
      language: language.to_owned(),
      is_dry_run,
      stats: TranslationParseStats::default(),
      report: Report::new(Vec::new()),
      findings: Vec::new(),
    }
  }

  /// Builds the report from the findings, once the run is over and its duration is known.
  pub(crate) fn finalize(&mut self, duration: Duration) {
    self.duration = duration;
    self.report = self.to_report();
  }

  pub fn get_findings(&self) -> &[Finding] {
    &self.findings
  }

  /// Returns the run's status, which passes with warnings; only a strict run fails on them.
  pub fn get_status(&self) -> Status {
    Status::from_findings(&self.findings)
  }

  pub fn to_report(&self) -> Report {
    Report::new(vec![CheckReport::judge(
      CheckId::of_static("translations"),
      Some(self.duration),
      self.findings.clone(),
    )])
  }

  /// Records a finding on a file read through the VFS, named by its logical path.
  ///
  /// Every import finding is a warning, because the import continues past it.
  pub(crate) fn record_finding(&mut self, rule: &'static str, subject: &str, message: impl Into<String>) {
    self.findings.push(Finding::warning(
      RuleId::of_static(rule),
      Some(subject.to_owned()),
      message,
    ));
  }

  /// Records a finding on a host file, with its path formatted for display.
  pub(crate) fn record_path_finding(&mut self, rule: &'static str, path: &Path, message: impl Into<String>) {
    self.record_finding(rule, &format_portable_path(path), message);
  }
}
