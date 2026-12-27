use xrf_game_definition::Definition;
use xrf_game_expression::Condition;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::state_machine::written::transition_when::TransitionWhen;

/// A transition to another state.
#[derive(Debug, Definition)]
pub struct TransitionDefinition {
  /// What it waits for. Without it, the transition is evaluated as the state is entered, and then each time a fact or
  /// the state of a state machine that its `if` reads changes.
  pub when: Option<TransitionWhen>,
  /// Condition that must hold for the transition to be taken.
  pub r#if: Option<Condition>,
  /// State it leads to, which may be the same one, entered anew.
  pub to: String,
  /// Its place before others: of transitions that could be taken at once, one of a higher priority is.
  #[field(default = 0)]
  pub priority: u8,
  /// Actions it runs as it is taken, in order, before those of the state it leads to.
  pub r#do: Vec<GameActionCall>,
}
