use std::sync::Arc;

/// Action that a rule or a state machine ran.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogicActionOutcome {
  /// Fields of the action as written.
  pub text: Arc<str>,
  /// Whether its change was made.
  pub is_done: bool,
}
