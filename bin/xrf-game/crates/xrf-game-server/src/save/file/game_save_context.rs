use std::sync::Arc;

use uuid::Uuid;
use xrf_build_info::BuildInfo;
use xrf_game_save::{SaveBuild, SaveKeySpace, SaveLevel, SaveOrigin};
use xrf_game_serialization::StateKeys;
use xrf_game_state::GameStaticData;

/// Identity of the session in its saves: the build, the spawn and the key tables that name the game data. The tables
/// are shared with the state's static data, which no step writes, so a save can encode outside the loop's thread.
#[derive(Debug)]
pub struct GameSaveContext {
  build: SaveBuild,
  spawn: String,
  spawn_guid: Uuid,
  actor: String,
  static_data: Arc<GameStaticData>,
}

impl GameSaveContext {
  /// Creates the context of a session started from `spawn` of `spawn_guid` with `static_data`, read for a player of
  /// section `actor`, run by `build`.
  pub(crate) fn new(
    spawn: String,
    spawn_guid: Uuid,
    actor: String,
    static_data: &Arc<GameStaticData>,
    build: &BuildInfo,
  ) -> Self {
    Self {
      build: SaveBuild {
        version: build.version.to_owned(),
        commit: build.commit.map(str::to_owned),
        is_dirty: build.is_dirty,
      },
      spawn,
      spawn_guid,
      actor,
      static_data: Arc::clone(static_data),
    }
  }

  /// Returns the spawn the session started from.
  pub(crate) fn get_spawn(&self) -> &str {
    &self.spawn
  }

  /// Returns the section of the player's creature, whose settings the session's static data has.
  pub(crate) fn get_actor(&self) -> &str {
    &self.actor
  }

  /// Returns the key tables that name game data in a save.
  pub(crate) fn get_keys(&self) -> StateKeys<'_> {
    self.static_data.get_state_keys()
  }

  /// Creates the origin of a save of this session on `level`. It lists every table that the save's body names by key.
  pub fn create_origin(&self, level: SaveLevel) -> SaveOrigin {
    SaveOrigin {
      build: self.build.clone(),
      spawn: self.spawn.clone(),
      spawn_guid: self.spawn_guid,
      level,
      key_spaces: self.get_keys().iter().map(SaveKeySpace::of).collect(),
    }
  }
}
