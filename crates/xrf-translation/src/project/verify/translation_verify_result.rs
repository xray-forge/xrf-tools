use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use xrf_collections::OrderedMap;
use xrf_fs::format_portable_path;
use xrf_job::JobOutcome;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId};

use crate::project::describe::translation_finding::TranslationFinding;
use crate::project::verify::translation_verify_language_summary::TranslationVerifyLanguageSummary;

/// Outcome of a verification: the completeness of each file by language, and what the game would refuse or show wrong.
#[derive(Debug, Default, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationVerifyResult {
  /// Whether the run checked every source or was cancelled between them.
  pub outcome: JobOutcome,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  pub checked_translations_count: u32,
  pub missing_translations_count: u32,
  /// Completeness per file and language, in discovery order.
  pub languages: Vec<TranslationVerifyLanguageSummary>,
  /// Problems the game would refuse or show wrong: a character outside a language's code page, a line too long for its
  /// XML reader, an id two sources define, and two sources that build to one table.
  pub engine_findings: Vec<TranslationFinding>,
  #[serde(skip_serializing)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  findings: Vec<Finding>,
  /// Index into `languages` by file and language, so repeated calls for one file add to one row.
  #[serde(skip_serializing)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  summary_index: OrderedMap<(String, String), usize>,
}

impl TranslationVerifyResult {
  /// Check of missing translations.
  pub const COMPLETENESS_CHECK: &str = "translations";

  /// Check of what the game would refuse or show wrong.
  pub const ENGINE_CHECK: &str = "translations.engine";

  pub fn new() -> Self {
    Self::default()
  }

  /// Returns the missing translations, empty unless the run was detailed.
  pub fn findings(&self) -> &[Finding] {
    &self.findings
  }

  /// Returns a report of both checks.
  ///
  /// Missing translations are warnings, since the game shows their ids; the engine check fails the run.
  /// [`Report::into_strict`] sees only findings that were built, so a strict run needs `is_detailed`.
  pub fn to_report(&self) -> Report {
    Report::new(vec![self.to_completeness_check(), self.to_engine_check()])
  }

  pub(crate) fn merge(&mut self, other: Self) {
    self.checked_translations_count += other.checked_translations_count;
    self.missing_translations_count += other.missing_translations_count;
    self.findings.extend(other.findings);
    self.engine_findings.extend(other.engine_findings);

    for summary in other.languages {
      self.record_language_summary(summary);
    }
  }

  /// Adds the completeness of one file in one language, recorded even when nothing is missing, so a finished language
  /// differs from one the project does not carry.
  pub(crate) fn record_language_summary(&mut self, summary: TranslationVerifyLanguageSummary) {
    let key: (String, String) = (summary.file.clone(), summary.language.clone());

    match self.summary_index.get(&key) {
      Some(&index) => {
        let existing: &mut TranslationVerifyLanguageSummary = &mut self.languages[index];

        existing.checked += summary.checked;
        existing.missing += summary.missing;
      }
      None => {
        self.summary_index.insert(key, self.languages.len());
        self.languages.push(summary);
      }
    }
  }

  /// Counts one missing translation, and builds a finding for it when `is_detailed`.
  pub(crate) fn record_missing_translation(&mut self, path: &Path, key: &str, language: &str, is_detailed: bool) {
    self.missing_translations_count += 1;

    if !is_detailed {
      return;
    }

    self.findings.push(Finding::warning(
      RuleId::of_static("translations.missing"),
      Some(format_portable_path(path)),
      format!("Missing translation for key '{key}' in language '{language}'"),
    ));
  }

  fn to_completeness_check(&self) -> CheckReport {
    CheckReport::judge(
      CheckId::of_static(Self::COMPLETENESS_CHECK),
      Some(self.duration),
      self.findings.clone(),
    )
  }

  fn to_engine_check(&self) -> CheckReport {
    CheckReport::judge(
      CheckId::of_static(Self::ENGINE_CHECK),
      Some(self.duration),
      self
        .engine_findings
        .iter()
        .map(|finding| {
          Finding::failure(
            RuleId::new(finding.rule.clone()).expect("a translation problem names its rule by a non-empty literal"),
            finding.subject.clone(),
            finding.message.clone(),
          )
        })
        .collect(),
    )
  }
}
