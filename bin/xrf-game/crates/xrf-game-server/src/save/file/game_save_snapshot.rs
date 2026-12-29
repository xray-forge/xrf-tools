use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_save::{SaveHeader, SaveLevel, SaveMoment, SaveName, SavePart, SavePlayer};
use xrf_game_state::{GameSaved, GameState, GameStateDigest};

use crate::save::file::game_save_context::GameSaveContext;

/// Copy of the state a save needs, taken on the loop's thread between ticks and written on another.
#[derive(Debug)]
pub(crate) struct GameSaveSnapshot {
  /// Tick of the state.
  pub(crate) tick: u64,
  pub(crate) saved: GameSaved,
  /// Game milliseconds since the start of the game.
  pub(crate) game_ms: u64,
  /// Game seconds since midnight.
  pub(crate) time_of_day_s: f32,
  pub(crate) player: SavePlayer,
  pub(crate) seed: u64,
  /// Name of the level and its identity, the hash of its AI map.
  pub(crate) level: SaveLevel,
}

impl GameSaveSnapshot {
  /// Copies the state of `stepper` between two ticks.
  pub(crate) fn take(stepper: &LoopStepper<GameState>) -> Self {
    Self::of(stepper.get_time().tick, stepper.get_state())
  }

  /// Copies `state` at `tick`, between two ticks.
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
        entity: state
          .world
          .objects
          .get_entity(player)
          .map(ToString::to_string)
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

  /// Creates the header of a save named `name`, for a session of `context`, written at `written_unix_ms`, with the
  /// digest of the copied state.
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
