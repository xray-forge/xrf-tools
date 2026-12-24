use std::slice::Iter;

use xrf_report::Severity;

use crate::issue::definition_issue::DefinitionIssue;

/// Everything wrong with a game's definitions. A load never stops at the first issue, so one run lists all.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DefinitionIssues {
  issues: Vec<DefinitionIssue>,
}

impl DefinitionIssues {
  pub(crate) fn push(&mut self, issue: DefinitionIssue) {
    self.issues.push(issue);
  }

  /// Puts the issues in the order a person walks the files: by file, then by line.
  pub(crate) fn sort(&mut self) {
    self.issues.sort_by(|left, right| left.location.cmp(&right.location));
  }

  pub fn len(&self) -> usize {
    self.issues.len()
  }

  pub fn is_empty(&self) -> bool {
    self.issues.is_empty()
  }

  /// Returns how many issues refuse the game.
  pub fn count_failures(&self) -> usize {
    self.iter().filter(|issue| issue.severity == Severity::Failure).count()
  }

  pub fn iter(&self) -> Iter<'_, DefinitionIssue> {
    self.issues.iter()
  }
}

impl<'a> IntoIterator for &'a DefinitionIssues {
  type Item = &'a DefinitionIssue;
  type IntoIter = Iter<'a, DefinitionIssue>;

  fn into_iter(self) -> Self::IntoIter {
    self.iter()
  }
}
