use xrf_collections::OrderedMap;
use xrf_game_definition::Definition;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::state_machine::written::transition_definition::TransitionDefinition;

/// A state of a quest.
#[derive(Debug, Definition)]
pub struct QuestStateDefinition {
  /// Actions run each time the state is entered, in order. They name no entity of an event, as any transition may lead
  /// here.
  pub enter: Vec<GameActionCall>,
  /// Transitions out of the state, each under a name. Of several that could be taken at once, the first written is, but
  /// for one of a higher `priority`. Nothing leaves `done`, `failed` and `cancelled`.
  pub transitions: OrderedMap<String, TransitionDefinition>,
}
