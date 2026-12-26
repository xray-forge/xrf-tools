//! Sweep over every dialog file of the mounted roots.
//!
//! Its stats show whether the schema `xrf-dialog` models is the one the shipped files are written in.

use std::time::{Duration, Instant};

use xrf_dialog::{DialogFile, DialogParseIssue, DialogParseIssueKind, DialogPhrase, DialogProject};
use xrf_error::XrfResult;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_vfs::{XrayAsset, XrayRoots, XraySearch};

use crate::info::dialog_sweep_result::DialogSweepResult;
use crate::info::dialog_sweep_stats::DialogSweepStats;

/// Roots to mount and the logical prefix to read under them.
pub(crate) struct DialogSweep<'a> {
  roots: &'a XrayRoots,
  prefix: Option<&'a str>,
}

impl<'a> DialogSweep<'a> {
  pub(crate) fn new(roots: &'a XrayRoots, prefix: Option<&'a str>) -> Self {
    Self { roots, prefix }
  }

  /// Reads every dialog file of the mounted roots, archived ones included.
  ///
  /// A file that cannot be read is recorded and the sweep continues. Every finding is a warning, because the reader is
  /// stricter than the engine's; only a strict run fails on one.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, or when the prefix is not a logical path.
  pub(crate) fn run(&self) -> XrfResult<DialogSweepResult> {
    let started: Instant = Instant::now();

    let search: XraySearch = self.roots.to_search_plan()?.open()?.with_optional_prefix(self.prefix)?;

    let mut stats: DialogSweepStats = DialogSweepStats::default();
    let mut read_findings: Vec<Finding> = Vec::new();
    let mut schema_findings: Vec<Finding> = Vec::new();

    for asset in DialogProject::list_dialog_assets(&search) {
      let logical_path: &str = asset.get_logical_path().as_str();

      stats.files += 1;

      if asset.to_physical_path().is_none() {
        stats.archived_files += 1;
      }

      match Self::read(&search, &asset) {
        Ok(file) => {
          DialogSweepStats::count(&mut stats.encodings, file.get_encoding().name());
          Self::count_file(&mut stats, &file);

          for issue in file.get_issues() {
            schema_findings.push(Self::new_issue_finding(&asset, issue));
          }
        }
        Err(error) => {
          stats.unreadable_files += 1;
          read_findings.push(Finding::warning(
            Self::rule("unreadable"),
            Some(logical_path.to_owned()),
            error.to_string(),
          ));
        }
      }
    }

    let duration: Duration = started.elapsed();

    // A mistyped path mounts empty roots and gives no findings, so an empty sweep is skipped rather than passed.
    let status = |findings: &[Finding]| -> Status {
      if stats.files == 0 {
        Status::Skipped
      } else {
        Status::from_findings(findings)
      }
    };

    Ok(DialogSweepResult {
      report: Report::new(vec![
        CheckReport::new(
          Self::check("read"),
          status(&read_findings),
          Some(duration),
          read_findings,
        ),
        CheckReport::new(
          Self::check("schema"),
          status(&schema_findings),
          Some(duration),
          schema_findings,
        ),
      ]),
      stats,
      duration,
    })
  }

  fn read(search: &XraySearch, asset: &XrayAsset) -> XrfResult<DialogFile> {
    DialogFile::read_from_bytes(&search.read_asset(asset)?)
  }

  fn count_file(stats: &mut DialogSweepStats, file: &DialogFile) {
    for dialog in file.get_dialogs() {
      stats.dialogs += 1;

      if dialog.get_priority().is_some() {
        stats.dialogs_with_priority += 1;
      }

      for element in dialog.get_elements() {
        DialogSweepStats::count(&mut stats.dialog_elements, element.get_name());
      }

      let phrases: &[DialogPhrase] = dialog.get_phrases();

      if phrases.is_empty() {
        stats.dialogs_without_phrases += 1;
      }

      if phrases.len() > stats.largest_dialog_phrases {
        stats.largest_dialog_phrases = phrases.len();
        stats.largest_dialog_id = Some(dialog.get_id().to_owned());
      }

      for phrase in phrases {
        Self::count_phrase(stats, phrase);
      }
    }
  }

  fn count_phrase(stats: &mut DialogSweepStats, phrase: &DialogPhrase) {
    stats.phrases += 1;
    stats.links += phrase.list_next().len();

    if !phrase.is_in_phrase_list() {
      stats.phrases_outside_phrase_list += 1;
    }

    if phrase.get_text().is_none() {
      stats.phrases_without_text += 1;
    }

    if phrase.is_final() {
      stats.final_phrases += 1;
    }

    for element in phrase.get_elements() {
      DialogSweepStats::count(&mut stats.phrase_elements, element.get_name());
    }
  }

  /// Converts a reader issue into a finding under the rule of its kind.
  fn new_issue_finding(asset: &XrayAsset, issue: &DialogParseIssue) -> Finding {
    let rule: &str = match issue.get_kind() {
      DialogParseIssueKind::UnknownElement => "unknown-element",
      DialogParseIssueKind::UnknownAttribute => "unknown-attribute",
      DialogParseIssueKind::MissingId => "missing-id",
      DialogParseIssueKind::InvalidPriority => "invalid-priority",
    };

    Finding::warning(
      Self::rule(rule),
      Some(asset.get_logical_path().as_str().to_owned()),
      issue.to_string(),
    )
  }

  fn check(id: &str) -> CheckId {
    CheckId::new(format!("dialog.{id}")).expect("dialog check ids are not empty")
  }

  fn rule(id: &str) -> RuleId {
    RuleId::new(format!("dialog.{id}")).expect("dialog rule ids are not empty")
  }
}
