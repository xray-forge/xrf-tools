use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_save::{SaveHeader, SaveLevel, SaveMoment, SaveName, SavePart, SavePlayer};
use xrf_game_state::{GameSaved, GameState, GameStateDigest};

use crate::save::file::game_save_context::GameSaveContext;

/// What a save copies from the loop between ticks: the tick, the parts the body keeps, and what its header says of the
/// moment, the player, the seed and the level. Taken on the loop's thread, written on another.
#[derive(Debug)]
pub(crate) struct GameSaveSnapshot {
  /// The tick the state stands at, between the step that reached it and the next.
  pub(crate) tick: u64,
  pub(crate) saved: GameSaved,
  /// Game milliseconds since the game's start.
  pub(crate) game_ms: u64,
  /// Game seconds since midnight.
  pub(crate) time_of_day_s: f32,
  pub(crate) player: SavePlayer,
  pub(crate) seed: u64,
  /// The level the state stands on: its name and identity, the hash of its AI map.
  pub(crate) level: SaveLevel,
}

impl GameSaveSnapshot {
  /// Copies what a save keeps from `stepper`, between two ticks.
  pub(crate) fn take(stepper: &LoopStepper<GameState>) -> Self {
    Self::of(stepper.get_time().tick, stepper.get_state())
  }

  /// Copies what a save keeps from `state`, standing at `tick` between two ticks.
  pub(crate) fn of(tick: u64, state: &GameState) -> Self {
    let player: ObjectId = state.world.player;

    Self {
      tick,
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
      level: SaveLevel {
        name: state.level.name.clone(),
        identity: state.level.identity,
      },
    }
  }

  /// Returns the header of a save of this snapshot named `name`, made by a session of `context` and written at
  /// `written_unix_ms`, with the digest of the state it keeps.
  pub(crate) fn create_header(&self, context: &GameSaveContext, name: &SaveName, written_unix_ms: u64) -> SaveHeader {
    SaveHeader {
      name: name.to_string(),
      origin: context.create_origin(self.level.clone()),
      moment: SaveMoment {
        tick: self.tick,
        game_ms: self.game_ms,
        time_of_day_s: self.time_of_day_s,
        written_unix_ms,
      },
      player: self.player.clone(),
      seed: self.seed,
      parts: GameSaved::PARTS
        .iter()
        .map(|(name, version)| SavePart {
          name: (*name).to_owned(),
          version: *version,
        })
        .collect(),
      migrations: Vec::new(),
      digest: GameStateDigest::of_saved(self.tick, &self.saved).get_value(),
    }
  }
}
