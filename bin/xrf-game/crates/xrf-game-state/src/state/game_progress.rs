use xrf_game_facts::WorldFacts;
use xrf_game_objects::{ObjectId, ObjectTransfer};
use xrf_game_script::{LogicEvent, RuleStates, WorldStateMachines};
use xrf_game_serialization::StateSerialize;

use crate::time::game_time::GameTime;

/// Game time, the facts of the world, what its rules did, the states of its state machines and the changes they have
/// yet to hear of, kept across levels beside the game world.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct GameProgress {
  #[state(required)]
  pub time: GameTime,
  /// Values of the facts the game has set.
  pub facts: WorldFacts,
  /// Rules the game has met, and those that run once and have.
  pub world_rules: RuleStates,
  /// States of the state machines the game has started.
  pub state_machines: WorldStateMachines,
  /// Objects that changed holder since the world's logic last ran, in the order they did. Saved, as what waits for them
  /// is still to wake.
  pub transfers: Vec<ObjectTransfer>,
  /// Creatures that died, came to life or left the game alive since the world's logic last ran, saved as well.
  pub life_changes: Vec<ObjectId>,
  /// Events emitted since the world's logic last ran, which it hears when it next does. Saved, as what waits for them
  /// is still to wake.
  pub emitted_events: Vec<LogicEvent>,
}
