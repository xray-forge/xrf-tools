use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::{Archived, StateKeys, StateReadNote, StateWriter};
use xrf_game_movement::Movement;
use xrf_game_world::GameWorld;

use crate::phase::game_channels::GameChannels;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::level::game_level_state::GameLevelState;
use crate::state::level::game_saved_level::GameSavedLevel;

impl GameState {
  /// Writes the parts of the game's state a save keeps and the digest covers, in order: the world, the game's progress,
  /// its rules, then the level's place on the game graph and its entry count. Every other part is named here with why
  /// a save leaves it out, so a new field does not build until it is placed. A load replaces these parts between ticks
  /// and makes the rest again.
  pub fn write_saved<W: StateWriter>(&self, writer: &mut W) {
    let Self {
      world,
      progress,
      rules,
      // Read from the tree at the game's start and never written in play: a load reads it again.
      static_data: _,
      // Read from the tree as play first asks, each entry the same whenever it is read, so a load keeps what was read.
      caches: _,
      level:
        GameLevelState {
          // Named by the tree, fixed for the level: compared through its place on the game graph.
          name: _,
          // Compared through the player it moves, as no engine digests a physics world whole; a load rebuilds it from
          // the registry's places.
          physics: _,
          // Made from the registry each step before anything moves, in the physics world a load rebuilds.
          obstacles: _,
          graph_level,
          // Read from the level's files at its open and never written: compared through the creatures it stands.
          navigation_grid: _,
          crowd: _,
          identity: _,
          // The spawn's, fixed for the level: compared through the player climbing them.
          ladders: _,
          entered,
        },
      // What one tick's phases hand later phases, cleared at each tick's start and empty between ticks.
      channels: _,
      // Functions resolved at the game's start, which no step writes; what scripts keep lives in the world's stores.
      hooks: _,
      // Callback functions scripts set on objects, which a load clears: the world's script stores save only the kinds
      // set.
      script_callbacks: _,
      // The run's threads, which change no result.
      pool: _,
    } = self;

    writer.begin_struct();
    writer.write_field("world");
    world.write(writer);
    writer.write_field("progress");
    progress.write(writer);
    writer.write_field("rules");
    rules.write(writer);
    writer.write_field("level");
    writer.begin_struct();
    writer.write_field("graph_level");
    graph_level.write(writer);
    writer.write_field("entered");
    entered.write(writer);
    writer.end_struct();
    writer.end_struct();
  }

  /// Copies the parts a save keeps, as the loop does between ticks for a save written off its thread.
  pub fn take_saved(&self) -> GameSaved {
    GameSaved {
      world: self.world.clone(),
      progress: self.progress.clone(),
      rules: self.rules,
      level: GameSavedLevel {
        graph_level: self.level.graph_level,
        entered: self.level.entered,
      },
    }
  }

  /// Reads a save's body ([`GameSaved::encode`]) tolerantly, its game data found again by this game's key tables and
  /// its creatures' body models through the caches, with what the reading passed over: fields added or removed since,
  /// and entries naming data gone. Only [`Self::load_saved`] puts what was read in place: here, read or refused, the
  /// body changes nothing but the caches, which keep a body model read for it as they keep one read for a step.
  ///
  /// # Errors
  ///
  /// When the body is damaged or lacks a part no default stands for.
  pub fn read_saved(&mut self, body: &[u8]) -> XrfResult<(GameSaved, Vec<StateReadNote>)> {
    let keys: StateKeys<'_> = self.static_data.get_state_keys();

    GameSaved::decode(body, &keys, self.caches.body_models_mut())
  }

  /// Puts `saved` in place of the parts a save keeps, between ticks, on the level the game plays: the saved walkers
  /// stand in the level's physics again where and as they stood, the walking actors and obstacles of the state replaced
  /// leave it, and the next sync stands the obstacles anew. What one tick hands the next starts empty; the view keeps
  /// the recoil it was saved with, as everything saved is put back as it was. Saved binders update by their classes,
  /// one no script defines warned of; the callback functions scripts set on objects are cleared, as a save keeps only
  /// their kinds.
  ///
  /// # Errors
  ///
  /// Returns an error, with the state and the physics world as they were, when the save stands on another level of the
  /// game graph or the physics world refuses a saved walker.
  pub fn load_saved(&mut self, saved: GameSaved) -> XrfResult<()> {
    if saved.level.graph_level != self.level.graph_level {
      return Err(XrfError::invalid(format!(
        "The save stands on graph level {:?}, the game on {:?}: it loads only by opening its level",
        saved.level.graph_level, self.level.graph_level
      )));
    }

    let GameSaved {
      mut world,
      progress,
      rules,
      level: GameSavedLevel {
        graph_level: _,
        entered,
      },
    } = saved;

    // The saved walkers stand first, so a refused one leaves the replaced state whole.
    if let Err(error) = Movement::rebind(
      &mut self.level.physics,
      &mut world.stores.character_bodies,
      &self.static_data.movement,
    ) {
      Movement::release(&mut self.level.physics, &mut world.stores.character_bodies)?;

      return Err(error);
    }

    let mut replaced: GameWorld<GameStores> = std::mem::replace(&mut self.world, world);

    self.level.obstacles.release(&mut self.level.physics);
    self.progress = progress;
    self.rules = rules;
    self.level.entered = entered;
    self.channels = GameChannels::default();
    self.caches.fallen_poses_mut().clear();
    self.script_callbacks = ScriptCallbacks::default();
    self.warn_unknown_binders();

    // The state is the save's from here: a walker of the replaced one the physics world no longer holds is a fault,
    // logged, that refuses nothing.
    if let Err(error) = Movement::release(&mut self.level.physics, &mut replaced.stores.character_bodies) {
      log::error!("A walking actor of the state a load replaced did not leave the physics world: {error}");
    }

    Ok(())
  }
}
