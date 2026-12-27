use xrf_game_archive::Archived;
use xrf_game_facts::WorldFacts;
use xrf_game_script::{RuleStates, WorldStateMachines};

use crate::time::game_time::GameTime;

/// Game time, the facts of the world, what its rules did and the states of its state machines, kept across levels
/// beside the game world.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct GameProgress {
  #[archived(required)]
  pub time: GameTime,
  /// Values of the facts the game has set.
  pub facts: WorldFacts,
  /// Rules the game has met, and those that run once and have.
  pub world_rules: RuleStates,
  /// States of the state machines the game has started.
  pub state_machines: WorldStateMachines,
}
