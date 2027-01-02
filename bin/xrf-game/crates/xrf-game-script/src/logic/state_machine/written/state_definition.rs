use xrf_collections::OrderedMap;
use xrf_game_definition::Definition;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::state_machine::written::transition_definition::TransitionDefinition;

/// A state of a state machine.
#[derive(Debug, Definition)]
pub struct StateDefinition {
  /// Actions run each time the state is entered, in order. They name no object of an event, as any transition may lead
  /// here.
  pub enter: Vec<GameActionCall>,
  /// Whether the state machine is finished here. Nothing leaves a final state, and only then can the state machine
  /// start again.
  #[field(default = false)]
  pub r#final: bool,
  /// Transitions out of the state, each under a name. Of several that could be taken at once, the first written is, but
  /// for one of a higher `priority`.
  pub transitions: OrderedMap<String, TransitionDefinition>,
}
