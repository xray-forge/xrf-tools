use xrf_collections::OrderedMap;
use xrf_game_definition::Definition;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::quest::written::objective_definition::ObjectiveDefinition;
use crate::logic::state_machine::written::transition_definition::TransitionDefinition;

/// A state of a quest.
#[derive(Debug, Definition)]
pub struct QuestStateDefinition {
  /// Actions run each time the state is entered, in order. They name no object of an event, as any transition may lead
  /// here.
  pub enter: Vec<GameActionCall>,
  /// Transitions out of the state, each under a name. Of several that could be taken at once, the first written is, but
  /// for one of a higher `priority`. Nothing leaves `done`, `failed` and `cancelled`.
  pub transitions: OrderedMap<String, TransitionDefinition>,
  /// Object that the state leads the player to: one placed in the world, as `object.zat_guide`, one that a fact holds,
  /// as `fact.guide`, or one that the quest was started with, as `param.giver`. A state with `objectives` has a target
  /// for each instead.
  pub target: Option<String>,
  /// Objectives of the state, each under a name, done in any order.
  pub objectives: OrderedMap<String, ObjectiveDefinition>,
  /// State it leads to once every objective is done.
  pub next: Option<String>,
}
