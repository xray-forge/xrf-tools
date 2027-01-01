use std::cmp::Ordering;

use serde::Serialize;
use xrf_text::natural_cmp;

use crate::rule_id::RuleId;
use crate::severity::Severity;

/// Rule violation or checker error, with its severity.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
  message: String,
  rule_id: RuleId,
  severity: Severity,
  subject: Option<String>,
}

impl Finding {
  pub fn new(severity: Severity, rule_id: RuleId, subject: Option<String>, message: impl Into<String>) -> Self {
    Self {
      message: message.into(),
      rule_id,
      severity,
      subject,
    }
  }

  /// Creates a finding that fails its check.
  pub fn failure(rule_id: RuleId, subject: Option<String>, message: impl Into<String>) -> Self {
    Self::new(Severity::Failure, rule_id, subject, message)
  }

  /// Creates a finding that fails its check only in a strict run.
  pub fn warning(rule_id: RuleId, subject: Option<String>, message: impl Into<String>) -> Self {
    Self::new(Severity::Warning, rule_id, subject, message)
  }

  /// Returns the finding with `subject` instead of its own, such as a path relative to a root.
  pub fn with_subject(self, subject: Option<String>) -> Self {
    Self { subject, ..self }
  }

  pub fn message(&self) -> &str {
    &self.message
  }

  pub fn rule_id(&self) -> &RuleId {
    &self.rule_id
  }

  pub const fn severity(&self) -> Severity {
    self.severity
  }

  pub fn subject(&self) -> Option<&str> {
    self.subject.as_deref()
  }

  pub const fn is_failure(&self) -> bool {
    matches!(self.severity, Severity::Failure)
  }
}

/// Report order: by subject with none first and line 9 before line 10, then rule, then message, then failures before
/// warnings.
impl Ord for Finding {
  fn cmp(&self, other: &Self) -> Ordering {
    let subjects: Ordering = match (&self.subject, &other.subject) {
      (Some(left), Some(right)) => natural_cmp(left, right),
      _ => Ordering::Equal,
    };

    subjects
      // Settles one against none, and names that differ by case alone.
      .then_with(|| self.subject.cmp(&other.subject))
      .then_with(|| self.rule_id.cmp(&other.rule_id))
      .then_with(|| self.message.cmp(&other.message))
      .then_with(|| self.severity.cmp(&other.severity))
  }
}

impl PartialOrd for Finding {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}
