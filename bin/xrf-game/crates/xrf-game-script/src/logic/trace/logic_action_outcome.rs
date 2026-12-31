use std::sync::Arc;

use crate::function::action::game_action_error::GameActionError;

/// Action that a rule or a state machine ran.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogicActionOutcome {
  /// Fields of the action as written.
  pub text: Arc<str>,
  /// Reason it was not done; `None` when it was.
  pub error: Option<GameActionError>,
}
