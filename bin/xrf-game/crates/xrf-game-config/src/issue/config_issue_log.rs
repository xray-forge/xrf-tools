use std::fmt::Display;

use xrf_report::Severity;

use crate::issue::config_issue::ConfigIssue;
use crate::issue::config_issues::ConfigIssues;

/// Where a read's issues are logged, capped so a broken tree cannot flood the log: under `target`, the log target the
/// lines are told by (the reading module's `module_path!()`), each line starting `subject:`.
pub struct ConfigIssueLog<'a> {
  pub target: &'a str,
  pub subject: &'a str,
}

impl ConfigIssueLog<'_> {
  /// Most issue lines one log writes before it only counts the rest.
  pub const LOGGED: usize = 10;

  /// Logs `issues` by severity: failures as [`Self::warn`] does, and warnings, which a player cannot act on, at debug
  /// level under one count.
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

  /// Logs up to [`Self::LOGGED`] of `issues` as warnings, config issues or any other a read says, then the count of
  /// the rest.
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
