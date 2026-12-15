use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_game_archive::StateKeys;
use xrf_game_save::{SaveBuild, SaveKeySpace, SaveLevel, SaveOrigin};

use crate::state::game_static_data::GameStaticData;

/// What a session's saves name the game by, kept from its start: the build, the spawn it started from and the key
/// spaces its game data is named by, whose tables a save off the loop's thread encodes with. The key spaces are the
/// state's own static data, shared, which no step writes.
#[derive(Debug)]
pub struct GameSaveContext {
  build: SaveBuild,
  spawn: String,
  static_data: Arc<GameStaticData>,
}

impl GameSaveContext {
  /// Creates the context of a session started from `spawn` with `static_data`, run by the binary `build` names.
  pub(crate) fn new(spawn: String, static_data: &Arc<GameStaticData>, build: &BuildInfo) -> Self {
    Self {
      build: SaveBuild {
        version: build.version.to_owned(),
        commit: build.commit.map(str::to_owned),
        is_dirty: build.is_dirty,
      },
      spawn,
      static_data: Arc::clone(static_data),
    }
  }

  /// Returns the spawn the session started from.
  pub fn get_spawn(&self) -> &str {
    &self.spawn
  }

  /// Returns the key tables a save names game data by, in the order the state's own name them.
  pub fn get_keys(&self) -> StateKeys<'_> {
    self.static_data.get_state_keys()
  }

  /// Creates the origin of a save of this session standing on `level`.
  pub fn create_origin(&self, level: SaveLevel) -> SaveOrigin {
    SaveOrigin {
      build: self.build.clone(),
      spawn: self.spawn.clone(),
      level,
      key_spaces: vec![
        SaveKeySpace::of(&self.static_data.effects),
        SaveKeySpace::of(&self.static_data.attributes),
      ],
    }
  }
}
