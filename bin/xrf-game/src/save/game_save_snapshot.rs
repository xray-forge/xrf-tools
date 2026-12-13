use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_save::SavePlayer;

use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

/// What a save copies from the loop between ticks: the tick, the parts the body keeps, and what its header says of the
/// moment, the player, the seed and the level. Taken on the loop's thread, written on another.
#[derive(Debug)]
pub(crate) struct GameSaveSnapshot {
  /// The tick the state stands at, between the step that reached it and the next.
  pub tick: u64,
  pub saved: GameSaved,
  /// Game milliseconds since the game's start.
  pub game_ms: u64,
  /// Game seconds since midnight.
  pub time_of_day_s: f32,
  pub player: SavePlayer,
  pub seed: u64,
  /// The level's identity, the hash of its AI map.
  pub level_identity: u64,
}

impl GameSaveSnapshot {
  /// Copies what a save keeps from `stepper`, between two ticks.
  pub(crate) fn take(stepper: &LoopStepper<GameState>) -> Self {
    let state: &GameState = stepper.get_state();
    let player: ObjectId = state.world.player;

    Self {
      tick: stepper.get_time().tick,
      saved: state.take_saved(),
      game_ms: state.progress.time.get_elapsed(),
      time_of_day_s: state.progress.time.get_time_of_day(),
      player: SavePlayer {
        name: state
          .world
          .objects
          .get_records()
          .get(player)
          .map(|record| record.name.clone())
          .unwrap_or_default(),
        health: state
          .world
          .objects
          .get_creatures()
          .get(player)
          .map_or(0.0, |creature| creature.health),
      },
      seed: state.world.random.get_seed(),
      level_identity: state.level.identity,
    }
  }
}
