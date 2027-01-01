use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::{LevelId, WorldGraph};
use xrf_game_movement::Movement;
use xrf_game_script::{HandlerTrace, LogicTimers, LogicTrace, ScriptCallbacks};
use xrf_game_serialization::{StateKeys, StateReadNote, StateSerialize, StateWriter};
use xrf_game_world::GameWorld;

use crate::difficulty::difficulty_values::DifficultyValues;
use crate::phase::game_channels::GameChannels;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::level::game_level_state::GameLevelState;
use crate::state::level::game_saved_level::GameSavedLevel;

impl GameState {
  /// Writes the parts a save keeps and the digest covers, in order: the world, the progress, the rules, then the
  /// level's graph place and entry count.
  ///
  /// Every other field is named here with the reason it is left out, so a new field does not build until it is handled.
  /// A load replaces the written parts between ticks and rebuilds the rest.
  pub fn write_saved<W: StateWriter>(&self, writer: &mut W) {
    let Self {
      world,
      progress,
      rules,
      // Joined from the choices in the rules at the start, a load and each change.
      difficulty: _,
      // Read from the tree at the game's start and never written in play; a load reads it again.
      static_data: _,
      // Read from the tree on demand, always with the same result, so a load keeps the entries.
      caches: _,
      level:
        GameLevelState {
          // Fixed for the level, which its graph place identifies.
          name: _,
          // Compared through the player it moves; a load rebuilds it from the registry's places.
          physics: _,
          // Rebuilt from the registry each step before anything moves.
          obstacles: _,
          graph_level,
          // Read from the level's files at its opening and never written; compared through the creatures standing on
          // it.
          navigation_mesh: _,
          crowd: _,
          identity: _,
          // Read from the level's definition files at its opening and never written; compared through who walks the
          // patrols and climbs the ladders.
          contents: _,
          // Fixed by the placements; compared through who is inside.
          volumes: _,
          entered,
        },
      // Emptied at the end of each tick, so empty between ticks.
      channels: _,
      // Functions resolved at the game's start, which no step writes; script data is in the world's stores.
      hooks: _,
      // Functions set by scripts, cleared by a load; the world's script stores save only their kinds.
      script_callbacks: _,
      // Kept for tools, which no step reads; a load empties it.
      logic_trace: _,
      handler_trace: _,
      // Built again from the states of the state machines after a load.
      logic_timers: _,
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

  /// Copies the parts a save keeps, between ticks, so the save can be written off the loop's thread.
  pub fn take_saved(&self) -> GameSaved {
    GameSaved {
      world: self.world.clone(),
      progress: self.progress.clone(),
      rules: self.rules.clone(),
      level: GameSavedLevel {
        graph_level: self.level.graph_level,
        entered: self.level.entered,
      },
    }
  }

  /// Reads a save's body ([`GameSaved::encode`]) tolerantly with this game's keys, without putting it in place
  /// ([`Self::load_saved`] does).
  ///
  /// The notes list what was skipped: fields added or removed since, and entries that name missing data. Only the
  /// caches change, which keep the body models read for it.
  ///
  /// # Errors
  ///
  /// Returns an error when the body is damaged or lacks a required part.
  pub fn read_saved(&mut self, body: &[u8]) -> XrfResult<(GameSaved, Vec<StateReadNote>)> {
    let keys: StateKeys<'_> = self.static_data.get_state_keys();

    GameSaved::decode(body, &keys, self.caches.body_models_mut())
  }

  /// Replaces the saved parts of the state with `saved`, which fits this game's definitions
  /// ([`GameSaved::reconcile`]), between ticks, on the played level.
  ///
  /// Saved walkers are placed in the level's physics where and as they stood, and the replaced state's actors and
  /// obstacles leave it; the next step adds the new obstacles. Channels start empty, and the view keeps its saved
  /// recoil.
  ///
  /// Saved binders update by their classes, with a warning for a class no script defines. Callback functions set by
  /// scripts are cleared, because a save keeps only their kinds.
  ///
  /// # Errors
  ///
  /// Returns an error, with the state and the physics world unchanged, when the save is of another graph level, chooses
  /// a difficulty that the definitions do not take, or the physics world refuses a saved walker.
  pub fn load_saved(&mut self, saved: GameSaved) -> XrfResult<()> {
    if saved.level.graph_level != self.level.graph_level {
      let graph: &WorldGraph = &self.static_data.graph;
      let name = |level: Option<LevelId>| graph.get_level_name(level).unwrap_or("none");

      return Err(XrfError::invalid(format!(
        "The save stands on graph level '{}', the game on '{}': it loads only by opening its level",
        name(saved.level.graph_level),
        name(self.level.graph_level)
      )));
    }

    let GameSaved {
      mut world,
      mut progress,
      rules,
      level: GameSavedLevel {
        graph_level: _,
        entered,
      },
    } = saved;

    let difficulty: DifficultyValues = self
      .static_data
      .join_difficulties(&rules.difficulties)
      .map_err(|error| XrfError::invalid(format!("The save cannot be played by these definitions: {error}")))?;

    // Saved walkers are placed first, so a refused one leaves the old state intact.
    if let Err(error) = Movement::rebind(
      &mut self.level.physics,
      &mut world.stores.character_bodies,
      &self.static_data.movement,
    ) {
      if let Err(error) = Movement::release(&mut self.level.physics, &mut world.stores.character_bodies) {
        log::error!("A walking actor of a refused load did not leave the physics world: {error}");
      }

      return Err(error);
    }

    let mut replaced: GameWorld<GameStores> = std::mem::replace(&mut self.world, world);

    self.level.obstacles.release(&mut self.level.physics);
    progress.time.keep_step(&self.progress.time);
    self.progress = progress;
    self.rules = rules;
    self.difficulty = difficulty;
    self.level.entered = entered;
    self.level.volumes.forget_objects();
    self.channels = GameChannels::default();
    self.caches.fallen_poses_mut().clear();
    self.script_callbacks = ScriptCallbacks::default();
    self.logic_timers = LogicTimers::default();
    self.logic_trace = LogicTrace::default();
    self.handler_trace = HandlerTrace::default();
    self.hooks.scripts.warn_unknown_binders(&self.world.stores.scripts);

    // The state is already the save's, so an old walker missing from the physics world is only logged.
    if let Err(error) = Movement::release(&mut self.level.physics, &mut replaced.stores.character_bodies) {
      log::error!("A walking actor of the state a load replaced did not leave the physics world: {error}");
    }

    Ok(())
  }
}
