use std::fmt::Display;

use xrf_collections::BTreeMap;
use xrf_error::XrfError;
use xrf_output::OutputOptions;
use xrf_report::{Report, Status};

use crate::command::{CommandError, CommandResult};

/// Prints the findings of a check report and turns the report into the command's outcome, alike for every verify
/// command.
pub struct ReportVerdict;

impl ReportVerdict {
  /// Prints a line for each check with findings, and the findings themselves at verbose level.
  ///
  /// A failed check goes to the failure channel, a broken one to the error channel, and any other status to the warning
  /// channel. Each finding line starts with its severity, so a strict run's failure still shows which findings were
  /// warnings.
  pub fn print_findings(output: &OutputOptions, report: &Report) {
    for check in report.checks() {
      if check.findings().is_empty() {
        continue;
      }

      let line: String = format!(
        "Check '{}' is {} with {} finding(s)",
        check.id(),
        check.status(),
        check.findings().len()
      );

      match check.status() {
        Status::Failed => xrf_output::failure!(output, "{line}"),
        Status::Error => xrf_output::error!(output, "{line}"),
        Status::Incomplete | Status::Passed | Status::Skipped => xrf_output::warning!(output, "{line}"),
      }

      for finding in check.findings() {
        xrf_output::verbose!(
          output,
          "  {} [{}] {}: {}",
          finding.severity(),
          finding.rule_id(),
          finding.subject().unwrap_or("-"),
          finding.message()
        );
      }
    }
  }

  /// Returns the command's outcome for `report`, a check of `subject`, and prints a passed one.
  ///
  /// # Errors
  ///
  /// Returns a check failure when the report failed, and an execution failure when its checks reached no verdict.
  pub fn conclude(output: &OutputOptions, report: &Report, subject: &str) -> CommandResult {
    match report.status() {
      Status::Passed => {
        xrf_output::success!(output, "{subject}: passed");

        Ok(())
      }
      Status::Failed => Err(CommandError::new_check_failed(report.count_findings().max(1))),
      status @ (Status::Error | Status::Incomplete | Status::Skipped) => {
        Err(XrfError::invalid(format!("{subject} did not complete, status: {status}")).into())
      }
    }
  }

  /// Formats counts as one line of `key: count` pairs in key order, or returns `None` when nothing was counted.
  pub fn format_distribution<K: Display>(counts: &BTreeMap<K, usize>) -> Option<String> {
    (!counts.is_empty()).then(|| {
      counts
        .iter()
        .map(|(key, count)| format!("{key}: {count}"))
        .collect::<Vec<String>>()
        .join(", ")
    })
  }
}
