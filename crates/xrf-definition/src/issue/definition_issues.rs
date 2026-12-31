use std::slice::Iter;

use xrf_report::Severity;

use crate::issue::definition_issue::DefinitionIssue;
use crate::names::definition_key::DefinitionKey;

/// Every issue of the definition files read together.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DefinitionIssues {
  issues: Vec<DefinitionIssue>,
}

impl DefinitionIssues {
  pub fn push(&mut self, issue: DefinitionIssue) {
    self.issues.push(issue);
  }

  /// Adds the issues of `others`, a load of other files.
  pub fn append(&mut self, others: Self) {
    self.issues.extend(others.issues);
  }

  /// Returns the issues without the definitions they are in, for a file whose definition has no name.
  pub(crate) fn into_keyless(self) -> Self {
    Self {
      issues: self
        .issues
        .into_iter()
        .map(|issue| DefinitionIssue { key: None, ..issue })
        .collect(),
    }
  }

  /// Sorts the issues by file, then by line.
  pub fn sort(&mut self) {
    self.issues.sort_by(|left, right| left.location.cmp(&right.location));
  }

  pub fn len(&self) -> usize {
    self.issues.len()
  }

  pub fn is_empty(&self) -> bool {
    self.issues.is_empty()
  }

  /// Returns the number of failures; with any, the definitions cannot be used.
  pub fn count_failures(&self) -> usize {
    self.list_failures().count()
  }

  pub fn list_failures(&self) -> impl Iterator<Item = &DefinitionIssue> {
    self.iter().filter(|issue| issue.severity == Severity::Failure)
  }

  /// Returns whether the field at `path` of the definition `key`, or a field under it, has a failure.
  pub fn has_failure(&self, key: &DefinitionKey, path: &str) -> bool {
    self.iter().any(|issue| {
      issue.severity == Severity::Failure
        && issue.key.as_ref() == Some(key)
        && issue
          .field
          .as_deref()
          .and_then(|field| field.strip_prefix(path))
          .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
    })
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
