use xrf_collections::{BTreeMap, OrderedMap};
use xrf_game_definition::{Definition, DefinitionNamedValues};

use crate::logic::quest::written::deadline_definition::DeadlineDefinition;
use crate::logic::quest::written::quest_kind::QuestKind;
use crate::logic::quest::written::quest_parameter_type::QuestParameterType;
use crate::logic::quest::written::quest_state_definition::QuestStateDefinition;
use crate::logic::quest::written::rewards_definition::RewardsDefinition;
use crate::logic::state_machine::written::transition_definition::TransitionDefinition;

/// A quest: a state machine that waits until one of its `starts` is taken, and ends once, in `done`, `failed` or
/// `cancelled`. Those states and `waiting` are there without being written. Saves keep the state.
#[derive(Debug, Definition)]
#[definition(kind = QuestKind)]
pub struct QuestDefinition {
  /// What the quest is started with by `start_quest`, each a name and its type: `giver = ?object, price = integer`. It
  /// is read as `param.giver` wherever a value stands. A quest with parameters may run many times at once, each time
  /// with its own values, and is forgotten as it ends.
  pub parameters: DefinitionNamedValues<QuestParameterType>,
  /// Transitions out of `waiting`, the state a quest is in until one of them is taken. Those of a quest with parameters
  /// are asked once, as it is started, and wait for nothing.
  pub starts: OrderedMap<String, TransitionDefinition>,
  /// States of the quest. `done`, `failed` and `cancelled` are written only to give them actions.
  pub states: BTreeMap<String, QuestStateDefinition>,
  /// Transitions out of every state between the start and the end, but for the state each leads to. Of one priority,
  /// those of the state itself go first.
  pub transitions: OrderedMap<String, TransitionDefinition>,
  /// Time the quest must end in, counted from its start: `deadline = { after_game = 86400, to = failed }`.
  pub deadline: Option<DeadlineDefinition>,
  /// What the player gets as the quest enters `done`, before the actions. A transition to an ending may have its own
  /// instead.
  pub rewards: Option<RewardsDefinition>,
  /// States that saves of earlier versions may be in, each with the state to go on in: `former.search = find`. A quest
  /// whose saved state is neither here nor in `states` is cancelled, and runs no action. Neither pays.
  pub former: DefinitionNamedValues<String>,
}
