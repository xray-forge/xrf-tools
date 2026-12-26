use serde::Serialize;

use crate::check_report::CheckReport;
use crate::status::Status;

/// Immutable report of a command's checks and findings.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
  checks: Vec<CheckReport>,
  status: Status,
}

impl Report {
  /// Creates a report, keeping the order of `checks`.
  pub fn new(checks: Vec<CheckReport>) -> Self {
    let status: Status = Status::aggregate(checks.iter().map(|check| check.status()));

    Self { checks, status }
  }

  pub fn checks(&self) -> &[CheckReport] {
    &self.checks
  }

  /// Returns the report as a strict run judges it, failing every check that passed with warnings.
  pub fn into_strict(self) -> Self {
    Self::new(self.checks.into_iter().map(CheckReport::into_strict).collect())
  }

  /// Returns the number of findings in all checks.
  pub fn count_findings(&self) -> usize {
    self.checks.iter().map(|check| check.findings().len()).sum()
  }

  pub const fn status(&self) -> Status {
    self.status
  }
}

#[cfg(test)]
mod tests {
  use std::time::Duration;

  use super::{CheckReport, Report, Status};
  use crate::check_id::CheckId;
  use crate::finding::Finding;
  use crate::rule_id::RuleId;

  #[test]
  fn preserves_check_order_and_uses_pre_finalized_checks() {
    let first_check: CheckReport = CheckReport::new(
      CheckId::new("textures").unwrap(),
      Status::Failed,
      Some(Duration::ZERO),
      vec![
        Finding::failure(
          RuleId::new("textures.read").unwrap(),
          Some(String::from("z.dds")),
          "same",
        ),
        Finding::failure(
          RuleId::new("textures.format").unwrap(),
          Some(String::from("a.dds")),
          "same",
        ),
        Finding::failure(
          RuleId::new("textures.read").unwrap(),
          Some(String::from("a.dds")),
          "same",
        ),
      ],
    );
    let second_check: CheckReport = CheckReport::new(
      CheckId::new("scripts").unwrap(),
      Status::Passed,
      Some(Duration::ZERO),
      Vec::new(),
    );

    assert_eq!(first_check.findings()[0].rule_id().as_str(), "textures.format");
    assert_eq!(first_check.findings()[1].rule_id().as_str(), "textures.read");
    assert_eq!(first_check.findings()[2].subject(), Some("z.dds"));

    let report: Report = Report::new(vec![first_check, second_check]);

    assert_eq!(report.checks()[0].id().as_str(), "textures");
    assert_eq!(report.checks()[1].id().as_str(), "scripts");
    assert_eq!(report.count_findings(), 3);
  }
}
