use std::sync::Arc;

use crate::condition::condition_term_value::ConditionTermValue;

/// Term of an evaluated condition.
#[derive(Clone, Debug, PartialEq)]
pub struct ConditionTermReport {
  /// Text as written, without a `not` before it.
  pub text: Arc<str>,
  /// Value that it read.
  pub value: ConditionTermValue,
  pub holds: bool,
  /// Whether the condition holds by its not holding, as under a `not`.
  pub is_negated: bool,
}

impl ConditionTermReport {
  /// Returns whether the term counts against the condition: one that does not hold, or one under a `not` that does.
  pub fn is_failing(&self) -> bool {
    self.holds == self.is_negated
  }

  /// Returns what the condition asks of the term: `robbed`, or `not robbed`.
  pub fn describe(&self) -> String {
    if self.is_negated {
      format!("not {}", self.text)
    } else {
      self.text.to_string()
    }
  }
}
