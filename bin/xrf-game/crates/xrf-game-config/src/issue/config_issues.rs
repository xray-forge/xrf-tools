use std::slice::Iter;

use xrf_report::Severity;

use crate::issue::config_issue::ConfigIssue;

/// Issues collected by a config read, in order. Reads never stop: invalid values take their default or are skipped, so
/// one read lists every issue, and whether a failure refuses the configs is the caller's to decide.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfigIssues {
  issues: Vec<ConfigIssue>,
}

impl ConfigIssues {
  pub fn push(&mut self, issue: ConfigIssue) {
    self.issues.push(issue);
  }

  /// Records a failure of the whole `file`, such as a missing one.
  pub fn push_file(&mut self, file: &str, message: impl Into<String>) {
    self.push(ConfigIssue {
      file: String::from(file),
      section: None,
      key: None,
      message: message.into(),
      severity: Severity::Failure,
    });
  }

  /// Records the issues `other` read collected, in order, after those held.
  pub fn append(&mut self, mut other: Self) {
    self.issues.append(&mut other.issues);
  }

  pub fn len(&self) -> usize {
    self.issues.len()
  }

  pub fn is_empty(&self) -> bool {
    self.issues.is_empty()
  }

  pub fn iter(&self) -> Iter<'_, ConfigIssue> {
    self.issues.iter()
  }
}

impl<'a> IntoIterator for &'a ConfigIssues {
  type Item = &'a ConfigIssue;
  type IntoIter = Iter<'a, ConfigIssue>;

  fn into_iter(self) -> Self::IntoIter {
    self.iter()
  }
}
