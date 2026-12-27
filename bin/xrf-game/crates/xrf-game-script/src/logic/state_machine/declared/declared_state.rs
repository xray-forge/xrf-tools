use serde::Serialize;

use crate::function::action::game_action_call::GameActionCall;

/// State of a state machine.
#[derive(Debug, Serialize)]
pub struct DeclaredState {
  pub name: String,
  /// Actions run each time it is entered, in order.
  pub enter: Vec<GameActionCall>,
  /// Whether the state machine is finished here.
  pub is_final: bool,
}
