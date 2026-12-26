use std::fmt::{Display, Formatter};

use serde::Serialize;

use crate::finding::Finding;

/// Outcome of a completed check, declared strongest first, the order [`Self::aggregate`] picks by.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
  Error,
  Failed,
  Incomplete,
  Passed,
  #[default]
  Skipped,
}

impl Status {
  /// Returns the strongest of several outcomes, or `Skipped` when there are none.
  pub fn aggregate(statuses: impl IntoIterator<Item = Self>) -> Self {
    statuses.into_iter().min().unwrap_or_default()
  }

  pub const fn from_is_valid(is_valid: bool) -> Self {
    if is_valid { Self::Passed } else { Self::Failed }
  }

  /// Returns the verdict decided by findings alone: failed on any failure, passed with warnings only.
  pub fn from_findings(findings: &[Finding]) -> Self {
    Self::from_is_valid(!findings.iter().any(Finding::is_failure))
  }
}

impl Display for Status {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    let value: &str = match self {
      Self::Error => "error",
      Self::Failed => "failed",
      Self::Incomplete => "incomplete",
      Self::Passed => "passed",
      Self::Skipped => "skipped",
    };

    formatter.write_str(value)
  }
}

#[cfg(test)]
mod tests {
  use super::Status;

  #[test]
  fn aggregates_to_the_strongest_status() {
    assert_eq!(Status::aggregate([]), Status::Skipped);
    assert_eq!(
      Status::aggregate([Status::Passed, Status::Incomplete]),
      Status::Incomplete
    );
    assert_eq!(Status::aggregate([Status::Failed, Status::Error]), Status::Error);
    assert_eq!(
      Status::aggregate([
        Status::Skipped,
        Status::Passed,
        Status::Incomplete,
        Status::Failed,
        Status::Error,
      ]),
      Status::Error
    );
  }
}
