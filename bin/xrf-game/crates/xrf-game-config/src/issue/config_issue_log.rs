use std::fmt::Display;

/// Where a read's issues are logged as warnings, capped so a broken tree cannot flood the log: under `target`, the
/// log target the lines are told by (the reading module's `module_path!()`), each line starting `subject:`.
pub struct ConfigIssueLog<'a> {
  pub target: &'a str,
  pub subject: &'a str,
}

impl ConfigIssueLog<'_> {
  /// Most issue lines one log writes before it only counts the rest.
  pub const LOGGED: usize = 10;

  /// Logs up to [`Self::LOGGED`] of `issues`, config issues or any other a read says, then the count of the rest.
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
