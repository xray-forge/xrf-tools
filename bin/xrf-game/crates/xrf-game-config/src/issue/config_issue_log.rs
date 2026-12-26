use std::fmt::Display;

use xrf_report::Severity;

use crate::issue::config_issue::ConfigIssue;
use crate::issue::config_issues::ConfigIssues;

/// Log of a read's issues, limited in length so a broken tree cannot flood it.
///
/// Lines go to the log target `target`, the reading module's `module_path!()`, and start with `subject:`.
pub struct ConfigIssueLog<'a> {
  pub target: &'a str,
  pub subject: &'a str,
}

impl ConfigIssueLog<'_> {
  /// Most issue lines written before the rest are only counted.
  pub const LOGGED: usize = 10;

  /// Logs the failures of `issues` as [`Self::warn`] does, and the warnings at debug level with their count at info
  /// level.
  pub fn log(&self, issues: &ConfigIssues) {
    let (failures, warnings): (Vec<&ConfigIssue>, Vec<&ConfigIssue>) =
      issues.iter().partition(|issue| issue.severity == Severity::Failure);

    self.warn(failures.into_iter());

    if !warnings.is_empty() {
      log::info!(target: self.target, "{}: {} warnings, listed at debug level", self.subject, warnings.len());
    }

    for warning in warnings {
      log::debug!(target: self.target, "{}: {warning}", self.subject);
    }
  }

  /// Logs up to [`Self::LOGGED`] of `issues` as warnings, then the count of the rest.
  pub fn warn<T: Display>(&self, issues: impl ExactSizeIterator<Item = T>) {
    let count: usize = issues.len();

    for issue in issues.take(Self::LOGGED) {
      log::warn!(target: self.target, "{}: {issue}", self.subject);
    }

    if count > Self::LOGGED {
      log::warn!(target: self.target, "{}: {} more issues", self.subject, count - Self::LOGGED);
    }
  }
}
