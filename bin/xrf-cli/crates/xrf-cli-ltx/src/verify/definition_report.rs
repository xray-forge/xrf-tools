use serde::Serialize;
use xrf_definition::DefinitionIssue;
use xrf_ltx_schema::LtxSchemaIssue;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Severity};

use crate::verify::definition_verification::DefinitionVerification;

/// Report of `ltx verify --schemas`: the counts of what it checked beside the shared report.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DefinitionVerifyReport {
  total_definitions: usize,
  total_files: usize,
  #[serde(flatten)]
  report: Report,
}

impl DefinitionVerifyReport {
  const CHECK: &'static str = "definitions";

  const DEFINITION_RULE: &'static str = "ltx.definition";

  const SCHEMA_RULE: &'static str = "ltx.schema";

  pub(crate) fn new(verification: &DefinitionVerification) -> Self {
    let findings: Vec<Finding> = verification
      .schema_issues
      .iter()
      .map(Self::describe_schema_issue)
      .chain(verification.issues.iter().map(Self::describe_issue))
      .collect();

    Self {
      total_definitions: verification.definitions,
      total_files: verification.files,
      report: Report::new(vec![CheckReport::judge(
        CheckId::of_static(Self::CHECK),
        Some(verification.duration),
        findings,
      )]),
    }
  }

  pub(crate) fn report(&self) -> &Report {
    &self.report
  }

  fn describe_schema_issue(issue: &LtxSchemaIssue) -> Finding {
    Finding::failure(
      RuleId::of_static(Self::SCHEMA_RULE),
      Some(issue.describe_place()),
      issue.describe(),
    )
  }

  fn describe_issue(issue: &DefinitionIssue) -> Finding {
    let create = match issue.severity {
      Severity::Failure => Finding::failure,
      Severity::Warning => Finding::warning,
    };

    create(
      RuleId::of_static(Self::DEFINITION_RULE),
      Some(issue.location.to_string()),
      issue.describe(),
    )
  }
}
