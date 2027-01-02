use xrf_game_definition::Definition;

use crate::logic::quest::written::trigger_definition::TriggerDefinition;

/// An objective of a quest's state. Once done it stays done until the state is entered anew.
#[derive(Debug, Definition)]
pub struct ObjectiveDefinition {
  /// Object it leads the player to: a fact that holds an entity, or the story id of an object.
  pub target: Option<String>,
  /// What completes it. An `if` is evaluated as the state is entered too, so what the player has done before counts. An
  /// event must happen in the state, and a time must pass in it.
  pub done: TriggerDefinition,
}
